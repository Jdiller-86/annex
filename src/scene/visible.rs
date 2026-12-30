//! Cull in map order. Split only the visible range, using the number of
//! candidate instances to balance dense blocks against empty forest. Each
//! worker writes into reusable shape buffers. The uploader concatenates
//! them in map order, so no worker can change a draw or a depth tie.
use super::*;
use crate::overlay::Layer;
use rayon::prelude::*;

#[derive(Clone, Copy)]
struct Tile {
    k: usize,
    d: f32,
    visible: bool,
    cost: usize,
}

#[derive(Default)]
pub(crate) struct Visible {
    tiles: Vec<Tile>,
    batches: Vec<Batches>,
    active: usize,
    pub wakes: Vec<Instance>,
}

impl Visible {
    pub fn chunks(&self) -> usize {
        self.tiles.len()
    }
    pub fn active(&self) -> &[Batches] {
        &self.batches[..self.active]
    }
}

impl Scene {
    pub fn build(&self, land: &Land, view: &View, cache: &mut Visible, layer: Layer) {
        cache.tiles.clear();
        let mut cost = 0usize;
        for (k, chunk) in self.chunks.iter().enumerate() {
            let center = chunk_center(k);
            let bounds = land.bounds[k];
            let visible = view.chunk_visible(center, bounds);
            // Include nearby offscreen casters and tall buildings on the edge.
            let middle = world(center, (bounds[0] + bounds[1]) * 0.5);
            let d = view.lens.distance(middle);
            if !visible
                && view.eye.distance_squared(middle) > 580. * 580.
                && ((chunk.parts.is_empty() && chunk.buildings.is_empty())
                    || !view.visible(world(center, bounds[1] + 85.), 335.))
            {
                continue;
            }

            cost += 1 + chunk.parts.len() + chunk.buildings.len() + chunk.trees.len();
            cache.tiles.push(Tile {
                k,
                d,
                visible,
                cost,
            });
        }

        let count = cost.div_ceil(24_000).clamp(1, 16);
        cache.active = count;
        if count > cache.batches.len() {
            cache.batches.resize_with(count, Default::default);
        }
        let tiles = cache.tiles.as_slice();
        let fill = |(i, out): (usize, &mut Batches)| {
            let bound = |n| tiles.partition_point(|tile| tile.cost <= cost * n / count);
            let range = bound(i)..bound(i + 1);
            self.assemble(land, view, &tiles[range], out, layer);
        };
        if count == 1 {
            fill((0, &mut cache.batches[0]));
        } else {
            crate::jobs::pool().install(|| {
                cache.batches[..count]
                    .par_iter_mut()
                    .enumerate()
                    .for_each(fill);
            });
        }
        cache.wakes.clear();
        for batch in &cache.batches[..count] {
            cache.wakes.extend_from_slice(&batch.wakes);
        }
        cache.batches[0].add(
            Shape::Water,
            Instance::new(Vec3::ZERO, vec3(SIZE, 1., SIZE), 0., 2., Vec3::ONE, 0.),
        );
    }

    fn assemble(&self, land: &Land, view: &View, tiles: &[Tile], out: &mut Batches, layer: Layer) {
        out.clear();
        #[cfg(feature = "households")]
        {
            out.clearing = self.homes.clearing(view.eye);
        }
        for &Tile { k, d, visible, .. } in tiles {
            let chunk = &self.chunks[k];
            let center = chunk_center(k);
            let bounds = land.bounds[k];
            // Keep engineered ground in lockstep with the exact surface used
            // by roads and foundations, even at an oblique long distance.
            let occupied = chunk.construction.iter().any(|&row| row != 0);
            let thresholds = LAND_RANGES;
            let level = if occupied {
                0
            } else {
                thresholds.partition_point(|&v| v <= d)
            };
            let mut patch = Instance::patch(center - CHUNK * 0.5);
            if !occupied && level < 3 {
                patch.color[0] = thresholds[level];
                patch.color[1] = 0.5 * (bounds[0] + bounds[1]);
            }
            out.add(PATCHES[level], patch);
            out.extend(&chunk.parts, (d - PART_MARGIN).max(0.), view.lens, false);
            if layer == Layer::Traffic {
                chunk.footprints(land, out);
                continue;
            }
            #[cfg(feature = "households")]
            let mut start = 0;
            #[cfg(not(feature = "households"))]
            let start = 0;
            let mut add = |parts: &[_]| {
                out.extend(
                    parts,
                    (d - PART_MARGIN).max(0.),
                    view.lens,
                    layer != Layer::None,
                )
            };
            #[cfg(feature = "households")]
            if let Some(changes) = self.homes.by_chunk.get(&k) {
                for replacement in changes {
                    if replacement.skip.start < start
                        || replacement.skip.end > chunk.buildings.len()
                    {
                        continue;
                    }
                    add(&chunk.buildings[start..replacement.skip.start]);
                    add(&replacement.parts);
                    start = replacement.skip.end;
                }
            }
            add(&chunk.buildings[start..]);
            if occupied && d < view.lens.detail_end(garden::TREE_RANGE) + PART_MARGIN {
                chunk.garden.draw(k, chunk, land, view.lens, out);
            }
            if d < 720. || (visible && d < 1000. && bounds[1] - bounds[0] > 220.) {
                chunk.ground_cover(k, land, view, out);
            }
            // At several pixels across, a lone tree keeps its outline but
            // a closed stand has to include the branches in between. The
            // shadow pass and the far crown use the same broadened instance.
            let range = d / view.lens.detail;
            let fill = crate::land::smooth(590., 2140., range) * (0.67 / 255.);
            let thin = 0.38 * crate::land::smooth(2450., 9800., range);
            for tree in &chunk.trees {
                if tree.cleared || tree.paved || d > tree.data.lod_end + 251. {
                    continue;
                }
                let mut inst = tree.data;
                let scale = 1. + thin + fill * f32::from(tree.density);
                inst.scale[0] *= scale;
                inst.scale[2] *= scale;
                out.tree(Shape::Crown, inst, view.lens);
            }
        }
        out.separate_casters(view);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{camera::Camera, land::DEFAULT_SEED, play::Start};

    #[test]
    fn architectural_fades_follow_framing_and_output_resolution() {
        let land = Land::generate(DEFAULT_SEED);
        let cam = Camera {
            distance: 1950.,
            pitch: 1.07,
            ..Default::default()
        };
        let mut batch = Batches::default();
        let mut last = 0.;
        for height in [720, 1080, 1440, 2160] {
            let view = cam.view(&land, [height * 16 / 9, height]);
            let eye = view.lens;
            let part = |range| {
                Piece::new(
                    Shape::Box,
                    Instance::new(view.target, vec3(4., 2., 3.), 0., 4., Vec3::ONE, 0.73),
                    range,
                )
            };
            batch.clear();
            batch.extend(
                &[part(410.), part(1850.), part(3600.), part(100_000.)],
                view.range() - PART_MARGIN,
                eye,
                false,
            );
            let blocks = &batch.groups[Shape::Metal as usize];
            assert_eq!(blocks.len(), if height >= 1440 { 3 } else { 2 });
            let [cap, main] = blocks.last_chunk::<2>().unwrap();
            assert!(cap.lod_end > last);
            assert_eq!(main.lod_end, 100_000.);
            last = cap.lod_end;
            // The same composition on a long planning lens and a short
            // street lens should not halve the reach of rooftop features.
            let natural = Lens { scale: 1., ..eye };
            assert_eq!(cap.lod_end, natural.detail_end(3600.));
        }
    }

    #[test]
    fn opaque_walls_exclude_fading_facades_cutouts_lamps_and_rounded_towers() {
        use crate::construction::FAR;
        let land = Land::generate(DEFAULT_SEED);
        let view = Camera::default().view(&land, [1920, 1080]);
        let mut batch = Batches::default();
        let part = |shape, material, range| {
            Piece::new(
                shape,
                Instance::new(
                    view.target,
                    vec3(20., 29., 17.),
                    0.,
                    material,
                    Vec3::ONE,
                    0.53,
                ),
                range,
            )
        };
        batch.extend(
            &[
                part(Shape::Box, 3., FAR),
                part(Shape::Box, 3.4, FAR),
                part(Shape::Tube, 3.9, FAR),
                part(Shape::Box, 3.4, 2800.),
                part(Shape::Box, 7.22, FAR),
                part(Shape::Box, 12., FAR),
                part(Shape::Box, 17., FAR),
            ],
            0.,
            view.lens,
            false,
        );
        let solid = &batch.groups[Shape::Wall as usize];
        assert_eq!(solid.len(), 2);
        assert!(
            solid
                .iter()
                .all(|i| i.lod_end == FAR && matches!(i.scale[3], 3. | 3.4))
        );
        assert_eq!(batch.groups[Shape::Tube as usize].len(), 1);
        assert_eq!(batch.groups[Shape::Box as usize].len(), 4);
    }

    #[test]
    fn fixed_finishes_preserve_draping_tags_and_coverage() {
        let lens = Lens::from(Vec3::ZERO);
        let mut batch = Batches::default();
        for (shape, material) in [
            (Shape::Slab, 0.),
            (Shape::Metal, 4.),
            (Shape::Pavement, 11.),
            (Shape::Street, 7.),
            (Shape::Box, 7.2),
            (Shape::Box, 11.1),
            (Shape::Box, 4.2),
            (Shape::Box, 12.),
        ] {
            let mut data = Instance::new(
                Vec3::Z * 18.,
                vec3(3., 0.2, 4.),
                1.2,
                material,
                Vec3::ONE,
                0.54,
            );
            data.tag = 1021;
            let mut part = Piece::new(Shape::Box, data, 350.);
            part.drape = true;
            batch.clear();
            batch.extend(&[part], 0., lens, false);
            let group = &batch.groups[shape as usize];
            assert_eq!(group.len(), 1, "material {material}");
            assert_eq!(
                bytemuck::bytes_of(&group[0]),
                bytemuck::bytes_of(&part.instance(350.))
            );
        }
    }

    #[test]
    fn aerial_canopies_only_fill_standing_woods() {
        let land = Land::generate(DEFAULT_SEED);
        let mut scene = Scene::grow(&land);
        let k = crate::land::chunk_index(Vec2::ZERO);
        let mut oak = Tree::plant(vec2(5., 3.), 32., 0.6, 17);
        oak.data.lod_end = crate::construction::FAR;
        let dense = Tree {
            density: 255,
            ..oak
        };
        scene.chunks[k].trees = vec![
            oak,
            dense,
            Tree {
                cleared: true,
                ..dense
            },
            Tree {
                paved: true,
                ..dense
            },
        ];
        let mut batch = Batches::default();
        for (distance, height) in [(460., 1080), (1700., 2160), (1700., 1080), (2300., 1080)] {
            let view = Camera {
                distance,
                ..Camera::default()
            }
            .view(&land, [height * 16 / 9, height]);
            let block = Tile {
                k,
                d: distance,
                visible: true,
                cost: 1,
            };
            scene.assemble(&land, &view, &[block], &mut batch, Layer::None);
            let crowns = &batch.groups[Shape::Crown as usize];
            assert_eq!(crowns.len(), 2);
            assert_eq!(crowns[0].scale, oak.data.scale);
            assert_eq!(crowns[1].origin, oak.data.origin);
            assert_eq!(crowns[1].scale[1], oak.data.scale[1]);
            let width = crowns[1].scale[0] / oak.data.scale[0];
            if distance < 500. {
                assert_eq!(width, 1.);
            } else if height == 2160 {
                assert!((1.21..1.31).contains(&width));
            } else {
                assert!((1.5..1.68).contains(&width));
            }
        }
    }

    #[test]
    fn long_lens_keeps_the_visible_meadow_without_drawing_grass_below_the_eye() {
        let land = Land::generate(DEFAULT_SEED);
        let scene = Scene::grow(&land);
        let mut cache = Visible::default();
        for (focus, distance) in [
            (vec2(862., -485.), 48.),
            (vec2(862., -485.), 70.),
            (vec2(-3500., 2300.), 80.),
        ] {
            let camera = Camera {
                focus,
                distance,
                pitch: 0.59,
                yaw: std::f32::consts::FRAC_PI_8,
            };
            let view = camera.view(&land, [2560, 1440]);
            scene.build(&land, &view, &mut cache, Layer::None);
            let mut visible = 0;
            for inst in cache
                .active()
                .iter()
                .flat_map(|b| &b.groups[Shape::Grass as usize])
            {
                let root = Vec3::from_slice(&inst.origin);
                // A 35 m cache margin plus the half diagonal and grade of a
                // meadow tile. With a scaled eye exemption this exceeded 300 m.
                assert!(view.visible(root, 55.), "{camera:?} root {root}");
                if view.visible(root, 0.) && view.lens.distance(root) < inst.lod_end {
                    visible += 1;
                }
            }
            assert!(visible > 100, "{camera:?} only {visible} living tufts");
        }
    }

    #[test]
    fn workers_keep_the_same_instances_and_pier_order_through_view_changes() {
        let land = Land::generate(DEFAULT_SEED);
        let city = Start::Valley.build(&land).unwrap();
        let mut scene = Scene::grow(&land);
        scene.rebuild(&city, &land);
        let mut view = Visible::default();
        let mut serial = Batches::default();
        let mut wide = false;
        let mut offscreen = 0;
        for (camera, layer) in [
            (Camera::map(), Layer::None),
            (Start::Valley.street(), Layer::None),
            (Start::Valley.street(), Layer::Zoning),
            (
                Camera {
                    focus: vec2(862., -485.),
                    distance: 70.,
                    pitch: 0.61,
                    yaw: -0.28,
                },
                Layer::None,
            ),
            (Camera::map(), Layer::Traffic),
        ] {
            let camera = camera.view(&land, [1366, 768]);
            scene.build(&land, &camera, &mut view, layer);
            wide |= view.active().len() > 1;
            scene.assemble(&land, &camera, &view.tiles, &mut serial, layer);
            serial.add(
                Shape::Water,
                Instance::new(Vec3::ZERO, vec3(SIZE, 1., SIZE), 0., 2., Vec3::ONE, 0.),
            );
            for (shape, want) in serial.groups.iter().enumerate() {
                let got: Vec<_> = view
                    .active()
                    .iter()
                    .flat_map(|b| b.groups[shape].iter().copied())
                    .collect();
                assert!(bytemuck::cast_slice::<_, u8>(&got) == bytemuck::cast_slice::<_, u8>(want));
                let casters: Vec<_> = view
                    .active()
                    .iter()
                    .flat_map(|b| b.cast_only(shape))
                    .copied()
                    .collect();
                assert!(
                    bytemuck::cast_slice::<_, u8>(&casters)
                        == bytemuck::cast_slice::<_, u8>(serial.cast_only(shape))
                );
                for tree in &casters {
                    let mid = Vec3::from_slice(&tree.origin) + Vec3::Y * (tree.scale[1] * 0.47);
                    let radius = tree.scale[1] * 0.55 + tree.scale[0].max(tree.scale[2]) * 0.5;
                    assert!(!camera.visible(mid, radius + 8.));
                }
                offscreen += casters.len();
            }
            assert!(
                bytemuck::cast_slice::<_, u8>(&view.wakes)
                    == bytemuck::cast_slice::<_, u8>(&serial.wakes)
            );
        }
        assert!(wide);
        assert!(offscreen > 100);
    }
}
