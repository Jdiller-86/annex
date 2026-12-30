//! The fitting mirror is an ordinary egui texture backed by a render target.
//! Its four samples cover the eyelashes and garment edges. The depth and
//! colour attachments live only while a household is being edited.
use super::*;

pub(super) const SAMPLES: u32 = 4;
const SIZE: [u32; 2] = [1080, 1080];

pub(super) struct Mirror {
    camera: BindGroupLayout,
    person: BindGroupLayout,
    key: BindGroupLayout,
    cast: [RenderPipeline; 2],
    accessories: RenderPipeline,
    people: RenderPipeline,
    target: Option<Target>,
}
struct Target {
    id: egui::TextureId,
    image: TextureView,
    colour: TextureView,
    depth: TextureView,
    shadow: TextureView,
    light: BindGroup,
    camera: Buffer,
    camera_group: BindGroup,
    person: Buffer,
    person_group: BindGroup,
    objects: Stream,
    redraw: Option<u64>,
}
impl Mirror {
    pub(super) fn new(
        camera: BindGroupLayout,
        person: BindGroupLayout,
        key: BindGroupLayout,
        cast: [RenderPipeline; 2],
        accessories: RenderPipeline,
        people: RenderPipeline,
    ) -> Self {
        Self {
            camera,
            person,
            key,
            cast,
            accessories,
            people,
            target: None,
        }
    }
}
impl Target {
    fn new(
        d: &Device,
        gui: &mut egui_wgpu::Renderer,
        camera_layout: &BindGroupLayout,
        actor: &BindGroupLayout,
        key: &BindGroupLayout,
    ) -> Self {
        let view = image(
            d,
            "fitting mirror",
            SIZE,
            WORLD,
            TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_SRC,
        )
        .create_view(&Default::default());
        let shadow = image(
            d,
            "fitting mirror shadows",
            [1536; 2],
            DEPTH,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
        )
        .create_view(&Default::default());
        let sampler = d.create_sampler(&SamplerDescriptor {
            label: Some("fitting mirror comparison"),
            compare: Some(CompareFunction::LessEqual),
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..Default::default()
        });
        let light = d.create_bind_group(&BindGroupDescriptor {
            label: Some("fitting mirror key"),
            layout: key,
            entries: &[
                entry(0, BindingResource::TextureView(&shadow)),
                entry(1, BindingResource::Sampler(&sampler)),
            ],
        });
        let attach = |format| {
            d.create_texture(&TextureDescriptor {
                label: Some("mirror samples"),
                size: extent(SIZE),
                mip_level_count: 1,
                sample_count: SAMPLES,
                dimension: TextureDimension::D2,
                format,
                usage: TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&Default::default())
        };
        let uniform = |label, layout, size| {
            let buffer = d.create_buffer(&BufferDescriptor {
                label: Some(label),
                size,
                usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let group = d.create_bind_group(&BindGroupDescriptor {
                label: Some(label),
                layout,
                entries: &[entry(0, buffer.as_entire_binding())],
            });
            (buffer, group)
        };
        let (camera, camera_group) = uniform(
            "Mirror projection",
            camera_layout,
            size_of::<Uniforms>() as u64,
        );
        let (person, person_group) = uniform("Mirror pose", actor, size_of::<Person>() as u64);
        Self {
            id: gui.register_native_texture(d, &view, FilterMode::Linear),
            image: view,
            colour: attach(WORLD),
            depth: attach(DEPTH),
            shadow,
            light,
            camera,
            camera_group,
            person,
            person_group,
            objects: Stream::new(d),
            redraw: None,
        }
    }
}

impl Renderer {
    pub(crate) fn fitting_room(&mut self, open: bool) -> Option<egui::TextureId> {
        let mirror = &mut self.household.mirror;
        if !open {
            if let Some(old) = mirror.target.take() {
                self.gui.free_texture(&old.id);
            }
            return None;
        }
        let target = mirror.target.get_or_insert_with(|| {
            Target::new(
                &self.device,
                &mut self.gui,
                &mirror.camera,
                &mirror.person,
                &mirror.key,
            )
        });
        Some(target.id)
    }
    /// Save the real 4x fitting mirror including its key light, skin,
    /// eyewear and shadow pass. Only the offscreen cast review reads it back.
    pub(crate) fn save_fitting(&mut self, path: &std::path::Path) -> Vec<u8> {
        assert!(self.surface.is_none());
        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("Fitting proof"),
            });
        self.household.draw_mirror(
            &mut encoder,
            &self.vertex,
            &self.index,
            &self.spans,
            &mut Counts::default(),
        );
        let readback = Readback::new(&self.device, SIZE, WORLD);
        readback.copy(
            &mut encoder,
            self.household
                .mirror
                .target
                .as_ref()
                .unwrap()
                .image
                .texture(),
        );
        let submission = self.queue.submit([encoder.finish()]);
        let mut data = readback
            .pixels(&self.device, submission)
            .expect("fitting readback");
        // egui composites premultiplied colours. Save straight RGBA so
        // a reviewer can inspect the edges against any background.
        for p in data.as_chunks_mut::<4>().0 {
            let a = u32::from(p[3]);
            if a > 0 && a < 255 {
                for c in &mut p[..3] {
                    *c = ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        super::super::photo::encode(std::fs::File::create(path).unwrap(), SIZE, &data).unwrap();
        data
    }
    pub(crate) fn dress(&mut self, scene: &Batches, projection: Mat4) {
        let h = &mut self.household;
        let Some(t) = h.mirror.target.as_mut() else {
            return;
        };
        let Some((f, turn, at, accent)) = scene.figures.first() else {
            return;
        };
        let s = &f.sculpture;
        let d = &self.device;
        let q = &self.queue;
        let body = h.bodies.entry(s.id).or_insert_with(|| Bodies::new(d, s));
        body.used = h.frame;
        // Fit the depth pass to the same subject. In a headshot, a texel
        // covers less than half a millimetre, enough for the frame of a pair
        // of glasses to cast a readable shadow on the cheek.
        let half = projection.y_axis.y.recip();
        let focus = Vec3::Y * (-projection.w_axis.y * half);
        let span = half * 1.19;
        let key = glam::vec3(-0.56, 0.71, 0.77).normalize();
        let light = glam::camera::rh::proj::directx::orthographic(-span, span, -span, span, 0., 4.)
            * glam::camera::rh::view::look_at_mat4(focus + 2. * key, focus, Vec3::Y);
        let uniform = Uniforms {
            view_proj: projection,
            light,
            sun: key.extend(2. * span / 1536.).to_array(),
            ..Uniforms::zeroed()
        };
        q.write_buffer(&t.camera, 0, bytemuck::bytes_of(&uniform));
        q.write_buffer(
            &t.person,
            0,
            bytemuck::bytes_of(&Person::new(f, *turn, *at, *accent)),
        );
        t.objects.upload(d, q, std::slice::from_ref(scene));
        t.redraw = Some(s.id);
    }
}

impl Household {
    pub(in crate::render) fn draw_mirror(
        &mut self,
        encoder: &mut CommandEncoder,
        vertex: &Buffer,
        index: &Buffer,
        spans: &[Range<u32>],
        stats: &mut Counts,
    ) {
        let Some(t) = self.mirror.target.as_mut() else {
            return;
        };
        let Some(id) = t.redraw.take() else {
            return;
        };
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("dressing room key"),
                color_attachments: &[],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &t.shadow,
                    stencil_ops: None,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Store,
                    }),
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &t.camera_group, &[]);
            pass.set_bind_group(3, &t.person_group, &[0]);
            pass.set_pipeline(&self.mirror.cast[0]);
            pass.set_vertex_buffer(0, vertex.slice(..));
            pass.set_index_buffer(index.slice(..), IndexFormat::Uint32);
            t.objects.draw(&mut pass, spans, Self::homes(), stats);
            pass.set_pipeline(&self.mirror.cast[1]);
            self.bodies[&id].near.draw(&mut pass, stats);
        }
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("dressing room"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &t.colour,
                resolve_target: Some(&t.image),
                depth_slice: None,
                ops: Operations {
                    load: LoadOp::Clear(Color::TRANSPARENT),
                    store: StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                view: &t.depth,
                stencil_ops: None,
                depth_ops: Some(Operations {
                    load: LoadOp::Clear(0.),
                    store: StoreOp::Discard,
                }),
            }),
            ..Default::default()
        });
        pass.set_bind_group(0, &t.camera_group, &[]);
        pass.set_bind_group(3, &t.person_group, &[0]);
        pass.set_bind_group(1, &t.light, &[]);
        pass.set_pipeline(&self.mirror.accessories);
        pass.set_vertex_buffer(0, vertex.slice(..));
        pass.set_index_buffer(index.slice(..), IndexFormat::Uint32);
        t.objects.draw(&mut pass, spans, Self::homes(), stats);
        pass.set_pipeline(&self.mirror.people);
        self.bodies[&id].near.draw(&mut pass, stats);
        stats.fitted = true;
    }
}
