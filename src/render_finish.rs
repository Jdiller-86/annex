//! Compositing is done before egui so the interface stays sharp.
use super::*;
pub(super) const WORLD: TextureFormat = TextureFormat::Rgba8Unorm;
const HISTORY: TextureFormat = TextureFormat::Rgba16Float;

const BACKING: TextureFormat = TextureFormat::Rg16Float;

/// The steady picture after one frame, with its contact shadows.
#[derive(Clone)]
struct Memory {
    color: TextureView,
    backing: TextureView,
}

#[derive(Clone)]
pub(super) struct Finish {
    pub color: TextureView,
    memory: [Memory; 2],
    /// Merge into one memory while reading the other, then grade it.
    merge: [BindGroup; 2],
    grade: [BindGroup; 2],
    accumulate: RenderPipeline,
    composite: RenderPipeline,
    previous: Option<(Mat4, f32, bool)>,
    index: usize,
}

impl Finish {
    pub fn new(
        d: &Device,
        format: TextureFormat,
        size: [u32; 2],
        depth: &TextureView,
        uniform: &Buffer,
    ) -> Self {
        let shader = d.create_shader_module(include_wgsl!("finish.wgsl"));
        let pipeline = |entry: &'static str, formats: &[TextureFormat]| {
            let targets: Vec<_> = formats
                .iter()
                .map(|&format| {
                    Some(ColorTargetState {
                        format,
                        blend: None,
                        write_mask: ColorWrites::ALL,
                    })
                })
                .collect();
            d.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(entry),
                layout: None,
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some("fullscreen"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some(entry),
                    targets: &targets,
                    compilation_options: Default::default(),
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let accumulate = pipeline("accumulate", &[HISTORY, BACKING]);
        let composite = pipeline("composite", &[format]);
        let (color, memory, merge, grade) =
            Self::target(d, [&accumulate, &composite], size, depth, uniform);
        Self {
            color,
            memory,
            merge,
            grade,
            accumulate,
            composite,
            previous: None,
            index: 0,
        }
    }
    fn target(
        d: &Device,
        [accumulate, composite]: [&RenderPipeline; 2],
        size: [u32; 2],
        depth: &TextureView,
        uniform: &Buffer,
    ) -> (TextureView, [Memory; 2], [BindGroup; 2], [BindGroup; 2]) {
        let allocate = |label, format| {
            image(
                d,
                label,
                size,
                format,
                TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            )
            .create_view(&Default::default())
        };
        let color = if cfg!(feature = "households")
            && depth.texture().usage().contains(TextureUsages::COPY_SRC)
        {
            image(
                d,
                "offscreen world color",
                size,
                WORLD,
                TextureUsages::RENDER_ATTACHMENT
                    | TextureUsages::TEXTURE_BINDING
                    | TextureUsages::COPY_SRC,
            )
            .create_view(&Default::default())
        } else {
            allocate("world color", WORLD)
        };
        let memory = array::from_fn(|_| Memory {
            color: allocate("steady color and distance", HISTORY),
            backing: allocate("contact shadow and age", BACKING),
        });
        let sampler = d.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let merge = array::from_fn(|i| {
            let old: &Memory = &memory[i];
            d.create_bind_group(&BindGroupDescriptor {
                label: Some("scene and its past"),
                layout: &accumulate.get_bind_group_layout(0),
                entries: &[
                    entry(0, uniform.as_entire_binding()),
                    entry(1, BindingResource::TextureView(&color)),
                    entry(2, BindingResource::Sampler(&sampler)),
                    entry(3, BindingResource::TextureView(depth)),
                    entry(4, BindingResource::TextureView(&old.color)),
                    entry(5, BindingResource::TextureView(&old.backing)),
                ],
            })
        });
        let grade = array::from_fn(|i| {
            let new: &Memory = &memory[i];
            d.create_bind_group(&BindGroupDescriptor {
                label: Some("steady picture"),
                layout: &composite.get_bind_group_layout(0),
                entries: &[
                    entry(0, uniform.as_entire_binding()),
                    entry(1, BindingResource::TextureView(&new.color)),
                    entry(2, BindingResource::Sampler(&sampler)),
                    entry(5, BindingResource::TextureView(&new.backing)),
                ],
            })
        });
        (color, memory, merge, grade)
    }
    pub fn resize(&mut self, d: &Device, size: [u32; 2], depth: &TextureView, uniform: &Buffer) {
        (self.color, self.memory, self.merge, self.grade) =
            Self::target(d, [&self.accumulate, &self.composite], size, depth, uniform);
        self.reset();
    }
    pub fn reset(&mut self) {
        self.previous = None;
        self.index = 0;
    }
    pub fn prepare(
        &mut self,
        v: &View,
        size: [u32; 2],
        hour: f32,
        overlay: bool,
    ) -> (Mat4, Mat4, [f32; 4], [f32; 2]) {
        // Eight subpixel positions. Picking and visibility use the unjittered camera.
        const OFFSETS: [[f32; 2]; 8] = [
            [0., -0.1667],
            [-0.25, 0.1667],
            [0.25, -0.3889],
            [-0.375, -0.0556],
            [0.125, 0.2778],
            [-0.125, -0.2778],
            [0.375, 0.0556],
            [-0.4375, 0.3889],
        ];
        self.index = (self.index + 1) % 8;
        let [x, y] = OFFSETS[self.index];
        let x = x + 0.0547;
        let offset = vec3(x * 2. / size[0] as f32, y * 2. / size[1] as f32, 0.);
        let raster = Mat4::from_translation(offset) * v.vp;
        let prev = self
            .previous
            .filter(|(_, h, o)| (*h - hour).abs() < 0.1 && *o == overlay);
        // Jitter moves the raster samples only. Both history images represent
        // unjittered pixel centres, so a stationary camera has zero motion.
        // Combine in f64 to keep nearby geometry stable far from the origin.
        let reproject = prev.map_or(Mat4::IDENTITY, |(old, _, _)| {
            (old.as_dmat4() * v.vp.as_dmat4().inverse()).as_mat4()
        });
        self.previous = Some((v.vp, hour, overlay));
        (
            raster,
            reproject,
            [v.near, self.index as f32, prev.is_some() as u8 as f32, 0.],
            [x, -y],
        )
    }
    pub fn draw(&self, encoder: &mut CommandEncoder, view: &TextureView) {
        let prev = self.index % 2;
        let color = |view| {
            Some(RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: Operations {
                    load: LoadOp::Clear(Color::BLACK),
                    store: StoreOp::Store,
                },
            })
        };
        let new = &self.memory[1 - prev];
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("contact shadows and temporal resolve"),
                color_attachments: &[color(&new.color), color(&new.backing)],
                ..Default::default()
            });
            pass.set_pipeline(&self.accumulate);
            pass.set_bind_group(0, &self.merge[prev], &[]);
            pass.draw(0..3, 0..1);
        }
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("grading and sharpening"),
            color_attachments: &[color(view)],
            ..Default::default()
        });
        pass.set_pipeline(&self.composite);
        pass.set_bind_group(0, &self.grade[1 - prev], &[]);
        pass.draw(0..3, 0..1);
    }
}
