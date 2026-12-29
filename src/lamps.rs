//! One instanced pass adds local light from poles, shopfronts, porches and
//! moving headlamps. Contact occlusion for feet, tyres and foliage shares
//! this depth-only reconstruction. Data overlays bypass it.
use super::*;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Light {
    center: [f32; 4],
    axis: [f32; 4],
    radiance: [f32; 4],
}

pub(super) struct Lamps {
    pipeline: RenderPipeline,
    bindings: BindGroup,
    buffer: Buffer,
    visible: Vec<Light>,
}

impl Lamps {
    pub fn new(d: &Device, depth: &TextureView, uniform: &Buffer) -> Self {
        let shader = d.create_shader_module(include_wgsl!("lamps.wgsl"));
        let pipeline = d.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("ground contacts and local lighting"),
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: Some("box_vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: size_of::<Light>() as u64,
                    step_mode: VertexStepMode::Instance,
                    attributes: &vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x4],
                })],
            },
            primitive: PrimitiveState {
                cull_mode: Some(Face::Front),
                ..Default::default()
            },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("shine"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: WORLD,
                    write_mask: ColorWrites::COLOR,
                    blend: Some(BlendState {
                        color: BlendComponent {
                            src_factor: BlendFactor::OneMinusDst,
                            dst_factor: BlendFactor::OneMinusSrcAlpha,
                            operation: BlendOperation::Add,
                        },
                        alpha: BlendComponent::REPLACE,
                    }),
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let bindings = Self::bind(d, &pipeline, depth, uniform);
        Self {
            pipeline,
            bindings,
            buffer: Stream::allocate(d, 4096),
            visible: Vec::new(),
        }
    }
    fn bind(
        d: &Device,
        pipeline: &RenderPipeline,
        depth: &TextureView,
        uniform: &Buffer,
    ) -> BindGroup {
        d.create_bind_group(&BindGroupDescriptor {
            label: Some("depth for lighting"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                entry(0, uniform.as_entire_binding()),
                entry(1, BindingResource::TextureView(depth)),
            ],
        })
    }
    pub fn resize(&mut self, d: &Device, depth: &TextureView, uniform: &Buffer) {
        self.bindings = Self::bind(d, &self.pipeline, depth, uniform);
    }

    fn contact(&mut self, view: &View, scene: &[Batches], traffic: &Batches) {
        // Soft geometric footprints complement the screen-space horizon
        // samples, which cannot see anything hidden under a chassis.
        let mut stamp = |p: Vec3, axis: Vec3, r: Vec3, opacity: f32, rectangular: bool| {
            let distance = view.lens.distance_squared(p);
            if distance >= 200. * 200. || !view.visible(p, r.max_element()) {
                return;
            }
            let fade = (2. * (1. - distance / (200. * 200.))).min(1.);
            self.visible.push(Light {
                center: p.extend(r.z).to_array(),
                axis: axis.extend(-2.).to_array(),
                radiance: [r.x, r.y, opacity * fade, if rectangular { 1. } else { 0. }],
            });
        };
        for shape in Shape::VEHICLES {
            for inst in traffic.groups[shape as usize]
                .iter()
                .chain(scene.iter().flat_map(|b| &b.groups[shape as usize]))
            {
                let [x, y, z, yaw] = inst.origin;
                if view.lens.distance_squared(vec3(x, y, z)) > 200. * 200. {
                    continue;
                }
                let [w, _, len, k] = inst.scale;
                let slope = if k > 14. { inst.color[3] } else { 0. };
                let axis = vec3(-yaw.sin(), slope, yaw.cos());
                stamp(
                    vec3(x, y - 0.045, z),
                    axis,
                    vec3(w * 0.82, 0.215, len * 0.631),
                    0.54,
                    true,
                );
            }
        }
        for inst in &traffic.groups[Shape::Pedestrian as usize] {
            let [x, y, z, yaw] = inst.origin;
            let p = vec3(x, y, z);
            let axis = vec3(-yaw.sin(), 0., yaw.cos());
            let (width, height) = (inst.scale[0], inst.scale[1]);
            stamp(p, axis, vec3(0.45, 0.26, 0.71), 0.239, false);
            if view.lens.distance_squared(p) > 48. * 48. {
                continue;
            }
            for side in [-1., 1.] {
                let t = (inst.color[3] + if side > 0. { 0.5 } else { 0. }).fract();
                if t >= 0.5 {
                    continue;
                }
                let at = p
                    + vec3(axis.z, 0., -axis.x) * (side * 0.088 * width)
                    + axis * ((1.24 * t - 0.369) * height);
                stamp(at, axis, vec3(0.17, 0.135, 0.26), 0.52, false);
            }
        }
        for shape in [
            Shape::OakDetail,
            Shape::BirchDetail,
            Shape::FirDetail,
            Shape::PineDetail,
            Shape::Scrub,
            Shape::Outcrop,
            Shape::Boulder,
            Shape::PondStone,
        ] {
            for inst in scene.iter().flat_map(|b| &b.groups[shape as usize]) {
                let [x, y, z, _] = inst.origin;
                let width = inst.scale[0];
                stamp(
                    vec3(x, y, z),
                    Vec3::Z,
                    vec3(width * 0.6, 1.26 + 0.08 * width, width * 0.6),
                    0.32,
                    false,
                );
            }
        }
    }

    pub fn gather(
        &mut self,
        view: &View,
        scene: &[Batches],
        traffic: &Batches,
        sun: Vec3,
        glow: &night::Glow,
    ) {
        self.visible.clear();
        self.contact(view, scene, traffic);
        let night = (0.57 - 4.3 * sun.y).clamp(0., 1.);
        if night <= 0. || view.altitude() > 1040. {
            return;
        }
        let mut lamp =
            |p: Vec3, r: f32, dir: Vec3, aperture: f32, col: Vec3, falloff: f32, max: f32| {
                let d = view.lens.distance_squared(p);
                if d >= max * max || !view.visible(p, r) {
                    return;
                }
                let power = night * (2.45 * (1. - d / (max * max))).min(1.);
                self.visible.push(Light {
                    center: p.extend(r).to_array(),
                    axis: dir.normalize().extend(aperture).to_array(),
                    radiance: (col * power).extend(falloff).to_array(),
                });
            };
        for inst in scene.iter().flat_map(|b| {
            [Shape::StreetLamp, Shape::FarStreetLamp]
                .into_iter()
                .flat_map(|s| &b.groups[s as usize])
        }) {
            let [r, g, b, _] = inst.color;
            let tint = vec3(r * r, g * g, b * b);
            lamp(
                crate::mesh::street::bulb(inst),
                23.3,
                -Vec3::Y,
                0.12,
                tint * 0.936,
                4.7,
                950.,
            );
        }
        for inst in scene.iter().flat_map(|b| &b.groups[Shape::Box as usize]) {
            let [_, height, length, k] = inst.scale;
            if k != 12. && k != crate::architecture::PORCH_LIGHT && k != 17. {
                continue;
            }
            let [x, y, z, yaw] = inst.origin;
            let p = vec3(x, y + 0.5 * height, z);
            let power = glow.parcel(inst.tag);
            if power == 0. {
                continue;
            }
            let warm = vec3(1., 0.725, 0.424) * power;
            if k == 17. {
                let facing = vec3(yaw.sin(), 0., -yaw.cos());
                lamp(
                    p + facing * 0.37,
                    10.7,
                    facing - Vec3::Y * 1.5,
                    -0.07,
                    warm * 0.32,
                    3.8,
                    613.,
                );
            } else if k == crate::architecture::PORCH_LIGHT {
                // The projecting canopy shades the upper storey. Aim the
                // light below the fitting, over the jambs and first steps.
                let tint = if height < 0.15 {
                    vec3(0.93, 0.84, 0.71) * power
                } else {
                    warm
                };
                lamp(
                    p - Vec3::Y * (0.5 * height),
                    4.94,
                    -Vec3::Y,
                    0.12,
                    tint * 0.62,
                    2.65,
                    301.,
                );
            } else if length > 1.5 {
                // Project the actual lamp colour. Avenues use cooler fittings
                // than residential streets. Keep the warm lamps on ramps.
                let [r, g, b, _] = inst.color;
                let tint = vec3(r * r, g * g, b * b);
                lamp(p, 23.3, -Vec3::Y, 0.12, tint * power * 0.936, 4.7, 960.);
            } else if height < 0.15 {
                lamp(p, 6.7, -Vec3::Y, 0.01, warm * 0.45, 2.7, 420.);
            }
        }
        for inst in Shape::VEHICLES
            .into_iter()
            .flat_map(|s| &traffic.groups[s as usize])
        {
            let [_, _, len, k] = inst.scale;
            if !(14.01..14.2).contains(&k) {
                continue;
            }
            let [x, y, z, yaw] = inst.origin;
            let forward = vec3(yaw.sin(), -inst.color[3], -yaw.cos());
            let point = vec3(x, y + 0.67, z);
            lamp(
                point + forward * len * 0.5,
                14.,
                forward - Vec3::Y * 0.135,
                0.908,
                vec3(0.295, 0.319, 0.343),
                2.6,
                790.,
            );
            lamp(
                point - forward * len * 0.5,
                3.7,
                -forward - Vec3::Y * 0.84,
                0.02,
                vec3(0.32, 0.021, 0.008),
                4.,
                455.,
            );
        }
    }
    pub fn draw(
        &mut self,
        d: &Device,
        q: &Queue,
        encoder: &mut CommandEncoder,
        target: &TextureView,
        stats: &mut Counts,
    ) {
        let count = self.visible.len();
        if count == 0 {
            return;
        }
        let bytes = bytemuck::cast_slice(&self.visible);
        if self.buffer.size() < bytes.len() as u64 {
            self.buffer = Stream::allocate(d, bytes.len().next_power_of_two() as u64);
        }
        q.write_buffer(&self.buffer, 0, bytes);
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("local lights"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                depth_slice: None,
                ops: Operations {
                    load: LoadOp::Load,
                    store: StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bindings, &[]);
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        pass.draw(0..36, 0..count as u32);
        stats.draws += 1;
        stats.instances += count;
        stats.triangles += 12 * count;
    }
}
