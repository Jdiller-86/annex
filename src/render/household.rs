//! Everything drawn only while a home is open: rooms with their own light
//! and sun shadows, and the people who live in them.
use super::*;
use crate::life::{
    figure::{BONES, Figure, Mesh as Skin, Point, Tone, rig},
    light::{Half, Indoors, LAMPS, TALL},
};
use std::{collections::HashMap, sync::Arc};

pub(super) const SHADER: &str = concat!(
    include_str!("../world.wgsl"),
    "\n",
    include_str!("../architecture/surfaces.wgsl"),
    "\n",
    include_str!("../architecture/gardens.wgsl"),
    "\n",
    include_str!("../architecture/entrances.wgsl"),
    "\n",
    include_str!("../architecture/facades.wgsl"),
    "\n",
    include_str!("../life/room.wgsl"),
    "\n",
    include_str!("../life/people.wgsl"),
    "\n",
    include_str!("../life/mirror.wgsl")
);
mod mirror;
const SUN: u32 = 2048;
const PEOPLE: u64 = 24;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Room {
    light: Mat4,
    place: [f32; 4],
    scale: [f32; 4],
    size: [f32; 4],
    lamps: [[f32; 4]; LAMPS],
    homes: [f32; LAMPS],
    contacts: [u32; 4],
    soles: [[[f32; 4]; 2]; PEOPLE as usize * 2],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Person {
    turn: [f32; 4],
    at: [f32; 4],
    scale: [f32; 4],
    accent: [f32; 4],
    tone: Tone,
    bones: [[[f32; 4]; 2]; BONES],
    movement: [f32; 4],
    pad: [[f32; 4]; 8], // 256-byte dynamic uniform offsets
}
impl Person {
    fn new(f: &Figure, turn: glam::Quat, at: Vec3, accent: Option<Vec3>) -> Self {
        Self {
            turn: turn.to_array(),
            at: at.extend(0.).to_array(),
            scale: f.scale.extend(0.).to_array(),
            accent: accent.map_or([0.; 4], |c| c.extend(0.42).to_array()),
            tone: f.tone,
            bones: f.joints.map(|j| j.pair().map(|q| q.to_array())),
            movement: [0.; 4],
            pad: [[0.; 4]; 8],
        }
    }
}

/// The scene resolve can reproject the camera, but the character underneath
/// it can also move. Estimate that extra movement for the head, body, arms,
/// and legs from the last submitted pose, without a full velocity buffer.
struct Motion {
    model: u64,
    at: Vec3,
    samples: [Vec3; 8],
    expression: [[f32; 4]; 4],
    gaze: [f32; 2],
}
impl Motion {
    fn of(f: &Figure, turn: glam::Quat, at: Vec3) -> Self {
        let point = |i: usize, p: Vec3| turn * (f.joints[i].at(p) * f.scale);
        let head = Vec3::from_slice(&f.tone.head);
        Self {
            model: f.sculpture.id,
            at,
            samples: [
                point(rig::HEAD, head + Vec3::Z * 0.09),
                point(rig::HEAD, head + Vec3::X * 0.08),
                point(rig::CHEST, vec3(0., 1.27, 0.10)),
                point(rig::HIPS, vec3(0., 0.91, 0.11)),
                point(rig::HAND, vec3(-0.48, 0.86, 0.013)),
                point(rig::HAND + 1, vec3(0.48, 0.86, 0.013)),
                point(rig::FOOT, vec3(-0.085, 0.07, 0.08)),
                point(rig::FOOT + 1, vec3(0.085, 0.07, 0.08)),
            ],
            expression: f.tone.express,
            gaze: [f.tone.look[2], f.tone.look[3]],
        }
    }
    fn relative_to(&self, old: &Self, tall: f32) -> [f32; 4] {
        if self.model != old.model {
            return [1.; 4];
        }
        let delta = self.at - old.at;
        let face = self
            .expression
            .iter()
            .flatten()
            .zip(old.expression.iter().flatten())
            .map(|(a, b)| 0.012 * (a - b).abs())
            .chain(self.gaze.iter().zip(old.gaze).map(|(a, b)| (a - b).abs()))
            .fold(0., f32::max);
        std::array::from_fn(|i| {
            let distance = |k: usize| (delta + (self.samples[k] - old.samples[k])).length();
            let moved = distance(i * 2).max(distance(i * 2 + 1)) + if i == 0 { face } else { 0. };
            crate::land::smooth(0.20, 1.55, moved * tall / 1.7)
        })
    }
}

struct Body {
    points: Buffer,
    indices: Buffer,
    count: u32,
}
impl Body {
    fn new(d: &Device, m: &Skin) -> Self {
        let make = |label, contents, usage| {
            d.create_buffer_init(&util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };
        Self {
            points: make(
                "person",
                bytemuck::cast_slice(&m.points),
                BufferUsages::VERTEX,
            ),
            indices: make(
                "person faces",
                bytemuck::cast_slice(&m.indices),
                BufferUsages::INDEX,
            ),
            count: m.indices.len() as u32,
        }
    }
    fn draw(&self, pass: &mut RenderPass<'_>, stats: &mut Counts) {
        pass.set_vertex_buffer(0, self.points.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
        pass.draw_indexed(0..self.count, 0, 0..1);
        stats.draws += 1;
        stats.triangles += self.count as usize / 3;
        stats.instances += 1;
    }
}
struct Bodies {
    near: Body,
    far: Body,
    used: u64,
}

impl Bodies {
    fn new(d: &Device, s: &crate::life::figure::Sculpture) -> Self {
        Self {
            near: Body::new(d, &s.near),
            far: Body::new(d, &s.far),
            used: 0,
        }
    }
}

pub(super) struct Household {
    solids: RenderPipeline,
    panes: RenderPipeline,
    people: RenderPipeline,
    cast_solids: RenderPipeline,
    cast_people: RenderPipeline,
    cast_garden: RenderPipeline,
    world: BindGroup,
    layout: BindGroupLayout,
    room: Buffer,
    sun: TextureView,
    none: TextureView,
    sampler: Sampler,
    /// The room as it is lit, and the same without the map being drawn.
    groups: Option<[BindGroup; 2]>,
    // One upload shared by every piece, floor and lighting bake. City
    // sessions that never enter a home never allocate either texture.
    prints: [TextureView; 2],
    baked: u64,
    crowd: Buffer,
    crowd_group: BindGroup,
    bodies: HashMap<u64, Bodies>,
    /// Who is in this frame, and whether they are close.
    shown: Vec<(u64, bool)>,
    prior: Vec<Motion>,
    frame: u64,
    lit: bool,
    mirror: mirror::Mirror,
}

const BODY: [VertexAttribute; 6] = vertex_attr_array![
    0=>Float32x3,1=>Snorm16x4,2=>Unorm8x4,5=>Snorm16x2,3=>Uint8x4,4=>Unorm8x4
];

/// Generate and upload the original patterns alongside renderer setup.
/// A first visit must never paint 40 pictures and 28 material layers
/// or build their mip chains on the thread submitting a live frame.
pub(super) fn room_prints(d: &Device, q: &Queue) -> [TextureView; 2] {
    use crate::life::prints::*;
    let atlas = |label, side: usize, data: &[[u8; 4]]| {
        let layers = data.len() / (side * side);
        d.create_texture_with_data(
            q,
            &TextureDescriptor {
                label: Some(label),
                size: Extent3d {
                    width: side as u32,
                    height: side as u32,
                    depth_or_array_layers: layers as u32,
                },
                mip_level_count: side.ilog2() + 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba8Unorm,
                usage: TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            util::TextureDataOrder::LayerMajor,
            &with_mips(data, side),
        )
        .create_view(&Default::default())
    };
    [
        atlas("Fabric and stone", CLOTH, &CLOTH_SHEETS),
        atlas("Pictures and rugs", ART, &ART_SHEETS),
    ]
}

impl Household {
    pub fn new(
        d: &Device,
        prints: [TextureView; 2],
        shadows: &BindGroupLayout,
        view: &Buffer,
        grain: &TextureView,
        repeat: &Sampler,
    ) -> Self {
        let uniform = |dynamic| BindingType::Buffer {
            ty: BufferBindingType::Uniform,
            has_dynamic_offset: dynamic,
            min_binding_size: None,
        };
        let deep = |ty, view_dimension| BindingType::Texture {
            sample_type: ty,
            view_dimension,
            multisampled: false,
        };
        let soft = TextureSampleType::Float { filterable: true };
        let layout = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("room"),
            entries: &[
                layout_entry(0, uniform(false)),
                layout_entry(1, deep(soft, TextureViewDimension::D3)),
                layout_entry(2, deep(soft, TextureViewDimension::D3)),
                layout_entry(3, tex(TextureSampleType::Uint)),
                layout_entry(4, BindingType::Sampler(SamplerBindingType::Filtering)),
                layout_entry(5, tex(TextureSampleType::Depth)),
                layout_entry(6, deep(soft, TextureViewDimension::D2Array)),
                layout_entry(7, deep(soft, TextureViewDimension::D2Array)),
            ],
        });
        // A room needs little of the landscape, and a card may allow only
        // sixteen textures at once.
        let world = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("view from a home"),
            entries: &[
                layout_entry(0, uniform(false)),
                layout_entry(2, tex(soft)),
                layout_entry(3, BindingType::Sampler(SamplerBindingType::Filtering)),
            ],
        });
        let person = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("person"),
            entries: &[layout_entry(0, uniform(true))],
        });
        let shader = d.create_shader_module(ShaderModuleDescriptor {
            label: Some("household"),
            source: ShaderSource::Wgsl(SHADER.into()),
        });
        // The passes which draw shadows cannot read them at the same time.
        let [shaded, plain] = [Some(shadows), None].map(|maps| {
            d.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some("household"),
                bind_group_layouts: &[Some(&world), maps, Some(&layout), Some(&person)],
                immediate_size: 0,
            })
        });
        let portrait = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("studio camera"),
            entries: &[layout_entry(0, uniform(false))],
        });
        let key = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("studio key light"),
            entries: &[
                layout_entry(0, tex(TextureSampleType::Depth)),
                layout_entry(1, BindingType::Sampler(SamplerBindingType::Comparison)),
            ],
        });
        let [studio, studio_cast] = [Some(&key), None].map(|light| {
            d.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some("studio"),
                bind_group_layouts: &[Some(&portrait), light, None, Some(&person)],
                immediate_size: 0,
            })
        });
        let make = |vs: &str, fs: Option<&str>, body: bool| {
            let mirror = fs.is_some_and(|f| f.starts_with("mirror_"));
            let solids = buffers();
            let skin = [Some(VertexBufferLayout {
                array_stride: size_of::<Point>() as u64,
                step_mode: VertexStepMode::Vertex,
                attributes: &BODY,
            })];
            let glass = fs == Some("pane_fragment");
            let targets = [Some(ColorTargetState {
                format: WORLD,
                blend: glass.then_some(BlendState::ALPHA_BLENDING),
                // Leave the identity and motion of the visible surface alone.
                write_mask: if glass {
                    ColorWrites::COLOR
                } else {
                    ColorWrites::ALL
                },
            })];
            d.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(vs),
                layout: Some(if mirror {
                    &studio
                } else if vs.starts_with("mirror_") {
                    &studio_cast
                } else if fs.is_some() {
                    &shaded
                } else {
                    &plain
                }),
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: if body { &skin } else { &solids },
                },
                primitive: PrimitiveState {
                    cull_mode: Some(Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(!glass),
                    depth_compare: Some(if fs.is_none() {
                        CompareFunction::LessEqual
                    } else {
                        CompareFunction::GreaterEqual
                    }),
                    stencil: Default::default(),
                    bias: if fs.is_none() {
                        DepthBiasState {
                            constant: 2,
                            slope_scale: 1.6,
                            clamp: 0.,
                        }
                    } else {
                        Default::default()
                    },
                }),
                multisample: MultisampleState {
                    count: if mirror { mirror::SAMPLES } else { 1 },
                    ..Default::default()
                },
                fragment: fs.map(|entry| FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    targets: &targets,
                    compilation_options: Default::default(),
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let buffer = |label, size| {
            d.create_buffer(&BufferDescriptor {
                label: Some(label),
                size,
                usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let crowd = buffer("people", PEOPLE * size_of::<Person>() as u64);
        let map = |size: u32| {
            image(
                d,
                "sun in the rooms",
                [size; 2],
                DEPTH,
                TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            )
            .create_view(&Default::default())
        };
        Self {
            solids: make("home_vertex", Some("home_fragment"), false),
            panes: make("home_vertex", Some("pane_fragment"), false),
            people: make("person_vertex", Some("person_fragment"), true),
            cast_solids: make("home_shade", None, false),
            cast_people: make("person_shade", None, true),
            cast_garden: make("person_shade_garden", None, true),
            room: buffer("room", size_of::<Room>() as u64),
            sun: map(SUN),
            none: map(1),
            sampler: d.create_sampler(&SamplerDescriptor {
                label: Some("room light"),
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                ..Default::default()
            }),
            world: d.create_bind_group(&BindGroupDescriptor {
                label: Some("view from a home"),
                layout: &world,
                entries: &[
                    entry(0, view.as_entire_binding()),
                    entry(2, BindingResource::TextureView(grain)),
                    entry(3, BindingResource::Sampler(repeat)),
                ],
            }),
            groups: None,
            prints,
            baked: 0,
            crowd_group: d.create_bind_group(&BindGroupDescriptor {
                label: Some("people"),
                layout: &person,
                entries: &[entry(
                    0,
                    BindingResource::Buffer(BufferBinding {
                        buffer: &crowd,
                        offset: 0,
                        size: BufferSize::new(size_of::<Person>() as u64),
                    }),
                )],
            }),
            crowd,
            layout,
            bodies: HashMap::new(),
            shown: Vec::new(),
            prior: Vec::new(),
            frame: 0,
            lit: false,
            mirror: mirror::Mirror::new(
                portrait,
                person.clone(),
                key,
                [
                    make("mirror_adorn", None, false),
                    make("mirror_cast", None, true),
                ],
                make("home_vertex", Some("mirror_accessory"), false),
                make("person_vertex", Some("mirror_person"), true),
            ),
        }
    }

    fn bake(&mut self, d: &Device, q: &Queue, home: &Indoors) {
        let [w, h] = home.size.map(|v| v as u32);
        let volume = |label, data: &[Half]| {
            d.create_texture_with_data(
                q,
                &TextureDescriptor {
                    label: Some(label),
                    size: Extent3d {
                        width: w * crate::life::light::FINE as u32,
                        height: h * crate::life::light::FINE as u32,
                        depth_or_array_layers: TALL as u32,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D3,
                    format: TextureFormat::Rgba16Float,
                    usage: TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                util::TextureDataOrder::LayerMajor,
                bytemuck::cast_slice(data),
            )
            .create_view(&Default::default())
        };
        let day = volume("daylight indoors", &home.day);
        let glow = volume("lamplight indoors", &home.glow);
        let rooms = d
            .create_texture_with_data(
                q,
                &TextureDescriptor {
                    label: Some("rooms"),
                    size: extent([w, h]),
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: TextureFormat::R8Uint,
                    usage: TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                util::TextureDataOrder::LayerMajor,
                &home.rooms,
            )
            .create_view(&Default::default());
        let [cloth, art] = &self.prints;
        self.groups = Some([&self.sun, &self.none].map(|sun| {
            d.create_bind_group(&BindGroupDescriptor {
                label: Some("room"),
                layout: &self.layout,
                entries: &[
                    entry(0, self.room.as_entire_binding()),
                    entry(1, BindingResource::TextureView(&day)),
                    entry(2, BindingResource::TextureView(&glow)),
                    entry(3, BindingResource::TextureView(&rooms)),
                    entry(4, BindingResource::Sampler(&self.sampler)),
                    entry(5, BindingResource::TextureView(sun)),
                    entry(6, BindingResource::TextureView(cloth)),
                    entry(7, BindingResource::TextureView(art)),
                ],
            })
        }));
        self.baked = home.key;
    }

    /// Send this frame's people and light. Returns whether a home is open.
    pub fn prepare(
        &mut self,
        d: &Device,
        q: &Queue,
        scene: &Batches,
        sun: Vec3,
        vp: Mat4,
        height: u32,
    ) {
        self.shown.clear();
        // A new household may be edited directly from city view, where
        // the ordinary room preparation exits early. Keep its mesh cache
        // bounded too, including while an appearance slider is being dragged.
        if self.bodies.len() > 32 {
            let mut recent: Vec<_> = self.bodies.values().map(|b| b.used).collect();
            recent.sort_unstable();
            let cutoff = recent[recent.len() - 24];
            self.bodies.retain(|_, b| b.used >= cutoff);
        }
        self.frame += 1;
        let Some(home) = &scene.indoors else {
            self.lit = false;
            self.prior.clear();
            // Leave nothing behind after the family is closed.
            if self.frame.is_multiple_of(600) {
                self.bodies.clear();
            }
            return;
        };
        self.lit = true;
        if self.groups.is_none() || self.baked != home.key {
            self.bake(d, q, home);
        }
        let dir = vec3(sun.x, sun.y.max(0.1), sun.z).normalize();
        let r = home.radius;
        let light = rh::proj::directx::orthographic(-r, r, -r, r, 0., 4. * r)
            * rh::view::look_at_mat4(home.center + dir * r * 2., home.center, Vec3::Y);
        let mut room = Room {
            light,
            place: home.origin.extend(home.yaw).to_array(),
            scale: [
                home.scale.x,
                home.scale.y,
                home.rise,
                home.lamps.len() as f32,
            ],
            size: [
                home.size[0] as f32,
                home.size[1] as f32,
                2. * r,
                f32::from(scene.grid),
            ],
            lamps: [[0.; 4]; LAMPS],
            homes: [0.; LAMPS],
            contacts: [0; 4],
            soles: [[[0.; 4]; 2]; PEOPLE as usize * 2],
        };
        for (i, l) in home.lamps.iter().enumerate() {
            room.lamps[i] = l.at.extend(l.strength).to_array();
            room.homes[i] = l.room as f32;
        }
        // Match the outline cut in figure::shape::shoe. Each heel and
        // toe moves with its own foot, including when taking a stair.
        for (f, turn, at, _) in scene.figures.iter().take(PEOPLE as usize) {
            for (i, ankle) in f.sculpture.rest.ankle.iter().enumerate() {
                let angle = rig::side(i) * 0.11;
                let along = vec3(angle.sin(), 0., angle.cos());
                let sole = vec3(ankle.x, 0.003, ankle.z);
                let contact = |offset: f32| {
                    let joint = f.joints[rig::FOOT + i].at(sole + offset * along);
                    let foot = *at + *turn * (joint * f.scale);
                    foot.extend((f.scale.x + f.scale.z) * 0.5).to_array()
                };
                room.soles[room.contacts[0] as usize] = [contact(-0.052), contact(0.142)];
                room.contacts[0] += 1;
            }
        }
        q.write_buffer(&self.room, 0, bytemuck::bytes_of(&room));
        let mut crowd = Vec::with_capacity(scene.figures.len());
        for (f, turn, at, accent) in scene.figures.iter().take(PEOPLE as usize) {
            let s: &Arc<_> = &f.sculpture;
            let body = self.bodies.entry(s.id).or_insert_with(|| Bodies::new(d, s));
            body.used = self.frame;
            let project = |y: f32| {
                let p = vp * (*at + Vec3::Y * y).extend(1.);
                p.y / p.w.max(0.01)
            };
            let tall = (project(1.7) - project(0.)).abs() * height as f32 * 0.5;
            self.shown.push((s.id, tall > 230.));
            let mut person = Person::new(f, *turn, *at, *accent);
            let pose = Motion::of(f, *turn, *at);
            if let Some(old) = self.prior.get_mut(crowd.len()) {
                person.movement = pose.relative_to(old, tall);
                *old = pose;
            } else {
                person.movement = [1.; 4];
                self.prior.push(pose);
            }
            crowd.push(person);
        }
        self.prior.truncate(crowd.len());
        if !crowd.is_empty() {
            q.write_buffer(&self.crowd, 0, bytemuck::cast_slice(&crowd));
        }
    }

    fn crowd(&self, pass: &mut RenderPass<'_>, shadow: bool, stats: &mut Counts) {
        for (i, (id, near)) in self.shown.iter().enumerate() {
            let offset = (i * size_of::<Person>()) as u32;
            pass.set_bind_group(3, &self.crowd_group, &[offset]);
            let b = &self.bodies[id];
            if *near && !shadow { &b.near } else { &b.far }.draw(pass, stats);
        }
    }
    fn bind(&self, pass: &mut RenderPass<'_>, r: &Renderer, drawing: bool) -> bool {
        let (true, Some(groups)) = (self.lit, &self.groups) else {
            return false;
        };
        pass.set_bind_group(0, &self.world, &[]);
        if drawing {
            pass.set_bind_group(1, &r.shadow.group[r.shadow.transition.current], &[]);
        }
        pass.set_bind_group(2, &groups[usize::from(!drawing)], &[]);
        true
    }
    fn homes() -> Range<usize> {
        Shape::HomeBox as usize..Shape::HomeBloom as usize + 1
    }

    /// People outdoors, in the map which the lawn and the street read.
    pub fn cast_garden(&self, pass: &mut RenderPass<'_>, stats: &mut Counts) {
        let (true, Some(groups)) = (self.lit, &self.groups) else {
            return;
        };
        pass.set_pipeline(&self.cast_garden);
        pass.set_bind_group(0, &self.world, &[]);
        pass.set_bind_group(2, &groups[1], &[]);
        self.crowd(pass, true, stats);
    }
    /// The sun as it falls through the windows.
    pub fn cast(&self, encoder: &mut CommandEncoder, r: &Renderer, sun: Vec3, stats: &mut Counts) {
        if !self.lit {
            return;
        }
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("sun in the rooms"),
            color_attachments: &[],
            depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                view: &self.sun,
                depth_ops: Some(Operations {
                    load: LoadOp::Clear(1.),
                    store: StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        if sun.y > -0.015 && self.bind(&mut pass, r, false) {
            pass.set_pipeline(&self.cast_solids);
            pass.set_bind_group(3, &self.crowd_group, &[0]);
            pass.set_vertex_buffer(0, r.vertex.slice(..));
            pass.set_index_buffer(r.index.slice(..), IndexFormat::Uint32);
            r.transient
                .draw_ranges(&mut pass, &r.spans, Self::homes(), stats, true);
            pass.set_pipeline(&self.cast_people);
            self.crowd(&mut pass, true, stats);
        }
    }
    /// Draw after the sky. The walls, rails, people and the street in the
    /// colour and depth targets are the actual view through each opening.
    pub fn glaze(&self, pass: &mut RenderPass<'_>, r: &Renderer, stats: &mut Counts) {
        let k = Shape::HomePane as usize;
        if r.transient.ranges[k].is_empty() || !self.bind(pass, r, true) {
            return;
        }
        pass.set_pipeline(&self.panes);
        pass.set_bind_group(3, &self.crowd_group, &[0]);
        pass.set_vertex_buffer(0, r.vertex.slice(..));
        pass.set_index_buffer(r.index.slice(..), IndexFormat::Uint32);
        r.transient.draw(pass, &r.spans, k..k + 1, stats);
        pass.set_bind_group(0, &r.group, &[]);
    }
    pub fn draw(&self, pass: &mut RenderPass<'_>, r: &Renderer, stats: &mut Counts) {
        if !self.bind(pass, r, true) {
            return;
        }
        pass.set_pipeline(&self.solids);
        pass.set_bind_group(3, &self.crowd_group, &[0]);
        r.transient.draw(pass, &r.spans, Self::homes(), stats);
        pass.set_pipeline(&self.people);
        self.crowd(pass, false, stats);
        pass.set_bind_group(0, &r.group, &[]);
        pass.set_vertex_buffer(0, r.vertex.slice(..));
        pass.set_index_buffer(r.index.slice(..), IndexFormat::Uint32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uniforms_match_the_shader() {
        let module = wgpu::naga::front::wgsl::parse_str(SHADER)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(SHADER)));
        for (name, size) in [("Room", size_of::<Room>()), ("Person", size_of::<Person>())] {
            let ty = module
                .types
                .iter()
                .find(|(_, t)| t.name.as_deref() == Some(name))
                .unwrap()
                .1;
            let wgpu::naga::TypeInner::Struct { span, .. } = ty.inner else {
                panic!("{name}")
            };
            assert_eq!(span as usize, size, "{name}");
        }
        // A dynamic offset must be a multiple of 256.
        assert_eq!(size_of::<Person>() % 256, 0);
    }
}
