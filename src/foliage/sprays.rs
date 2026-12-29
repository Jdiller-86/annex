//! Botanical cutouts on the actual ends of the modelled branches.
//! Near the camera a spray is a few metres of twigs, never a reduced
//! picture of the whole tree. All dimensions here are in atlas texels.
use super::{N, ROW, Species, hash, random};
use glam::{Vec2, vec2};

#[derive(Clone, Copy)]
enum Stroke {
    Twig,
    Needle,
    Oak,
    Birch,
}

struct Brush<'a> {
    canvas: &'a mut [[u8; 4]],
    offset: usize,
}

impl Brush<'_> {
    /// Rasterise a tapered stem or a single leaf along its midrib. The two
    /// halves lean in opposite directions, with a glint along the fold.
    fn paint(&mut self, kind: Stroke, p: Vec2, q: Vec2, radius: f32, light: f32) {
        let axis = q - p;
        let length = axis.length();
        if length < 0.2 {
            return;
        }
        let unit = axis / length;
        let low = (p.min(q) - radius - 1.).max(Vec2::splat(3.)).as_ivec2();
        let high = (p.max(q) + radius + 1.)
            .min(Vec2::splat((N - 4) as f32))
            .as_ivec2();
        for y in low.y..=high.y {
            for x in low.x..=high.x {
                let d = vec2(x as f32, y as f32) - p;
                let t = d.dot(unit) / length;
                if !(0.0..1.0).contains(&t) {
                    continue;
                }
                let width = match kind {
                    Stroke::Twig => 1. - 0.6 * t,
                    Stroke::Needle => 1. - 0.9 * t * t,
                    Stroke::Birch => (4. * t * (1. - t)).sqrt() * (1.24 - 0.61 * t),
                    Stroke::Oak => {
                        let lobe = (3.9 * t + 0.12).fract() - 0.5;
                        (4. * t * (1. - t)).sqrt() * (1. - 1.58 * lobe * lobe)
                    }
                };
                let across = unit.perp_dot(d);
                let edge = width * radius - across.abs();
                if edge < -0.4 {
                    continue;
                }
                let wood = matches!(kind, Stroke::Twig);
                let fold = across / (width * radius).max(0.5);
                let key = if wood {
                    0.57 + 0.08 * fold
                } else {
                    light * (0.77 + 0.28 * t + 0.13 * fold)
                        + if across.abs() < 0.65 { 0.089 } else { 0. }
                };
                let cell = &mut self.canvas[self.offset + y as usize * ROW + x as usize];
                let cover = (edge + 0.71).clamp(0., 1.);
                if cell[3] > 0 && cover < 0.5 {
                    continue;
                }
                *cell = [
                    (key * 255.) as u8,
                    if wood { 255 } else { 0 },
                    ((0.5 + 0.38 * fold) * 255.) as u8,
                    cell[3].max((cover * 255.) as u8),
                ];
            }
        }
    }

    fn spray(&mut self, kind: Species, tapered: bool, seed: u32) {
        let r = |salt| random(seed ^ salt);
        let conifer = kind.conifer();
        let twig = |t: f32| {
            vec2(
                253. + (r(1) - 0.5) * 49. * t + 31. * t * (1. - t),
                10. + 445. * t,
            )
        };
        for j in 0..8 {
            self.paint(
                Stroke::Twig,
                twig(j as f32 / 8.),
                twig((j + 1) as f32 / 8.),
                4.7 - 0.47 * j as f32,
                1.,
            );
        }
        let ranks = if conifer { 15 } else { 12 };
        for rank in 0..ranks {
            let key = hash(seed ^ (rank * 5639));
            let a = |salt| random(key ^ salt);
            let t = (rank as f32 + a(0)) / ranks as f32;
            let side = if rank % 2 == 0 { 1. } else { -1. };
            let envelope = if tapered {
                1. - 0.84 * t
            } else {
                (1. - (1.92 * t - 0.87).powi(2)).max(0.03).sqrt()
            };
            let root = twig(t * 0.91 + 0.013);
            let run = side * envelope * (105. + 66. * a(1));
            let lift = (37. + 73. * a(2)) * (1. - 0.53 * t);
            let end = root + vec2(run, lift);
            self.paint(Stroke::Twig, root, end, 2.08, 1.);
            let forward = (end - root).normalize();
            let light = 0.61 + 0.16 * t + 0.132 * a(3);
            let count = if conifer { 11 } else { 9 };
            for j in 0..count {
                let v = |n: u32| a(37 + j * 254 + n);
                let u = (j as f32 + 0.88 * v(0)) / count as f32;
                let dir = if j % 2 == 0 { 1. } else { -1. };
                let start = root.lerp(end, u);
                let section = (1. - 0.49 * u) * (0.74 + 0.51 * v(1));
                let along = forward + forward.perp() * (dir * (1.06 + 0.91 * v(2)));
                let tip = start + along * section * 27.;
                self.paint(Stroke::Twig, start, tip, 1.27, 1.);
                let bearing = along.normalize();
                let leaves = if conifer { 13 } else { 5 };
                for leaf in 0..leaves {
                    let q = |n: u32| v(20 + leaf * 11 + n);
                    let f = (leaf as f32 + q(0)) / leaves as f32;
                    let spin = if leaf % 2 == 0 { 1. } else { -1. };
                    let c = 0.23 + 1.03 * q(1);
                    let facing = bearing * c.cos() + bearing.perp() * c.sin() * spin;
                    let (stroke, len, w) = match kind {
                        Species::Oak => (Stroke::Oak, 16. + 15. * q(2), 5.3 + 4.2 * q(3)),
                        Species::Birch => (Stroke::Birch, 13. + 11. * q(2), 4.4 + 3.8 * q(3)),
                        Species::Fir => (Stroke::Needle, 12. + 11. * q(2), 1.24 + 0.86 * q(3)),
                        Species::Pine => (Stroke::Needle, 17. + 14. * q(2), 0.97 + 0.97 * q(3)),
                    };
                    let p = start.lerp(tip, f);
                    let key = light + 0.27 * (q(4) - 0.5) + 0.16 * (u - 0.37) + 0.08 * f;
                    self.paint(stroke, p, p + facing * len, w, key);
                }
            }
        }
    }
}

#[test]
fn leaves_keep_gaps_at_the_tips_and_cover_the_limb() {
    let atlas = super::mips(make());
    let mut offset = 0;
    for level in 0..=5 {
        let n = N >> level;
        let pitch = ROW >> level;
        for row in 0..2 {
            for species in Species::ALL {
                let start = offset + species as usize * n + row * n * pitch;
                let mut leaves = 0;
                let mut wood = 0;
                for y in 0..n {
                    for x in 0..n {
                        let pixel = atlas[start + y * pitch + x];
                        if pixel[3] > 105 {
                            if pixel[1] > 127 {
                                wood += 1;
                            } else {
                                leaves += 1;
                            }
                        }
                    }
                }
                let coverage = leaves as f32 / (n * n) as f32;
                assert!(
                    (0.07..0.76).contains(&coverage),
                    "{level}/{row} {species:?} {coverage:.3}"
                );
                if level == 0 {
                    assert!(wood > 100);
                }
            }
        }
        offset += 2 * n * pitch;
    }
}
pub(super) fn make() -> Vec<[u8; 4]> {
    let mut canvas = vec![[0; 4]; ROW * 2 * N];
    for species in Species::ALL {
        for row in 0..2 {
            let offset = species as usize * N + row * ROW * N;
            Brush {
                canvas: &mut canvas,
                offset,
            }
            .spray(species, row == 0, hash(7651 + offset as u32));
        }
    }
    canvas
}
