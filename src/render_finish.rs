//! Compositing is done before egui so the interface stays sharp.
use super::*;
pub(super) const WORLD: TextureFormat = TextureFormat::Rgba8Unorm;
const HISTORY: TextureFormat = TextureFormat::Rgba16Float;

pub(super) struct Finish {
    pub color: TextureView,
    history: [TextureView; 2],
    bind: [BindGroup; 2],
    pipeline: RenderPipeline,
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
        let targets = [format, HISTORY].map(|format| {
            Some(ColorTargetState {
                format,
                blend: None,
                write_mask: ColorWrites::ALL,
            })
        });
        let pipeline = d.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("composite"),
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
                entry_point: Some("composite"),
                targets: &targets,
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let (color, history, bind) = Self::target(d, &pipeline, size, depth, uniform);
        Self {
            color,
            history,
            bind,
            pipeline,
            previous: None,
            index: 0,
        }
    }
    fn target(
        d: &Device,
        p: &RenderPipeline,
        size: [u32; 2],
        depth: &TextureView,
        uniform: &Buffer,
    ) -> (TextureView, [TextureView; 2], [BindGroup; 2]) {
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
        let color = allocate("world color", WORLD);
        let history = array::from_fn(|_| allocate("previous color and distance", HISTORY));
        let sampler = d.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let bind = array::from_fn(|i| {
            d.create_bind_group(&BindGroupDescriptor {
                label: Some("image, depth and reprojection"),
                layout: &p.get_bind_group_layout(0),
                entries: &[
                    entry(0, uniform.as_entire_binding()),
                    entry(1, BindingResource::TextureView(&color)),
                    entry(2, BindingResource::Sampler(&sampler)),
                    entry(3, BindingResource::TextureView(depth)),
                    entry(4, BindingResource::TextureView(&history[i])),
                ],
            })
        });
        (color, history, bind)
    }
    pub fn resize(&mut self, d: &Device, size: [u32; 2], depth: &TextureView, uniform: &Buffer) {
        (self.color, self.history, self.bind) =
            Self::target(d, &self.pipeline, size, depth, uniform);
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
    ) -> (Mat4, Mat4, [f32; 4]) {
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
        let offset = vec3(
            (x + 0.0547) * 2. / size[0] as f32,
            y * 2. / size[1] as f32,
            0.,
        );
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
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("contact shadows, temporal resolve and lighting"),
            color_attachments: &[color(view), color(&self.history[1 - prev])],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind[prev], &[]);
        pass.draw(0..3, 0..1);
    }
}
