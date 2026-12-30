use crate::{
    camera::View,
    land::{GRID, Land, hash},
    mesh::{Batches, Instance as Part, Meshes, SHAPES, Shape, Vertex},
    scene::{Scene, Visible},
};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, camera::rh, vec3};
use std::{array, ops::Range, path::Path, sync::Arc, time::Instant};
use wgpu::{util::DeviceExt, *};
use winit::window::Window;

mod earth;
mod erosion;
#[path = "render_finish.rs"]
mod finish;
#[path = "gpu_clock.rs"]
mod gpu_clock;
#[path = "lamps.rs"]
mod lamps;
mod night;
mod pacing;
mod photo;
mod wakes;
mod waves;
pub use photo::Photos;
use photo::Readback;
#[cfg(feature = "households")]
mod household;
pub(crate) use photo::{Shot, UHD};
use wakes::Wakes;
mod soil;
pub use pacing::Pacing;
mod surround;
use finish::{Finish, WORLD};
use surround::Surround;
const DEPTH: TextureFormat = TextureFormat::Depth32Float;
const SHADOW: u32 = 3072;
const WORLD_SHADER: &str = concat!(
    include_str!("world.wgsl"),
    "\n",
    include_str!("architecture/surfaces.wgsl"),
    "\n",
    include_str!("architecture/gardens.wgsl"),
    "\n",
    include_str!("architecture/entrances.wgsl"),
    "\n",
    include_str!("architecture/facades.wgsl")
);
const RAIN_DROPS: u32 = 32_768;
const SNOW_FLAKES: u32 = 24_576;
use crate::overlay::{HEIGHT as FIELD_HEIGHT, WIDTH as FIELD_SIZE};

#[derive(Default, Clone, Copy, Debug)]
pub struct Counts {
    pub pacing: Pacing,
    pub draws: usize,
    pub hud_draws: usize,
    #[cfg(feature = "households")]
    pub fitted: bool,
    pub chunks: usize,
    pub instances: usize,
    pub triangles: usize,
    pub cpu: CpuTiming,
}

/// Host-side wall time only. GPU queries are collected separately.
#[derive(Default, Clone, Copy, Debug)]
pub struct CpuTiming {
    pub acquire: f64,
    pub scene: f64,
    pub upload: f64,
    pub encode: f64,
    pub submit: f64,
    pub pacing: f64,
    pub present: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_proj: Mat4,
    inverse: Mat4,
    light: Mat4,
    eye_time: [f32; 4],
    sun: [f32; 4],
    params: [f32; 4],
    camera: [f32; 4],
    reproject: Mat4,
    season: [f32; 4],
    weather: [f32; 4],
    air: [f32; 4],
    fall: [f32; 4],
    lens: [f32; 4],
    raster: [f32; 4],
    previous_light: Mat4,
    shadow_blend: [f32; 4],
}

pub struct Frame<'a> {
    pub view: &'a View,
    pub land: &'a Land,
    pub scene: &'a Scene,
    pub city: &'a crate::city::City,
    pub simulation: &'a crate::simulation::Simulation,
    pub dynamic: &'a Batches,
    pub seconds: f32,
    pub traffic_time: f32,
    pub hour: f32,
    pub climate: crate::climate::Conditions,
    pub overlay: crate::overlay::Layer,
    pub grid: bool,
    /// Plots on the ground while a build tool is in hand.
    pub sheets: &'a [Part],
    pub gui: Option<(&'a egui::Context, egui::FullOutput)>,
    pub capture: Option<&'a Path>,
    pub photos: &'a mut Photos,
}

/// Vertices of a plot: four by four squares, to follow uneven ground.
const SHEET: u32 = 96;

struct Stream {
    buffer: Buffer,
    ranges: [Range<u32>; SHAPES],
    shadow_end: [u32; SHAPES],
    instances: usize,
}

impl Stream {
    fn new(d: &Device) -> Self {
        Self {
            buffer: Self::allocate(d, 4096),
            ranges: array::from_fn(|_| 0..0),
            shadow_end: [0; SHAPES],
            instances: 0,
        }
    }

    fn allocate(d: &Device, size: u64) -> Buffer {
        d.create_buffer(&BufferDescriptor {
            label: Some("instance arena"),
            size,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn upload(&mut self, d: &Device, q: &Queue, batches: &[Batches]) {
        self.instances = 0;
        for (shape, range) in self.ranges.iter_mut().enumerate() {
            let base = self.instances;
            self.instances += batches.iter().map(|b| b.groups[shape].len()).sum::<usize>();
            *range = base as u32..self.instances as u32;
            self.instances += batches
                .iter()
                .map(|b| b.cast_only(shape).len())
                .sum::<usize>();
            self.shadow_end[shape] = self.instances as u32;
        }
        let Some(size) = BufferSize::new((self.instances * size_of::<Part>()) as u64) else {
            return;
        };
        if size.get() > self.buffer.size() {
            self.buffer = Self::allocate(d, size.get().next_power_of_two());
        }
        // Fill the one transfer in draw order. A downtown view has several
        // MiB of instances, so a second contiguous CPU copy is expensive.
        let mut staging = q.write_buffer_with(&self.buffer, 0, size);
        for (shape, range) in self.ranges.iter().enumerate() {
            if range.start == self.shadow_end[shape] {
                continue;
            }
            let mut start = range.start as usize * size_of::<Part>();
            for group in batches
                .iter()
                .map(|b| b.groups[shape].as_slice())
                .chain(batches.iter().map(|b| b.cast_only(shape)))
                .filter(|g| !g.is_empty())
            {
                let bytes = bytemuck::cast_slice(group);
                if let Some(view) = &mut staging {
                    view.slice(start..start + bytes.len())
                        .copy_from_slice(bytes);
                } else {
                    q.write_buffer(&self.buffer, start as u64, bytes);
                }
                start += bytes.len();
            }
        }
    }

    fn draw(
        &self,
        pass: &mut RenderPass<'_>,
        spans: &[Range<u32>],
        subset: Range<usize>,
        stats: &mut Counts,
    ) {
        self.draw_ranges(pass, spans, subset, stats, false);
    }

    fn draw_ranges(
        &self,
        pass: &mut RenderPass<'_>,
        spans: &[Range<u32>],
        subset: Range<usize>,
        stats: &mut Counts,
        shadows: bool,
    ) {
        if self.instances == 0 {
            return;
        }
        pass.set_vertex_buffer(1, self.buffer.slice(..));
        for i in subset {
            let mut range = self.ranges[i].clone();
            if shadows {
                range.end = self.shadow_end[i];
            }
            if !range.is_empty() {
                pass.draw_indexed(spans[i].clone(), 0, range.clone());
                stats.draws += 1;
                stats.triangles += spans[i].len() / 3 * range.len();
            }
        }
    }
}

// Retain the outgoing static map for five frames when zoom crosses a
// shadow resolution boundary. Ordinary frames use just one texture.
// A new city, a big camera cut, or a change of layer invalidates it.
#[derive(Default)]
struct ShadowTransition {
    current: usize,
    previous: Mat4,
    radius: f32,
    frames: u8,
}

impl ShadowTransition {
    const LENGTH: u8 = 5;

    fn advance(&mut self, previous: Mat4, old: f32, new: f32, continuous: bool) {
        if !continuous || old <= 0. || old.max(new) > 1.25 * old.min(new) {
            self.frames = 0;
        } else if old != new {
            self.current ^= 1;
            self.previous = previous;
            self.radius = old;
            self.frames = Self::LENGTH;
        } else {
            self.frames = self.frames.saturating_sub(1);
        }
    }

    fn blend(&self) -> [f32; 4] {
        let mix = self.frames as f32 / (Self::LENGTH + 1) as f32;
        [self.radius, mix, 0., 0.]
    }
}

struct Shadow {
    map: [TextureView; 2],
    moving: TextureView,
    group: [BindGroup; 2],
    transition: ShadowTransition,
    matrix: Mat4,
    /// Origin of the texel grid. Fixed until the sun moves.
    anchor: Vec3,
    center: Vec3,
    direction: Vec3,
    radius: f32,
    revision: u64,
}

impl Shadow {
    /// The map covers fixed steps of radius and moves by whole texels, so the
    /// edge of a shadow falls on the same samples wherever the camera goes.
    fn update(&mut self, v: &View, sun: Vec3, version: u64) -> bool {
        const STEP: f32 = 1.22;
        let wanted = (v.range() * 1.12).clamp(185., 7500.);
        // Keep a step until the view has clearly left it.
        let radius = if wanted < self.radius * 1.03 && wanted > self.radius / (STEP * 1.05) {
            self.radius
        } else {
            185. * STEP.powf((wanted / 185.).log(STEP).ceil())
        };
        let dir = vec3(sun.x, sun.y.max(0.14), sun.z).normalize();
        // A high tower across a nearby street moves its shadow farther
        // than a whole texel between distant-view updates. Resolve the
        // smaller increments near the ground, keeping the wide-view cache.
        let angular_step = (radius * 0.0000026).clamp(0.00048, 0.00173);
        let change = self.direction.distance_squared(dir);
        let turned = change > angular_step * angular_step;
        let continuous = self.revision == version
            && self.center.distance(v.target) <= self.radius * 0.18
            && change < 0.0001;
        self.transition
            .advance(self.matrix, self.radius, radius, continuous);
        if self.revision == version
            && self.center.distance(v.target) < radius * 0.11
            && radius == self.radius
            && !turned
        {
            return false;
        }
        if turned {
            // Turn around the middle of the picture, where a shadow then
            // slides smoothly over its texels.
            self.direction = dir;
            self.anchor = v.target;
        }
        let side = Vec3::Y.cross(self.direction).normalize();
        let up = self.direction.cross(side);
        let texel = 2. * radius / SHADOW as f32;
        let offset = v.target - self.anchor;
        let snap = |axis: Vec3| axis * ((offset.dot(axis) / texel).round() * texel);
        self.center =
            self.anchor + snap(side) + snap(up) + self.direction * offset.dot(self.direction);
        self.radius = radius;
        self.revision = version;
        let cam = rh::view::look_at_mat4(
            self.center + self.direction * (radius + 1800.),
            self.center,
            Vec3::Y,
        );
        self.matrix = rh::proj::directx::orthographic(
            -radius,
            radius,
            -radius,
            radius,
            1.,
            2. * radius + 3600.,
        ) * cam;
        true
    }
}

/// A large growth wave publishes a new scene at the start of the next frame. Avoid
/// uploading both the old and new buildings during a slow pan.
/// Use at most another five metres of the existing culling margin. Keep the
/// same hard limits, so a camera jump still draws the destination at once.
fn outside_cache(view: &View, eye: Vec3, at: Vec3, growing: bool) -> bool {
    let range = view.range();
    let extra = if growing { (range * 0.005).min(5.) } else { 0. };
    let threshold = (range * 0.024 + extra).clamp(3., 55.);
    eye.distance_squared(view.eye) * view.lens.scale.powi(2) > threshold * threshold
        || at.distance_squared(view.target) > threshold * threshold
        || (eye - at)
            .normalize()
            .dot((view.eye - view.target).normalize())
            < 0.9996
}

pub struct Renderer {
    pub device: Device,
    queue: Queue,
    timer: Option<gpu_clock::GpuClock>,
    pacer: pacing::Pacer,
    trace: bool,
    pub adapter_name: String,
    surface: Option<(Surface<'static>, SurfaceConfiguration)>,
    format: TextureFormat,
    pub size: [u32; 2],
    depth: TextureView,
    finish: Finish,
    lamps: lamps::Lamps,
    offscreen: Option<Texture>,
    readback: Option<Readback>,
    vertex: Buffer,
    index: Buffer,
    spans: [Range<u32>; SHAPES],
    fixed: Stream,
    transient: Stream,
    cached: Visible,
    last_view: Option<(Vec3, Vec3, u64, f32)>,
    last_overlay: crate::overlay::Layer,
    uniform: Buffer,
    wakes: Buffer,
    land_texture: Texture,
    soil: Texture,
    erosion: Texture,
    current: Texture,
    paving: Texture,
    fronts: Texture,
    reflected: Vec<Option<crate::scene::reflection::Tile>>,
    /// Paving most recently uploaded for each chunk.
    paved: Vec<Option<crate::scene::fabric::Paving>>,
    field: Texture,
    glow: night::Glow,
    group: BindGroup,
    shadow: Shadow,
    terrain: RenderPipeline,
    exterior: RenderPipeline,
    surround: Surround,
    finishes: [(Shape, RenderPipeline); 4],
    props: RenderPipeline,
    #[cfg(feature = "households")]
    household: household::Household,
    water: RenderPipeline,
    map_plots: RenderPipeline,
    facades: RenderPipeline,
    crowns: RenderPipeline,
    markings: RenderPipeline,
    walls: RenderPipeline,
    sky: RenderPipeline,
    precipitation: RenderPipeline,
    sheets: RenderPipeline,
    plots: Buffer,
    cast: RenderPipeline,
    cast_leaves: RenderPipeline,
    cast_land: RenderPipeline,
    gui: egui_wgpu::Renderer,
}

fn extent([width, height]: [u32; 2]) -> Extent3d {
    Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    }
}
fn image(
    d: &Device,
    label: &str,
    size: [u32; 2],
    format: TextureFormat,
    usage: TextureUsages,
) -> Texture {
    d.create_texture(&TextureDescriptor {
        label: Some(label),
        size: extent(size),
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}
fn depth(d: &Device, size: [u32; 2], offscreen: bool) -> TextureView {
    let mut usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
    if offscreen {
        usage |= TextureUsages::COPY_SRC;
    }
    image(d, "depth", size, DEPTH, usage).create_view(&Default::default())
}

fn noise_atlas(d: &Device, q: &Queue) -> TextureView {
    // Periodic value noise and a high-frequency grain channel. Mips eliminate
    // sparkling at grazing angles and when zooming rapidly over the region.
    let mut data = Vec::<[u8; 4]>::new();
    let n = 512usize;
    for y in 0..n {
        for x in 0..n {
            let sample = |step: usize, salt: u32| {
                let f = |v: usize| {
                    let t = (v % step) as f32 / step as f32;
                    t * t * (3. - 2. * t)
                };
                let (s, t) = (f(x), f(y));
                let p = |i, j| {
                    let a = (x / step + i) % (n / step);
                    let b = (y / step + j) % (n / step);
                    (hash(salt ^ ((a + b * n) as u32)) & 255) as f32
                };
                (p(0, 0) * (1. - s) + p(1, 0) * s) * (1. - t)
                    + (p(0, 1) * (1. - s) + p(1, 1) * s) * t
            };
            let fbm = |i| {
                sample(32, i) * 0.42
                    + sample(16, i + 1) * 0.26
                    + sample(8, i + 2) * 0.16
                    + sample(4, i + 3) * 0.1
                    + sample(2, i + 4) * 0.06
            };
            data.push([
                fbm(23) as u8,
                fbm(126) as u8,
                sample(4, 512) as u8,
                sample(1, 71) as u8,
            ]);
        }
    }
    let mut start = 0;
    for level in 0..9 {
        let width = n >> level;
        for y in 0..width / 2 {
            for x in 0..width / 2 {
                let k = start + 2 * x + 2 * y * width;
                let pixel = array::from_fn(|c| {
                    ((data[k][c] as u32
                        + data[k + 1][c] as u32
                        + data[k + width][c] as u32
                        + data[k + width + 1][c] as u32
                        + 2)
                        / 4) as u8
                });
                data.push(pixel);
            }
        }
        start += width * width;
    }
    d.create_texture_with_data(
        q,
        &TextureDescriptor {
            label: Some("procedural noise mips"),
            size: extent([512, 512]),
            mip_level_count: 10,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        util::TextureDataOrder::LayerMajor,
        bytemuck::cast_slice(&data),
    )
    .create_view(&Default::default())
}

fn buffers() -> [Option<VertexBufferLayout<'static>>; 2] {
    const V: [VertexAttribute; 2] = vertex_attr_array![0=>Float32x3,1=>Float32x3];
    const I: [VertexAttribute; 5] =
        vertex_attr_array![2=>Float32x4,3=>Float32x4,4=>Float32x4,5=>Float32,6=>Uint32];
    [
        Some(VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &V,
        }),
        Some(VertexBufferLayout {
            array_stride: size_of::<Part>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &I,
        }),
    ]
}

fn pipeline(
    d: &Device,
    layout: &PipelineLayout,
    shader: &ShaderModule,
    format: TextureFormat,
    vs: &str,
    fs: Option<&str>,
) -> RenderPipeline {
    let precipitation = vs == "fall_vertex";
    let sheet = vs == "sheet_vertex";
    let painted = fs == Some("paint_fragment");
    let shadow = fs.is_none() || fs == Some("shadow_mask");
    let procedural = vs == "sky_vertex" || precipitation || sheet;
    let layouts = buffers();
    let targets = [Some(ColorTargetState {
        format,
        blend: (painted || precipitation || sheet).then_some(BlendState::ALPHA_BLENDING),
        // The alpha channel carries water pitch and asphalt wetness.
        write_mask: if fs == Some("depth_fragment") {
            ColorWrites::empty()
        } else if painted || precipitation || sheet {
            ColorWrites::COLOR
        } else {
            ColorWrites::ALL
        },
    })];
    d.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(vs),
        layout: Some(layout),
        vertex: VertexState {
            module: shader,
            entry_point: Some(vs),
            compilation_options: Default::default(),
            buffers: match vs {
                "sky_vertex" | "fall_vertex" => &[],
                "surround_vertex" => &layouts[..1],
                "sheet_vertex" => &layouts[1..],
                _ => &layouts,
            },
        },
        primitive: PrimitiveState {
            topology: if precipitation {
                PrimitiveTopology::TriangleStrip
            } else {
                PrimitiveTopology::TriangleList
            },
            cull_mode: if procedural { None } else { Some(Face::Back) },
            ..Default::default()
        },
        depth_stencil: Some(DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(!procedural && !painted),
            // Shadow passes use conventional orthographic depth. The
            // perspective view puts its nearest surface at one.
            depth_compare: Some(if shadow {
                CompareFunction::LessEqual
            } else {
                CompareFunction::GreaterEqual
            }),
            stencil: Default::default(),
            bias: if shadow {
                DepthBiasState {
                    constant: 3,
                    slope_scale: 1.7,
                    clamp: 0.,
                }
            } else {
                Default::default()
            },
        }),
        multisample: Default::default(),
        fragment: fs.map(|entry| FragmentState {
            module: shader,
            entry_point: Some(entry),
            targets: if shadow { &[] } else { &targets },
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn layout_entry(binding: u32, ty: BindingType) -> BindGroupLayoutEntry {
    BindGroupLayoutEntry {
        binding,
        visibility: ShaderStages::VERTEX_FRAGMENT,
        ty,
        count: None,
    }
}
fn tex(ty: TextureSampleType) -> BindingType {
    BindingType::Texture {
        sample_type: ty,
        view_dimension: TextureViewDimension::D2,
        multisampled: false,
    }
}
fn entry(binding: u32, resource: BindingResource<'_>) -> BindGroupEntry<'_> {
    BindGroupEntry { binding, resource }
}

async fn open_gpu(adapter: &Adapter) -> Result<(Device, Queue), RequestDeviceError> {
    adapter
        .request_device(&DeviceDescriptor {
            required_features: if adapter.features().contains(gpu_clock::REQUIRED) {
                gpu_clock::REQUIRED
            } else {
                Features::empty()
            },
            label: Some("Annex"),
            ..Default::default()
        })
        .await
}

// Windows can stall a Vulkan swap chain in the compositor, even when
// rendering finishes well before the next refresh. Keep wgpu's choice of
// high-performance GPU and try its DXGI path for desktop presentation.
// Respect DXGI ordering for identical cards or duplicate adapter listings.
async fn presentation_gpu(
    instance: &Instance,
    surface: &Surface<'_>,
    selected: &Adapter,
) -> Option<(Adapter, Device, Queue)> {
    let info = selected.get_info();
    if info.backend != Backend::Vulkan || info.device == 0 || info.vendor == 0 {
        return None;
    }
    let adapter = instance
        .enumerate_adapters(Backends::DX12)
        .await
        .into_iter()
        .find(|a| {
            let other = a.get_info();
            (info.vendor, info.device, info.device_type)
                == (other.vendor, other.device, other.device_type)
                && a.is_surface_supported(surface)
        })?;
    let (device, queue) = open_gpu(&adapter).await.ok()?;
    Some((adapter, device, queue))
}

impl Renderer {
    pub async fn new(
        window: Option<Arc<Window>>,
        size: [u32; 2],
        land: &Land,
        vsync: bool,
    ) -> Self {
        let mut desc = InstanceDescriptor::new_without_display_handle();
        let backends = Backends::from_env();
        desc.backends = backends.unwrap_or(Backends::PRIMARY);
        let instance = Instance::new(desc);
        let surface = window.map(|w| instance.create_surface(w).expect("window surface"));
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                compatible_surface: surface.as_ref(),
                force_fallback_adapter: false,
                ..Default::default()
            })
            .await
            .expect("A Vulkan, DX12 or Metal graphics driver is required");
        let (adapter, device, queue) = if cfg!(windows)
            && backends.is_none()
            && let Some(surface) = surface.as_ref()
            && let Some(gpu) = presentation_gpu(&instance, surface, &adapter).await
        {
            gpu
        } else {
            let (device, queue) = open_gpu(&adapter).await.expect("graphics device");
            (adapter, device, queue)
        };
        let info = adapter.get_info();
        let adapter_name = format!(
            "{} / {:?} / {} {}",
            info.name, info.backend, info.driver, info.driver_info
        );
        println!("GPU: {adapter_name}");
        let d = &device;
        #[cfg(feature = "households")]
        let prints = {
            let (d, q) = (device.clone(), queue.clone());
            std::thread::Builder::new()
                .name("interior materials".to_string())
                .spawn(move || household::room_prints(&d, &q))
                .expect("interior materials worker")
        };
        let mut pacer = pacing::Pacer::default();
        let surface =
            surface.map(|s| {
                let mut config = s
                    .get_default_config(&adapter, size[0], size[1])
                    .expect("presentation config");
                let capabilities = s.get_capabilities(&adapter);
                if let Some(fmt) = capabilities.formats.into_iter().find(|fmt| {
                    matches!(fmt, TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm)
                }) {
                    config.format = fmt;
                }
                // Permit a one-shot transfer of the finished image. A surface
                // that cannot be copied uses our offscreen target for photos.
                config.usage |= capabilities.usages & TextureUsages::COPY_SRC;
                // Resolve supported modes here so the report states the actual
                // queue discipline, including the fallback on FIFO-only devices.
                config.present_mode = pacer.configure(&capabilities.present_modes, vsync);
                s.configure(d, &config);
                (s, config)
            });
        let format = surface
            .as_ref()
            .map_or(TextureFormat::Bgra8Unorm, |(_, c)| c.format);
        let offscreen = surface.is_none().then(|| Self::target(d, size, format));
        let depth = depth(d, size, surface.is_none());
        let meshes = Meshes::make();
        let vertex = d.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("unit meshes"),
            contents: bytemuck::cast_slice(&meshes.vertices),
            usage: BufferUsages::VERTEX,
        });
        let index = d.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("unit indices"),
            contents: bytemuck::cast_slice(&meshes.indices),
            usage: BufferUsages::INDEX,
        });
        let uniform = d.create_buffer(&BufferDescriptor {
            label: Some("view"),
            size: size_of::<Uniforms>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let wakes = d.create_buffer(&BufferDescriptor {
            label: Some("current around bridge piers"),
            size: size_of::<Wakes>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let land_texture = image(
            d,
            "elevation and biome",
            [GRID as u32; 2],
            TextureFormat::Rgba32Float,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        );
        let soil = image(
            d,
            "woodland, shelter, drainage and substrate",
            [GRID as u32; 2],
            TextureFormat::Rgba8Unorm,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        );
        let erosion = d.create_texture(&TextureDescriptor {
            label: Some("gullies and spurs"),
            size: extent([erosion::WIDTH as u32; 2]),
            mip_level_count: erosion::LEVELS,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let current = image(
            d,
            "current, shore and exposure",
            [crate::land::current::CELLS as u32; 2],
            TextureFormat::Rgba8Unorm,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        );
        let ripples = d
            .create_texture_with_data(
                &queue,
                &TextureDescriptor {
                    label: Some("wind waves and eddies"),
                    size: Extent3d {
                        depth_or_array_layers: waves::LAYERS as u32,
                        ..extent([waves::WIDTH as u32; 2])
                    },
                    mip_level_count: waves::LEVELS,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: TextureFormat::Rgba8Unorm,
                    usage: TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                util::TextureDataOrder::LayerMajor,
                bytemuck::cast_slice(&waves::atlas()),
            )
            .create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2Array),
                ..Default::default()
            });
        let earth = d
            .create_texture_with_data(
                &queue,
                &TextureDescriptor {
                    label: Some("grass, soil, rock, woodland floor"),
                    size: Extent3d {
                        depth_or_array_layers: earth::LAYERS as u32,
                        ..extent([earth::WIDTH as u32; 2])
                    },
                    mip_level_count: earth::LEVELS,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: TextureFormat::Rgba8Unorm,
                    usage: TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                util::TextureDataOrder::LayerMajor,
                bytemuck::cast_slice(&earth::atlas()),
            )
            .create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2Array),
                ..Default::default()
            });
        let drawings = d.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Floor plans"),
            contents: bytemuck::cast_slice(&crate::architecture::elevations()[..]),
            usage: BufferUsages::UNIFORM,
        });
        let fronts = image(
            d,
            "nearby walls for window glass",
            [(crate::land::COUNT * crate::scene::reflection::SIDE) as u32; 2],
            TextureFormat::Rgba32Uint,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        );
        let paving = image(
            d,
            "shared hardscape and maintained ground",
            [(crate::land::COUNT * crate::scene::fabric::PAVING) as u32; 2],
            TextureFormat::Rg8Unorm,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        );
        let field = image(
            d,
            "city data",
            [FIELD_SIZE as u32, FIELD_HEIGHT as u32],
            TextureFormat::Rgba8Unorm,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        );
        let glow = night::Glow::new(d);
        let noise = noise_atlas(d, &queue);
        let details = d
            .create_texture_with_data(
                &queue,
                &TextureDescriptor {
                    label: Some("pavement, turf, lettering, shop windows and lobbies"),
                    size: Extent3d {
                        depth_or_array_layers: crate::material::LAYERS,
                        ..extent([crate::material::WIDTH as u32; 2])
                    },
                    mip_level_count: 11,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: TextureFormat::Rgba8Unorm,
                    usage: TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                util::TextureDataOrder::LayerMajor,
                bytemuck::cast_slice(&crate::material::atlas()),
            )
            .create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2Array),
                ..Default::default()
            });
        let crowns = crate::foliage::materials();
        let leaves = d
            .create_texture_with_data(
                &queue,
                &TextureDescriptor {
                    label: Some("branch projections"),
                    size: Extent3d {
                        depth_or_array_layers: crate::foliage::LAYERS,
                        ..extent(crate::foliage::SIZE)
                    },
                    mip_level_count: crate::foliage::LEVELS,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: TextureFormat::Rgba8Unorm,
                    usage: TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                util::TextureDataOrder::LayerMajor,
                bytemuck::cast_slice(&crowns),
            )
            .create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2Array),
                ..Default::default()
            });
        let linear = d.create_sampler(&SamplerDescriptor {
            label: Some("repeat mipmapped"),
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            ..Default::default()
        });
        // Ground seen at a low angle needs more than one mip per pixel.
        let ground = d.create_sampler(&SamplerDescriptor {
            label: Some("repeat anisotropic"),
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            anisotropy_clamp: 4,
            ..Default::default()
        });
        let layers = BindingType::Texture {
            sample_type: TextureSampleType::Float { filterable: true },
            view_dimension: TextureViewDimension::D2Array,
            multisampled: false,
        };
        let group_layout = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("world textures"),
            entries: &[
                layout_entry(
                    0,
                    BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                layout_entry(1, tex(TextureSampleType::Float { filterable: false })),
                layout_entry(2, tex(TextureSampleType::Float { filterable: true })),
                layout_entry(3, BindingType::Sampler(SamplerBindingType::Filtering)),
                layout_entry(4, tex(TextureSampleType::Float { filterable: true })),
                layout_entry(5, layers),
                layout_entry(6, layers),
                layout_entry(7, tex(TextureSampleType::Float { filterable: true })),
                layout_entry(8, tex(TextureSampleType::Float { filterable: true })),
                layout_entry(9, tex(TextureSampleType::Float { filterable: true })),
                layout_entry(10, layers),
                layout_entry(11, tex(TextureSampleType::Float { filterable: true })),
                layout_entry(12, BindingType::Sampler(SamplerBindingType::Filtering)),
                layout_entry(13, tex(TextureSampleType::Float { filterable: true })),
                layout_entry(14, layers),
                layout_entry(
                    15,
                    BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                layout_entry(16, tex(TextureSampleType::Uint)),
                layout_entry(
                    17,
                    BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
            ],
        });
        let group = d.create_bind_group(&BindGroupDescriptor {
            label: Some("region"),
            layout: &group_layout,
            entries: &[
                entry(0, uniform.as_entire_binding()),
                entry(
                    1,
                    BindingResource::TextureView(&land_texture.create_view(&Default::default())),
                ),
                entry(2, BindingResource::TextureView(&noise)),
                entry(3, BindingResource::Sampler(&linear)),
                entry(
                    4,
                    BindingResource::TextureView(&field.create_view(&Default::default())),
                ),
                entry(5, BindingResource::TextureView(&leaves)),
                entry(6, BindingResource::TextureView(&details)),
                entry(
                    7,
                    BindingResource::TextureView(&glow.texture.create_view(&Default::default())),
                ),
                entry(
                    8,
                    BindingResource::TextureView(&soil.create_view(&Default::default())),
                ),
                entry(
                    9,
                    BindingResource::TextureView(&paving.create_view(&Default::default())),
                ),
                entry(10, BindingResource::TextureView(&earth)),
                entry(
                    11,
                    BindingResource::TextureView(&erosion.create_view(&Default::default())),
                ),
                entry(12, BindingResource::Sampler(&ground)),
                entry(
                    13,
                    BindingResource::TextureView(&current.create_view(&Default::default())),
                ),
                entry(14, BindingResource::TextureView(&ripples)),
                entry(15, wakes.as_entire_binding()),
                entry(
                    16,
                    BindingResource::TextureView(&fronts.create_view(&Default::default())),
                ),
                entry(17, drawings.as_entire_binding()),
            ],
        });
        let light_layout = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("directional shadows"),
            entries: &[
                layout_entry(0, tex(TextureSampleType::Depth)),
                layout_entry(1, BindingType::Sampler(SamplerBindingType::Comparison)),
                layout_entry(2, tex(TextureSampleType::Depth)),
                layout_entry(3, tex(TextureSampleType::Depth)),
            ],
        });
        let map = std::array::from_fn(|_| {
            image(
                d,
                "sun depth",
                [SHADOW; 2],
                DEPTH,
                TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            )
            .create_view(&Default::default())
        });
        let moving = image(
            d,
            "traffic depth",
            [1024; 2],
            DEPTH,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
        )
        .create_view(&Default::default());
        let comparison = d.create_sampler(&SamplerDescriptor {
            compare: Some(CompareFunction::LessEqual),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let light_group = std::array::from_fn(|i| {
            d.create_bind_group(&BindGroupDescriptor {
                label: Some("shadow lookup"),
                layout: &light_layout,
                entries: &[
                    entry(0, BindingResource::TextureView(&map[i])),
                    entry(1, BindingResource::Sampler(&comparison)),
                    entry(2, BindingResource::TextureView(&moving)),
                    entry(3, BindingResource::TextureView(&map[1 - i])),
                ],
            })
        });
        let shadow = Shadow {
            transition: ShadowTransition::default(),
            map,
            moving,
            group: light_group,
            matrix: Mat4::IDENTITY,
            anchor: Vec3::ZERO,
            center: Vec3::ZERO,
            direction: Vec3::ZERO,
            radius: 0.,
            revision: 0,
        };
        let layout = d.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&group_layout), Some(&light_layout)],
            immediate_size: 0,
        });
        let shadow_layout = d.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&group_layout)],
            immediate_size: 0,
        });
        let shader = d.create_shader_module(ShaderModuleDescriptor {
            label: Some("world"),
            source: ShaderSource::Wgsl(WORLD_SHADER.into()),
        });
        let terrain = pipeline(
            d,
            &layout,
            &shader,
            WORLD,
            "terrain_vertex",
            Some("terrain_fragment"),
        );
        let exterior = pipeline(
            d,
            &layout,
            &shader,
            WORLD,
            "surround_vertex",
            Some("terrain_fragment"),
        );
        let walls = pipeline(
            d,
            &layout,
            &shader,
            WORLD,
            "object_vertex",
            Some("depth_fragment"),
        );
        let facades = pipeline(
            d,
            &layout,
            &shader,
            WORLD,
            "object_vertex",
            Some("facade_fragment"),
        );
        let crowns = pipeline(
            d,
            &layout,
            &shader,
            WORLD,
            "object_vertex",
            Some("crown_fragment"),
        );
        let map_plots = pipeline(
            d,
            &layout,
            &shader,
            WORLD,
            "object_vertex",
            Some("map_plot_fragment"),
        );
        let water = pipeline(
            d,
            &layout,
            &shader,
            WORLD,
            "object_vertex",
            Some("water_fragment"),
        );
        let finishes = [
            (Shape::Slab, "slab_fragment"),
            (Shape::Metal, "metal_fragment"),
            (Shape::Pavement, "pavement_fragment"),
            (Shape::Street, "street_fragment"),
        ]
        .map(|(shape, entry)| {
            (
                shape,
                pipeline(d, &layout, &shader, WORLD, "object_vertex", Some(entry)),
            )
        });
        #[cfg(feature = "households")]
        let household = household::Household::new(
            d,
            prints.join().expect("preparing interior materials"),
            &light_layout,
            &uniform,
            &noise,
            &linear,
        );
        let props = pipeline(
            d,
            &layout,
            &shader,
            WORLD,
            "object_vertex",
            Some("object_fragment"),
        );
        let sky = pipeline(
            d,
            &layout,
            &shader,
            WORLD,
            "sky_vertex",
            Some("sky_fragment"),
        );
        let precipitation = pipeline(
            d,
            &layout,
            &shader,
            WORLD,
            "fall_vertex",
            Some("fall_fragment"),
        );
        let markings = pipeline(
            d,
            &layout,
            &shader,
            WORLD,
            "object_vertex",
            Some("paint_fragment"),
        );
        let sheets = pipeline(
            d,
            &layout,
            &shader,
            WORLD,
            "sheet_vertex",
            Some("sheet_fragment"),
        );
        let cast = pipeline(d, &shadow_layout, &shader, format, "shadow_object", None);
        let cast_leaves = pipeline(
            d,
            &shadow_layout,
            &shader,
            format,
            "shadow_leaf",
            Some("shadow_mask"),
        );
        let cast_land = pipeline(d, &shadow_layout, &shader, format, "shadow_terrain", None);
        let gui = egui_wgpu::Renderer::new(d, format, Default::default());
        let r = Self {
            timer: None,
            pacer,
            trace: false,
            finish: Finish::new(d, format, size, &depth, &uniform),
            lamps: lamps::Lamps::new(d, &depth, &uniform),
            depth,
            offscreen,
            readback: None,
            surface,
            format,
            size,
            vertex,
            index,
            spans: meshes.spans,
            fixed: Stream::new(d),
            transient: Stream::new(d),
            cached: Visible::default(),
            last_view: None,
            last_overlay: Default::default(),
            uniform,
            wakes,
            land_texture,
            soil,
            erosion,
            current,
            paving,
            fronts,
            reflected: vec![None; crate::land::COUNT * crate::land::COUNT],
            paved: vec![None; crate::land::COUNT * crate::land::COUNT],
            field,
            glow,
            group,
            shadow,
            terrain,
            exterior,
            surround: Surround::new(d, land),
            finishes,
            props,
            #[cfg(feature = "households")]
            household,
            water,
            map_plots,
            facades,
            crowns,
            markings,
            walls,
            sky,
            precipitation,
            sheets,
            plots: Stream::allocate(d, 4096),
            cast,
            cast_leaves,
            cast_land,
            gui,
            device,
            queue,
            adapter_name,
        };
        r.write_elevations(land);
        r
    }

    fn target(d: &Device, size: [u32; 2], format: TextureFormat) -> Texture {
        image(
            d,
            "capture",
            size,
            format,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        )
    }
    pub fn set_land(&mut self, land: &Land) {
        self.glow.revision = None;
        self.last_view = None;
        self.finish.reset();
        self.shadow.revision = u64::MAX;
        self.surround = Surround::new(&self.device, land);
        self.write_elevations(land);
    }

    fn write_elevations(&self, land: &Land) {
        self.queue.write_texture(
            self.land_texture.as_image_copy(),
            bytemuck::cast_slice(&land.samples),
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(GRID as u32 * 16),
                rows_per_image: None,
            },
            self.land_texture.size(),
        );
        self.queue.write_texture(
            self.soil.as_image_copy(),
            bytemuck::cast_slice(&soil::atlas(land)),
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(GRID as u32 * 4),
                rows_per_image: None,
            },
            self.soil.size(),
        );
        self.queue.write_texture(
            self.current.as_image_copy(),
            bytemuck::cast_slice(&land.current().pixels),
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(crate::land::current::CELLS as u32 * 4),
                rows_per_image: None,
            },
            self.current.size(),
        );
        let carved = erosion::atlas(land);
        let mut start = 0;
        for level in 0..erosion::LEVELS {
            let width = erosion::WIDTH >> level;
            let mut target = self.erosion.as_image_copy();
            target.mip_level = level;
            self.queue.write_texture(
                target,
                bytemuck::cast_slice(&carved[start..start + width * width]),
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width as u32 * 4),
                    rows_per_image: None,
                },
                extent([width as u32; 2]),
            );
            start += width * width;
        }
    }

    fn write_fronts(&mut self, scene: &Scene) {
        use crate::{land::COUNT, scene::reflection::SIDE};
        const BLANK: &[[u32; 4]] = &[[0; 4]; SIDE * SIDE];
        for (k, (chunk, last)) in scene.chunks.iter().zip(&mut self.reflected).enumerate() {
            match (&chunk.reflection, &*last) {
                (Some(a), Some(b)) if Arc::ptr_eq(a, b) => continue,
                (None, None) => continue,
                _ => {}
            }
            last.clone_from(&chunk.reflection);
            let mut target = self.fronts.as_image_copy();
            target.origin = Origin3d {
                x: (k % COUNT * SIDE) as u32,
                y: (k / COUNT * SIDE) as u32,
                z: 0,
            };
            self.queue.write_texture(
                target,
                bytemuck::cast_slice(last.as_deref().unwrap_or(BLANK)),
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(16 * SIDE as u32),
                    rows_per_image: None,
                },
                extent([SIDE as u32; 2]),
            );
        }
    }

    /// Upload the chunks whose allocation has changed since the last frame.
    fn write_paving(&mut self, scene: &crate::scene::Scene) {
        use crate::{land::COUNT, scene::fabric::PAVING};
        let mut surface = [[0u8; 2]; PAVING * PAVING];
        for (k, (chunk, last)) in scene.chunks.iter().zip(&mut self.paved).enumerate() {
            let same = match (&chunk.paving, &*last) {
                (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            };
            if same {
                continue;
            }
            last.clone_from(&chunk.paving);
            let mut target = self.paving.as_image_copy();
            target.origin = Origin3d {
                x: (k % COUNT * PAVING) as u32,
                y: (k / COUNT * PAVING) as u32,
                z: 0,
            };
            if let Some(cells) = &chunk.paving {
                for (to, &cell) in surface.iter_mut().zip(cells.iter()) {
                    *to = crate::scene::fabric::surface(cell);
                }
            } else {
                surface.fill([0; 2]);
            }
            self.queue.write_texture(
                target,
                bytemuck::cast_slice(&surface),
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some((2 * PAVING) as u32),
                    rows_per_image: None,
                },
                extent([PAVING as u32; 2]),
            );
        }
    }

    pub fn set_field(&self, pixels: &[[u8; 4]]) {
        self.queue.write_texture(
            self.field.as_image_copy(),
            bytemuck::cast_slice(pixels),
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(FIELD_SIZE as u32 * 4),
                rows_per_image: None,
            },
            self.field.size(),
        );
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        if size.contains(&0) {
            return;
        }
        self.size = size;
        self.readback = None;
        self.offscreen = None;
        if let Some((s, c)) = &mut self.surface {
            c.width = size[0];
            c.height = size[1];
            s.configure(&self.device, c);
        } else {
            self.offscreen = Some(Self::target(&self.device, size, self.format));
        }
        self.depth = depth(&self.device, size, self.surface.is_none());
        self.lamps.resize(&self.device, &self.depth, &self.uniform);
        self.finish
            .resize(&self.device, size, &self.depth, &self.uniform);
        // The output resolution also changes which roof features and
        // foliage cast shadows. Discard the older caster list with it.
        self.shadow.radius = 0.;
        self.last_view = None;
    }

    pub fn present_mode(&self) -> Option<PresentMode> {
        self.surface.as_ref().map(|(_, c)| c.present_mode)
    }
    pub fn start_timing(&mut self, frames: usize, trace: bool) {
        self.trace = trace;
        self.timer = gpu_clock::GpuClock::new(&self.device, frames);
    }
    pub fn finish_timing(&mut self) -> Option<Vec<f64>> {
        self.trace = false;
        self.timer.take()?.collect(&self.device, &self.queue)
    }

    /// Windows flip-model statistics belong to the configured DX12 swap chain.
    /// A Vulkan, Metal, headless or unsupported surface has no DXGI sample.
    pub fn display_counters(&self) -> Option<crate::benchmark::Present> {
        #[cfg(windows)]
        {
            let (surface, _) = self.surface.as_ref()?;
            // SAFETY: The surface stays borrowed for the whole query, on the
            // render thread. We only read the counters and drop the cloned
            // COM reference before the next present, resize or destruction.
            let dx = unsafe { surface.as_hal::<wgpu::hal::api::Dx12>() }?;
            let swap = dx.swap_chain()?;
            let mut stats = Default::default();
            // SAFETY: stats is a valid, writable DXGI_FRAME_STATISTICS.
            unsafe { swap.GetFrameStatistics(&mut stats) }.ok()?;
            // SAFETY: The same swap chain is valid for this read-only call.
            let submitted = unsafe { swap.GetLastPresentCount() }.ok()?;
            (stats.PresentCount != 0 || stats.PresentRefreshCount != 0).then_some(
                crate::benchmark::Present {
                    submitted,
                    shown: stats.PresentCount,
                    refresh: stats.PresentRefreshCount,
                    sync: stats.SyncRefreshCount,
                    qpc: stats.SyncQPCTime,
                },
            )
        }
        #[cfg(not(windows))]
        None
    }

    pub fn wait(&self) {
        self.device
            .poll(PollType::wait_indefinitely())
            .expect("GPU completion");
    }

    /// Make two complete passes over the eight positions of the temporal
    /// filter at the same instant. Clone only the live GPU handles, so a
    /// photograph can't disturb the window, its history or a pending HUD.
    pub(crate) fn city_photo(&mut self, f: Frame<'_>) {
        debug_assert_eq!(f.photos.shot(), Some(Shot::City4K));
        debug_assert!(f.capture.is_none() && f.gui.is_none());
        if self.device.limits().max_texture_dimension_2d < UHD[0] {
            f.photos
                .reject("This graphics adapter does not support a 3840 pixel target");
            return;
        }
        let surface = self.surface.take();
        let offscreen = self.offscreen.take();
        let readback = self.readback.take();
        let size = self.size;
        let finish = self.finish.clone();
        let depth = self.depth.clone();
        let overlay = self.last_overlay;
        self.resize(UHD);
        let mut idle = Photos::default();
        for _ in 0..15 {
            self.draw_frame(Frame {
                gui: None,
                photos: &mut idle,
                ..f
            });
        }
        self.draw_frame(f);
        self.surface = surface;
        self.size = size;
        self.offscreen = offscreen;
        self.readback = readback;
        self.finish = finish;
        self.depth = depth;
        self.lamps.resize(&self.device, &self.depth, &self.uniform);
        self.last_view = None;
        self.last_overlay = overlay;
        self.shadow.radius = 0.;
    }

    pub fn frame(&mut self, mut f: Frame<'_>) -> Option<Counts> {
        // A resized or temporarily lost surface can skip a frame. Still apply
        // the font atlas update or later partial updates have no destination.
        let free = f.gui.as_mut().map(|(_, out)| {
            for (id, deltas) in out.textures_delta.set.drain() {
                for delta in deltas {
                    self.gui
                        .update_texture(&self.device, &self.queue, id, &delta);
                }
            }
            std::mem::take(&mut out.textures_delta.free)
        });
        let stats = self.draw_frame(f);
        if let Some(ids) = free {
            for id in ids {
                self.gui.free_texture(&id);
            }
        }
        stats
    }
    fn draw_frame(&mut self, f: Frame<'_>) -> Option<Counts> {
        let mut last = self.trace.then(Instant::now);
        let mut lap = || {
            let Some(t) = &mut last else { return 0. };
            let now = Instant::now();
            let ms = (now - *t).as_secs_f64() * 1000.;
            *t = now;
            ms
        };
        let mut stats = Counts {
            pacing: self.pacing(),
            ..Default::default()
        };
        let v = f.view;
        self.write_paving(f.scene);
        if self
            .last_view
            .is_none_or(|(_, _, r, _)| r != f.scene.revision)
        {
            self.write_fronts(f.scene);
        }
        let d = &self.device;
        let q = &self.queue;
        let angle = (f.hour - 6.) * std::f32::consts::PI / 12.;
        let climate = f.climate;
        // Flatten the winter arc without shifting the clock's dawn and dusk.
        let tilt = climate.season.dot(vec3(0.10, 0.17, 0.36));
        let sun = vec3(
            angle.cos(),
            angle.sin() * (0.87 - tilt),
            (0.48 + tilt) * angle.sin() + 0.19,
        )
        .normalize();
        use crate::overlay::Layer;
        if sun.y < 0.17 && f.overlay == Layer::None {
            self.glow.update(q, f.scene.revision, f.city, f.simulation);
        }
        if self.last_overlay != f.overlay {
            // The street plan, coloured plot maps and ordinary play use
            // three different sets of instances, even at the same camera.
            if matches!(f.overlay, Layer::None | Layer::Traffic)
                || matches!(self.last_overlay, Layer::None | Layer::Traffic)
            {
                self.last_view = None;
                self.shadow.radius = 0.;
            }
            self.last_overlay = f.overlay;
            self.finish.reset();
        }
        if self.last_view.is_none_or(|(eye, at, rev, lens)| {
            // Changing between an interior perspective and a portrait can
            // widen the view without moving the pivot more than a metre.
            rev != f.scene.revision
                || (v.range() < 150. && (v.lens.scale / lens - 1.).abs() > 0.03)
                || outside_cache(v, eye, at, f.scene.growing)
        }) {
            f.scene.build(f.land, v, &mut self.cached, f.overlay);
            stats.cpu.scene = lap();
            let wakes = Wakes::build(v.lens, &mut self.cached.wakes);
            q.write_buffer(&self.wakes, 0, bytemuck::bytes_of(&wakes));
            self.fixed.upload(d, q, self.cached.active());
            stats.cpu.upload = lap();
            self.last_view = Some((v.eye, v.target, f.scene.revision, v.lens.scale));
        }
        self.transient.upload(d, q, std::slice::from_ref(f.dynamic));
        let plots: &[u8] = bytemuck::cast_slice(f.sheets);
        if plots.len() as u64 > self.plots.size() {
            self.plots = Stream::allocate(d, (plots.len() as u64).next_power_of_two());
        }
        if !plots.is_empty() {
            q.write_buffer(&self.plots, 0, plots);
        }
        stats.instances = self.fixed.instances + self.transient.instances;
        stats.chunks = self.cached.chunks();
        // Assemble the visible city while the previous frame is still in
        // flight. Acquiring earlier would block this CPU work on the swapchain.
        // Keep temporal history and shadow updates after a successful acquire.
        stats.cpu.encode = lap();
        let mut photo = f.photos.include_hud();
        if photo.is_some()
            && !matches!(
                self.format.remove_srgb_suffix(),
                TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm
            )
        {
            f.photos.reject("Unsupported display colour format");
            photo = None;
        }
        let offscreen_photo = photo.is_some()
            && self
                .surface
                .as_ref()
                .is_some_and(|(_, c)| !c.usage.contains(TextureUsages::COPY_SRC));
        let output = if f.capture.is_none()
            && !offscreen_photo
            && let Some((s, c)) = &mut self.surface
        {
            match s.get_current_texture() {
                CurrentSurfaceTexture::Success(frame)
                | CurrentSurfaceTexture::Suboptimal(frame) => Some(frame),
                CurrentSurfaceTexture::Lost | CurrentSurfaceTexture::Outdated => {
                    s.configure(&self.device, c);
                    return None;
                }
                _ => return None,
            }
        } else {
            None
        };
        stats.cpu.acquire = lap();
        let target = &if let Some(frame) = &output {
            frame.texture.clone()
        } else {
            self.offscreen
                .get_or_insert_with(|| Self::target(&self.device, self.size, self.format))
                .clone()
        };
        let color = target.create_view(&Default::default());
        let cast_now = self.shadow.update(v, sun, f.scene.revision);
        let (view_proj, reproject, mut camera, [dx, dy]) =
            self.finish
                .prepare(v, self.size, f.hour, f.overlay != Layer::None);
        camera[3] = f.traffic_time;
        let offset = |salt| {
            use crate::land::{DEFAULT_SEED, random};
            random(f.land.seed ^ salt) - random(DEFAULT_SEED ^ salt)
        };
        // Fade local drops out on the climb to planning scale. Distant rain
        // and snow still affect light, air, water and the surfaces below.
        let fall = 1. - crate::land::smooth(115., 1020., v.range());
        let globals = Uniforms {
            view_proj,
            reproject,
            // Undo the raster offset, then use the separate rigid and
            // projection inverses used by the picking rays. Inverting the
            // rounded product here is unstable on long planning lenses.
            inverse: v.inv
                * Mat4::from_translation(vec3(
                    -2. * dx / self.size[0] as f32,
                    2. * dy / self.size[1] as f32,
                    0.,
                )),
            light: self.shadow.matrix,
            previous_light: self.shadow.transition.previous,
            shadow_blend: self.shadow.transition.blend(),
            eye_time: v.eye.extend(f.seconds).to_array(),
            sun: sun.extend(f.hour).to_array(),
            camera,
            season: climate.season.extend(climate.pack).to_array(),
            weather: [climate.cloud, climate.rain, climate.snow, climate.storm],
            air: [climate.fog, climate.wet, offset(0xb01a), offset(0xd304)],
            fall: [
                self.size[1] as f32 / self.size[0] as f32,
                2. / self.size[1] as f32,
                fall,
                RAIN_DROPS as f32,
            ],
            lens: [v.lens.scale, v.altitude(), v.focal(), v.far],
            raster: [
                dx,
                dy,
                v.lens.detail_end(crate::architecture::BLOCK),
                v.lens.detail,
            ],
            params: [
                self.shadow.radius,
                (f.overlay != Layer::None) as u8 as f32,
                f.grid as u8 as f32,
                self.format.is_srgb() as u8 as f32,
            ],
        };
        q.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&globals));
        #[cfg(feature = "households")]
        self.household
            .prepare(d, q, f.dynamic, sun, view_proj, self.size[1]);
        let mut encoder = d.create_command_encoder(&CommandEncoderDescriptor {
            label: Some("frame"),
        });
        if let Some(timer) = &self.timer {
            timer.start(&mut encoder);
        }
        #[cfg(feature = "households")]
        self.household.draw_mirror(
            &mut encoder,
            &self.vertex,
            &self.index,
            &self.spans,
            &mut stats,
        );
        let attachment = |view, clear| RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(Operations {
                load: LoadOp::Clear(clear),
                store: StoreOp::Store,
            }),
            stencil_ops: None,
        };
        if cast_now {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("sun"),
                color_attachments: &[],
                depth_stencil_attachment: Some(attachment(
                    &self.shadow.map[self.shadow.transition.current],
                    1.,
                )),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_vertex_buffer(0, self.vertex.slice(..));
            pass.set_index_buffer(self.index.slice(..), IndexFormat::Uint32);
            pass.set_pipeline(&self.cast_land);
            self.fixed.draw(&mut pass, &self.spans, 0..4, &mut stats);
            pass.set_pipeline(&self.cast);
            let trees = Shape::Crown as usize;
            let cars = Shape::Sedan as usize;
            self.fixed
                .draw_ranges(&mut pass, &self.spans, 4..trees, &mut stats, true);
            self.fixed.draw_ranges(
                &mut pass,
                &self.spans,
                cars..Shape::Meadow as usize,
                &mut stats,
                true,
            );
            pass.set_pipeline(&self.cast_leaves);
            self.fixed
                .draw_ranges(&mut pass, &self.spans, trees..cars, &mut stats, true);
        }

        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("moving shadows"),
                color_attachments: &[],
                depth_stencil_attachment: Some(attachment(&self.shadow.moving, 1.)),
                ..Default::default()
            });
            if sun.y > 0. && self.shadow.radius < 2100. && self.transient.instances != 0 {
                pass.set_bind_group(0, &self.group, &[]);
                pass.set_vertex_buffer(0, self.vertex.slice(..));
                pass.set_index_buffer(self.index.slice(..), IndexFormat::Uint32);
                pass.set_pipeline(&self.cast);
                self.transient.draw_ranges(
                    &mut pass,
                    &self.spans,
                    4..Shape::Markings as usize,
                    &mut stats,
                    true,
                );
                #[cfg(feature = "households")]
                self.household.cast_garden(&mut pass, &mut stats);
            }
        }
        #[cfg(feature = "households")]
        self.household.cast(&mut encoder, self, sun, &mut stats);
        let colors = |view, load| RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: Operations {
                load,
                store: StoreOp::Store,
            },
        };
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("land and city"),
                color_attachments: &[Some(colors(
                    &self.finish.color,
                    LoadOp::Clear(Color::BLACK),
                ))],
                depth_stencil_attachment: Some(attachment(&self.depth, 0.)),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_bind_group(1, &self.shadow.group[self.shadow.transition.current], &[]);
            pass.set_vertex_buffer(0, self.vertex.slice(..));
            pass.set_index_buffer(self.index.slice(..), IndexFormat::Uint32);
            // Hide the backs of blocks before the expensive facade pass.
            let wall = Shape::Wall as usize;
            let end = Shape::Slab as usize;
            if self.fixed.ranges[wall..end].iter().any(|r| !r.is_empty()) {
                pass.set_pipeline(&self.walls);
                self.fixed
                    .draw(&mut pass, &self.spans, wall..end, &mut stats);
                // Only fully opaque walls reach this pass. The colour
                // entry point rejects hidden pixels before shading rooms.
                pass.set_pipeline(&self.facades);
                self.fixed
                    .draw(&mut pass, &self.spans, wall..end, &mut stats);
            }
            // Fill the depth buffer with the city first. A dense block can
            // hide hundreds of thousands of expensive terrain samples.
            // The sea plane needs the opposite order to clip against land.
            let trees = Shape::Crown as usize;
            let cars = Shape::Sedan as usize;
            for &(shape, ref pipeline) in &self.finishes {
                let batch = shape as usize;
                if !self.fixed.ranges[batch].is_empty() {
                    pass.set_pipeline(pipeline);
                    self.fixed
                        .draw(&mut pass, &self.spans, batch..batch + 1, &mut stats);
                }
            }
            let props = Shape::Box as usize;
            pass.set_pipeline(&self.props);
            self.fixed
                .draw(&mut pass, &self.spans, props..trees, &mut stats);
            pass.set_pipeline(&self.crowns);
            self.fixed
                .draw(&mut pass, &self.spans, trees..cars, &mut stats);
            pass.set_pipeline(&self.props);
            self.fixed.draw(
                &mut pass,
                &self.spans,
                cars..Shape::MapPlot as usize,
                &mut stats,
            );
            let plots = Shape::MapPlot as usize;
            if !self.fixed.ranges[plots].is_empty() {
                pass.set_pipeline(&self.map_plots);
                self.fixed
                    .draw(&mut pass, &self.spans, plots..plots + 1, &mut stats);
            }
            pass.set_pipeline(&self.terrain);
            self.fixed.draw(&mut pass, &self.spans, 0..4, &mut stats);
            // Add parking paint, garden paths and ploughed earth to the
            // existing ground. Its depth, reflection and shadow stay intact.
            let marks = Shape::Markings as usize;
            if !self.fixed.ranges[marks].is_empty() {
                pass.set_pipeline(&self.markings);
                self.fixed
                    .draw(&mut pass, &self.spans, marks..marks + 1, &mut stats);
            }
            pass.set_pipeline(&self.water);
            self.fixed.draw(
                &mut pass,
                &self.spans,
                Shape::Water as usize..SHAPES,
                &mut stats,
            );
            pass.set_pipeline(&self.props);
            #[cfg(feature = "households")]
            let end = Shape::HomeBox as usize;
            #[cfg(not(feature = "households"))]
            let end = SHAPES;
            self.transient
                .draw(&mut pass, &self.spans, 4..end, &mut stats);
            #[cfg(feature = "households")]
            self.household.draw(&mut pass, self, &mut stats);
            #[cfg(feature = "households")]
            if self.transient.ranges[plots..].iter().any(|r| !r.is_empty()) {
                pass.set_pipeline(&self.props);
                self.transient
                    .draw(&mut pass, &self.spans, plots..SHAPES, &mut stats);
            }
            if v.sees_surround() {
                pass.set_pipeline(&self.exterior);
                self.surround.draw(&mut pass, &mut stats);
            }
            pass.set_pipeline(&self.sky);
            pass.draw(0..3, 0..1);
            stats.draws += 1;
            #[cfg(feature = "households")]
            self.household.glaze(&mut pass, self, &mut stats);
            if !f.sheets.is_empty() {
                pass.set_pipeline(&self.sheets);
                pass.set_vertex_buffer(0, self.plots.slice(..));
                pass.draw(0..SHEET, 0..f.sheets.len() as u32);
                stats.draws += 1;
                stats.instances += f.sheets.len();
                stats.triangles += f.sheets.len() * SHEET as usize / 3;
            }
            // Two disjoint instance ranges let a cold front carry both types
            // of precipitation in one draw. No dynamic particle buffers.
            let rain = climate.rain * fall > 0.002;
            let snow = climate.snow * fall > 0.002;
            if rain || snow {
                let first = if rain { 0 } else { RAIN_DROPS };
                let end = if snow {
                    RAIN_DROPS + SNOW_FLAKES
                } else {
                    RAIN_DROPS
                };
                pass.set_pipeline(&self.precipitation);
                pass.draw(0..4, first..end);
                stats.draws += 1;
                stats.instances += (end - first) as usize;
                stats.triangles += 2 * (end - first) as usize;
            }
        }

        if f.overlay == Layer::None {
            self.lamps
                .gather(v, self.cached.active(), f.dynamic, sun, &self.glow);
            self.lamps
                .draw(d, q, &mut encoder, &self.finish.color, &mut stats);
        }
        self.finish.draw(&mut encoder, &color);
        stats.draws += 1;
        // Take a clean photo before egui, so the on-screen HUD never blinks.
        let pending = photo.map(|_| Readback::new(d, self.size, self.format));
        if let (Some(false), Some(copy)) = (photo, &pending) {
            copy.copy(&mut encoder, target);
        }
        if let Some((context, out)) = f.gui {
            let screen = egui_wgpu::ScreenDescriptor {
                size_in_pixels: self.size,
                pixels_per_point: out.pixels_per_point,
            };
            let jobs = context.tessellate(out.shapes, out.pixels_per_point);
            let extra = self.gui.update_buffers(d, q, &mut encoder, &jobs, &screen);
            if !extra.is_empty() {
                q.submit(extra);
            }
            let pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("HUD"),
                color_attachments: &[Some(colors(&color, LoadOp::Load))],
                ..Default::default()
            });
            self.gui.render(&mut pass.forget_lifetime(), &jobs, &screen);
            // Each nonempty egui scissor with a bound mesh is one indexed
            // draw. Annex does not use callback painters.
            stats.hud_draws = jobs
                .iter()
                .filter(|job| {
                    let egui::epaint::Primitive::Mesh(mesh) = &job.primitive else {
                        return false;
                    };
                    let clip = job.clip_rect;
                    (0..2).all(|i| {
                        let pixel = |x: f32| {
                            ((x * screen.pixels_per_point).round() as u32).min(self.size[i])
                        };
                        pixel(clip.max[i]) > pixel(clip.min[i])
                    }) && self.gui.texture(&mesh.texture_id).is_some()
                })
                .count();
            stats.draws += stats.hud_draws;
        }

        if let (Some(true), Some(copy)) = (photo, &pending) {
            copy.copy(&mut encoder, target);
        }
        if let Some(timer) = &mut self.timer {
            timer.end(&mut encoder);
        }
        let commands = encoder.finish();
        stats.cpu.encode += lap();
        let submission = q.submit([commands]);
        stats.cpu.submit = lap();
        if let Some(output) = output {
            if stats.pacing.limit().is_some() {
                self.pacer.wait();
                stats.cpu.pacing = lap();
            }
            q.present(output);
            stats.cpu.present = lap();
        }
        if let Some(copy) = pending {
            f.photos.submit(copy, d.clone(), submission);
        }
        if let Some(path) = f.capture {
            let pixels = self.rgba();
            self.save_png(path, &pixels);
        }
        Some(stats)
    }

    /// A new floor, edit or facade occupies the same screen pixels as
    /// its predecessor. Depth rejection alone cannot tell them apart.
    #[cfg(feature = "households")]
    pub(crate) fn discard_samples(&mut self) {
        self.finish.reset();
    }

    /// Make a comparison independent of the previous camera's visibility
    /// list and temporal samples. Used only by the visual regression run.
    pub fn reset_view(&mut self) {
        self.glow.revision = None;
        self.last_view = None;
        self.finish.reset();
    }

    /// Synchronous transfer for scripted, offscreen verification and recordings.
    /// Normal play allocates no staging buffer unless a photo is requested.
    pub fn rgba(&mut self) -> Vec<u8> {
        self.capture_pixels(
            self.offscreen.clone().expect("offscreen render target"),
            true,
        )
    }

    /// Reuse the colour transfer buffer for a depth measurement. Only the
    /// offscreen stability test requests this additional transfer.
    pub fn depth_pixels(&mut self) -> Vec<f32> {
        self.capture_pixels(self.depth.texture().clone(), false)
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(f32::from_le_bytes)
            .collect()
    }

    /// The alpha band identifies opaque people before post-processing or UI.
    #[cfg(feature = "households")]
    pub fn world_rgba(&mut self) -> Vec<u8> {
        assert!(self.offscreen.is_some());
        self.capture_pixels(self.finish.color.texture().clone(), false)
    }
    fn capture_pixels(&mut self, target: Texture, display: bool) -> Vec<u8> {
        let buffer = self
            .readback
            .get_or_insert_with(|| Readback::new(&self.device, self.size, self.format));
        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("capture"),
            });
        buffer.copy(&mut encoder, &target);
        let submission = self.queue.submit([encoder.finish()]);
        if !display {
            buffer.bytes(&self.device, submission)
        } else {
            buffer.pixels(&self.device, submission)
        }
        .expect("readback")
    }

    pub fn save_png(&self, path: &Path, pixels: &[u8]) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let file = std::fs::File::create(path).expect("capture path");
        photo::encode(file, self.size, pixels).expect("encode capture");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_frame_of_growth_only_defers_a_small_camera_drift() {
        use crate::{
            camera::Camera,
            land::{DEFAULT_SEED, Land},
        };
        let land = Land::generate(DEFAULT_SEED);
        let view = Camera {
            distance: 1100.,
            ..Camera::default()
        }
        .view(&land, [2560, 1440]);
        let moved = |n: f32, growing| {
            let offset = glam::Vec3::X * (n * view.range());
            super::outside_cache(&view, view.eye + offset, view.target + offset, growing)
        };
        assert!(moved(0.026, false));
        assert!(!moved(0.026, true));
        assert!(moved(0.032, true));
        assert!(super::outside_cache(
            &view,
            view.eye,
            view.eye + (view.eye - view.target),
            true
        ));
    }

    #[test]
    fn shadow_map_changes_only_blend_adjacent_zoom_steps() {
        let mut maps = super::ShadowTransition::default();
        let view = glam::Mat4::IDENTITY;
        maps.advance(view, 0., 185., false);
        assert_eq!(maps.blend()[1], 0.);
        maps.advance(view, 185., 225.7, true);
        assert_eq!(maps.current, 1);
        assert_eq!(maps.previous, view);
        let mut mix = maps.blend()[1];
        assert!(mix > 0. && mix < 1.);
        for _ in 0..super::ShadowTransition::LENGTH {
            maps.advance(view, 225.7, 225.7, true);
            assert!(maps.blend()[1] < mix);
            mix = maps.blend()[1];
        }
        assert_eq!(mix, 0.);
        maps.advance(view, 225.7, 185., true);
        assert_eq!(maps.current, 0);
        assert!(maps.blend()[1] > 0.);
        maps.advance(view, 185., 185., false);
        assert_eq!(maps.blend()[1], 0.);
        maps.advance(view, 185., 820., true);
        assert_eq!(maps.blend()[1], 0.);
        assert_eq!(maps.current, 0);
    }

    #[test]
    fn validate_shader_modules_without_a_graphics_device() {
        use wgpu::naga::{
            front::wgsl,
            valid::{Capabilities, ValidationFlags, Validator},
        };
        for source in [
            super::WORLD_SHADER,
            #[cfg(feature = "households")]
            super::household::SHADER,
            include_str!("finish.wgsl"),
            include_str!("lamps.wgsl"),
        ] {
            let module =
                wgsl::parse_str(source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
            let frame = module
                .types
                .iter()
                .find(|(_, ty)| ty.name.as_deref() == Some("Frame"))
                .unwrap()
                .1;
            let wgpu::naga::TypeInner::Struct { span, .. } = frame.inner else {
                panic!("Frame needs a uniform struct")
            };
            assert_eq!(span as usize, size_of::<super::Uniforms>());
            Validator::new(ValidationFlags::all(), Capabilities::empty())
                .validate(&module)
                .unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
        }
    }
}
