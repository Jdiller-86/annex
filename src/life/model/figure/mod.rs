//! People as continuous sculptures. Each look is modelled once as smooth
//! volumes, meshed, and then bent by a skeleton on the graphics card. The
//! wardrobe pictures bend the same mesh on the processor.
mod drape;
mod express;
mod face;
mod field;
mod hair;
mod head;
pub mod rig;
mod sew;
mod shape;
use super::citizen::Stance;
use crate::life::people::*;
use bytemuck::{Pod, Zeroable};
pub use express::Expression;
use field::{Field, trace};
use glam::{Vec2, Vec3, vec2, vec3};
use head::{Face, Head};
use rayon::{ThreadPool, ThreadPoolBuilder};
use rig::Follows;
pub use rig::{BONES, Joint, Rest};
pub use shape::Build;
use shape::Shape;
use std::{
    collections::{HashMap, HashSet, hash_map::DefaultHasher},
    hash::{Hash, Hasher},
    sync::{
        Arc, LazyLock, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

pub const SKIN: u8 = 0;
pub const EYES: u8 = 1;
pub const HAIR: u8 = 2;
pub const TOP: u8 = 3;
pub const BOTTOM: u8 = 4;
pub const LEATHER: u8 = 5;
pub const PLAIN: u8 = 6;
/// Teeth and tongue. They ride on the jaw but never stretch.
pub const MOUTH: u8 = 7;
pub const LASH: u8 = 8;
/// Whiskers, which move with the skin they grow from.
pub const BEARD: u8 = 9;
/// Cloth in the second colour of the outfit.
pub const TRIM: u8 = 10;
/// Closely clipped hair beneath individual longer locks.
pub const CROP: u8 = 11;
/// Headwear has its own grain under the hat band and around the crown.
pub const HAT: u8 = 12;
pub const FRAME: u8 = 13;
pub const LENS: u8 = 14;

/// One corner of the sculpture, in the resting pose.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Point {
    pub at: [f32; 3],
    /// The last component is how open the spot is to the light around it.
    pub normal: [i16; 4],
    pub paint: [u8; 4],
    /// Place on the cloth or along the lock of hair. 16000 is a metre.
    pub uv: [i16; 2],
    pub bones: [u8; 4],
    pub weights: [u8; 4],
}
#[derive(Default)]
pub struct Mesh {
    pub points: Vec<Point>,
    pub indices: Vec<u32>,
}
pub struct Sculpture {
    pub id: u64,
    pub near: Mesh,
    pub far: Mesh,
    pub rest: Rest,
}

/// Everything painted on rather than modelled, and what the face is doing.
/// Shared with people.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Tone {
    pub skin: [f32; 4],   // stubble
    pub lip: [f32; 4],    // blush
    pub brow: [f32; 4],   // weight
    pub iris: [f32; 4],   // freckles
    pub eye: [f32; 4],    // place and radius in the face
    pub lid: [f32; 4],    // half width, height above and below, tilt
    pub mouth: [f32; 4],  // height, half width, fullness above and below
    pub head: [f32; 4],   // origin and inverse scale
    pub look: [f32; 4],   // age, youth, gaze across and up
    pub hair: [f32; 4],   // how much of the roots shows on the skin
    pub streak: [f32; 4], // how much of it shows
    pub arch: [f32; 4],   // height of the brows, rise, start and length
    pub express: [[f32; 4]; 4],
    pub top: [f32; 4],     // second colour and print
    pub bottom: [f32; 4],  // second colour and print
    pub cut: [f32; 4],     // hem of the top, front closure, eyeliner, lip gloss
    pub main: [f32; 4],    // weave
    pub cloth: [f32; 4],   // weave
    pub leather: [f32; 4], // shine
    pub trim: [f32; 4],
    pub shadow: [f32; 4], // how much of it is worn
    pub nose: [f32; 4],   // nostril position and width
}

#[derive(Clone)]
pub struct Figure {
    pub sculpture: Arc<Sculpture>,
    pub joints: [Joint; BONES],
    /// Uneven growth: children are shorter than they are slim.
    pub scale: Vec3,
    pub tone: Tone,
}
impl Figure {
    pub fn at(&self, p: &Point) -> (Vec3, Vec3) {
        let mut at = Vec3::from(p.at);
        let mut n = vec3(p.normal[0] as f32, p.normal[1] as f32, p.normal[2] as f32);
        let t = &self.tone;
        let q = (at - Vec3::from_slice(&t.head)) * t.head[3];
        if q.y > -0.17 && matches!(p.paint[3], SKIN | LASH | BEARD | MOUTH) {
            let low = if p.paint[3] == MOUTH {
                p.uv[0] > 0
            } else {
                q.y < express::parting(q.x, &t.mouth)
            };
            let moved = if p.paint[3] != MOUTH {
                let (q, m) = express::warp_normal(q, n.normalize_or(Vec3::Z), low, t);
                n = m;
                q
            } else if low {
                express::swing(q, express::JAW * t.express[0][3])
            } else {
                q
            };
            at = Vec3::from_slice(&t.head) + moved / t.head[3];
        }
        let m = Joint::blend(&self.joints, p.bones, p.weights);
        (
            m.at(at) * self.scale,
            (m.turn * n / self.scale).normalize_or(Vec3::Y),
        )
    }
}

fn unit(c: Rgb) -> Vec3 {
    Vec3::from(c.map(|v| v as f32 / 255.))
}
/// A second colour which belongs with the first.
fn partner(base: Vec3, accent: Vec3) -> Vec3 {
    if base.distance(accent) > 0.28 {
        accent
    } else if base.dot(vec3(0.3, 0.6, 0.1)) > 0.5 {
        base * 0.55
    } else {
        base.lerp(Vec3::splat(0.95), 0.55)
    }
}
fn offset(t: u8) -> f32 {
    (t as f32 / 100. - 0.5) * 2.
}
fn head_scale(bio: &Profile) -> f32 {
    // With the body growing faster than the head, birthday changes
    // should be small even when a child crosses a life stage boundary.
    let left = 1. - bio.age.min(18) as f32 / 18.;
    1.09 + 0.57 * left * left
}
pub fn build(bio: &Profile) -> Build {
    let a = &bio.look;
    let young = 1. - field::smooth(2., 18., bio.age as f32);
    let f = a.features();
    let frame = offset(f.frame) * (1. - young);
    Build {
        breadth: (1. + offset(a.breadth) * 0.09 + offset(a.build) * 0.04 + 0.085 * frame)
            * (1. - 0.05 * young),
        hips: (1. + offset(a.hips) * 0.10 + offset(a.build) * 0.07 - 0.035 * frame)
            * (1. - 0.05 * young),
        weight: 1. + offset(a.build) * 0.22,
        curve: field::smooth(0.5, -0.45, frame) * (1. - young),
        frame,
        tone: offset(f.tone) * (1. - young),
        chest: offset(f.chest),
        young,
        aged: field::smooth(31., 80., bio.age as f32),
    }
}
/// The sliders of the face, softened for the young.
fn features(bio: &Profile) -> Face {
    let a = &bio.look;
    let f = a.features();
    let b = build(bio);
    let k = 1. - 0.55 * b.young;
    Face {
        frame: offset(f.frame) * k,
        jaw: offset(a.jaw) * k,
        cheeks: offset(a.cheeks),
        length: offset(f.length) * k,
        width: offset(f.width) * k,
        lip_balance: offset(f.lip_balance),
        opening: offset(f.opening) * (1. - 0.35 * b.young),
        chin: offset(f.chin) * k,
        brow: offset(f.brow) * k,
        nose: offset(a.nose) * k,
        bridge: offset(f.bridge) * k,
        wings: offset(f.wings) * k,
        tip: offset(f.tip),
        lips: offset(a.lips) * (1. - 0.43 * b.young),
        mouth: offset(f.mouth),
        eye_size: offset(a.eye_size),
        eye_gap: offset(a.eye_gap),
        tilt: offset(f.tilt),
        depth: offset(f.depth) * (1. - 0.38 * b.young),
        ears: offset(f.ears),
        weight: offset(a.build),
        young: b.young,
        aged: b.aged,
    }
}
pub fn rest(bio: &Profile) -> Rest {
    let b = build(bio);
    Rest {
        piercing: features(bio).piercing(),
        ..Rest::new(0.389 * b.breadth, 0.32 * b.hips, head_scale(bio))
    }
}
fn shape(bio: &Profile, look: Outfit) -> Shape {
    Shape {
        b: build(bio),
        r: rest(bio),
        h: Head::new(features(bio)),
        look,
        hair: bio.look.hair,
        glasses: bio.look.glasses,
        beard: if bio.age >= 13 {
            bio.look.beard
        } else {
            FacialHair::None
        },
        drape: Default::default(),
        girth: [0.13, 0.1],
    }
}

pub fn tone(bio: &Profile, look: &Outfit, stance: &Stance) -> Tone {
    let a = &bio.look;
    let f = a.features();
    let s = shape(bio, *look);
    let h = &s.h;
    let skin = unit(a.skin);
    let hair = unit(a.hair_tint);
    let (top, bottom) = look.prints();
    // A mouth is a warmer, deeper version of the skin around it.
    let lip = (skin * vec3(0.90, 0.60, 0.59) * 0.55 + unit(a.lip) * 0.45)
        .lerp(skin * vec3(1.02, 0.79, 0.76), s.b.young * 0.68);
    let stubble = match a.beard {
        _ if bio.age < 13 => 0.,
        FacialHair::Stubble => 0.6,
        FacialHair::Beard => 0.24,
        FacialHair::Goatee => 0.12,
        // A shaved chin still shows a little.
        _ => 0.16 * offset(f.frame).max(0.),
    };
    let hem = match look.top {
        Shirt::Blazer => 0.812,
        Shirt::Sweater => 0.85,
        Shirt::Coat => 0.5,
        Shirt::Dress => 0.53,
        _ => 0.866,
    };
    let closure = match look.top {
        Shirt::Button => 1.,
        Shirt::Polo => 2.,
        Shirt::Coat | Shirt::Sweater | Shirt::Blazer => 3.,
        _ => 0.,
    };
    let scalp = match a.hair {
        Hair::Bald => 0.10 + 0.12 * offset(f.frame).max(0.),
        Hair::Fade => 0.62,
        _ => 0.94,
    };
    let main = unit(look.main);
    let cloth = if look.top == Shirt::Dress {
        main
    } else {
        unit(look.fabric)
    };
    let mouth = h.mouth;
    let e = &stance.face;
    let mut express = e.pack();
    express[3][3] = h.tip.y;
    let trim = partner(main, unit(look.accent));
    // Brows always read against the skin, as faces are read by them.
    let lum = |c: Vec3| c.dot(vec3(0.3, 0.6, 0.1));
    let brow = hair * 0.62;
    let brow =
        (brow * (0.52 * lum(skin) / lum(brow).max(0.01)).min(1.)).lerp(skin, s.b.young * 0.31);
    let grown = 1. - s.b.young;
    Tone {
        skin: skin.extend(stubble).to_array(),
        lip: lip
            .extend((if a.blush { 1. } else { 0.25 }) + stance.flush)
            .to_array(),
        brow: brow
            .extend(
                (1. + 0.45 * offset(a.eyebrows) + 0.22 * offset(f.frame)) * (0.86 + 0.14 * grown),
            )
            .to_array(),
        iris: unit(a.eye).extend(f32::from(a.freckles)).to_array(),
        eye: h.eye.extend(h.ball).to_array(),
        lid: [h.lids.half, h.lids.up, h.lids.low, h.lids.tilt],
        mouth: [mouth.y, mouth.half, mouth.upper, mouth.lower],
        head: s.r.head.extend(1. / s.r.head_scale).to_array(),
        look: [s.b.aged, s.b.young, e.look[0], e.look[1]],
        hair: hair.extend(scalp).to_array(),
        streak: unit(f.streak).extend(f.streaks as f32 / 100.).to_array(),
        arch: [
            0.0234 + 0.0019 * h.face.eye_size - 0.0023 * offset(f.frame) - 0.0006 * s.b.young,
            0.0043 - 0.0015 * offset(f.frame) + 0.0023 * offset(f.arch) - 0.0012 * s.b.young,
            0.0118 + 0.0014 * offset(a.eye_gap) - 0.0010 * offset(f.frame),
            0.0385 + 0.0012 * offset(f.frame),
        ],
        express,
        top: trim.extend(top as u8 as f32).to_array(),
        bottom: partner(cloth, unit(look.accent))
            .extend(bottom as u8 as f32)
            .to_array(),
        cut: [hem, closure, f.liner as f32 / 100., f.gloss as f32 / 100.],
        main: main.extend(0.).to_array(),
        cloth: cloth.extend(0.).to_array(),
        leather: unit(look.footwear)
            .extend(if look.shoes == Shoe::Socks { 0. } else { 1. })
            .to_array(),
        trim: trim
            .lerp(Vec3::splat(0.93), 0.45)
            .extend(look.hat as u8 as f32)
            .to_array(),
        nose: h.nostril().extend(h.nose_width()).to_array(),
        shadow: unit(f.shadow_tint)
            .extend(f.shadow as f32 / 100.)
            .to_array(),
    }
}

struct Layer<'a> {
    field: &'a Field<'a>,
    /// Surface under another garment, which nobody will ever see.
    cover: Option<&'a Field<'a>>,
    /// Room for parts which are modelled on their own.
    hole: Option<&'a (dyn Fn(Vec3) -> bool + Sync)>,
    lo: Vec3,
    hi: Vec3,
    cell: f32,
    kind: u8,
    color: Vec3,
    /// Colour of the part below a height, as for the sole of a shoe.
    below: Option<(f32, Vec3, u8)>,
    follows: Follows,
    /// How cloth is laid out, if not as a shirt.
    weave: Option<&'a (dyn Fn(Vec3) -> Vec2 + Sync)>,
}
impl Mesh {
    fn add(&mut self, shape: &Shape, l: Layer<'_>, open: &Field<'_>) {
        use rayon::prelude::*;
        let mut s = trace(l.field, l.lo, l.hi, l.cell);
        let count = s.points.len();
        if l.kind == TOP && l.weave.is_none() {
            // Corners next to the armhole move onto it, so the seam is a line.
            s.points
                .par_iter_mut()
                .zip(&s.normals)
                .filter(|(p, _)| p.y > 1.2)
                .for_each(|(p, &n)| {
                    let i = usize::from(p.x > 0.);
                    let h = shape.armhole(*p, i);
                    if h.abs() < l.cell * 0.5 {
                        let axis = shape.scye(i).1;
                        let flat = (axis - n * n.dot(axis)).normalize_or(axis);
                        *p -= flat * (h / flat.dot(axis).max(0.4));
                    }
                });
        }
        let hidden: Vec<bool> = s
            .points
            .par_iter()
            .map(|&p| l.cover.is_some_and(|c| c(p) < -0.0035) || l.hole.is_some_and(|h| h(p)))
            .collect();
        // Skin under a sleeve or hair is neither shaded nor stored. A corner
        // on a seam is kept once for each piece of cloth it belongs to.
        let cloth = matches!(l.kind, TOP | BOTTOM);
        let sleeve: Vec<bool> = if l.kind == TOP {
            s.points.par_iter().map(|&p| shape.on_sleeve(p)).collect()
        } else {
            vec![]
        };
        let mut place = vec![u32::MAX; count * 2];
        let mut seen = Vec::with_capacity(count);
        let base = self.points.len() as u32;
        let first = self.indices.len();
        for t in s.indices.as_chunks::<3>().0 {
            if t.iter().all(|&i| hidden[i as usize]) {
                continue;
            }
            let middle = || t.iter().map(|&i| s.points[i as usize]).sum::<Vec3>() / 3.;
            let on = !sleeve.is_empty()
                && match t.iter().filter(|&&i| sleeve[i as usize]).count() {
                    0 => false,
                    3 => true,
                    _ => shape.on_sleeve(middle()),
                };
            for &i in t {
                let slot = &mut place[i as usize + if on { count } else { 0 }];
                if *slot == u32::MAX {
                    *slot = base + seen.len() as u32;
                    seen.push((i as usize, on));
                }
                self.indices.push(*slot);
            }
        }
        let mut lights: Vec<f32> = seen
            .par_iter()
            .map(|&(i, _)| {
                let (p, n) = (s.points[i], s.normals[i]);
                let mut light = 1.;
                for (d, k) in [(0.012, 0.32), (0.035, 0.3), (0.085, 0.26)] {
                    light -= k * (1. - (open(p + n * d) / d).clamp(0., 1.));
                }
                light
            })
            .collect();
        // Shade spreads a little, as it does on skin and cloth.
        for _ in 0..4 {
            let mut sum = vec![(0f32, 0f32); lights.len()];
            for t in self.indices[first..].as_chunks::<3>().0 {
                let t = t.map(|i| (i - base) as usize);
                let total: f32 = t.iter().map(|&i| lights[i]).sum();
                for i in t {
                    sum[i].0 += total;
                    sum[i].1 += 3.;
                }
            }
            for (l, (sum, n)) in lights.iter_mut().zip(sum) {
                *l = sum / f32::max(n, 1.);
            }
        }
        let points: Vec<Point> = seen
            .par_iter()
            .zip(&lights)
            .map(|(&(i, on), &light)| {
                let (p, n) = (s.points[i], s.normals[i]);
                let mut light = light;
                let (color, kind) = match l.below {
                    Some((y, c, k)) if p.y < y => (c, k),
                    _ => (l.color, l.kind),
                };
                if kind == SKIN {
                    let face = field::smooth(-0.10, -0.06, shape.r.face(p).y);
                    light = light.max(0.).powf(0.8 - 0.38 * face);
                }
                let g = shape.grip(p, l.follows);
                let [r, gr, b] = (color * 255.).round().to_array().map(|v| v as u8);
                let [x, y, z] = (n * 32767.).round().to_array().map(|v| v as i16);
                Point {
                    at: p.to_array(),
                    normal: [x, y, z, (light.clamp(0.1, 1.) * 32767.) as i16],
                    paint: [r, gr, b, kind],
                    uv: sew::pack(if cloth {
                        l.weave.map_or_else(|| shape.weave(p, on), |f| f(p))
                    } else if matches!(l.follows, Follows::Hand(_)) {
                        shape.fingertips(p)
                    } else {
                        Vec2::ZERO
                    }),
                    bones: g.bones,
                    weights: g.weights,
                }
            })
            .collect();
        self.points.extend(points);
    }
}

fn sculpt(s: &Shape, detail: f32) -> Mesh {
    let look = s.look;
    let mut m = Mesh::default();
    let skirt = s.skirted();
    let hatted = look.hat != Hat::None;
    let jacket = matches!(look.top, Shirt::Blazer | Shirt::Coat | Shirt::Sweater);
    let skin = |p: Vec3| s.skin(p);
    // The palm and forearm are traced at different resolutions. Give
    // both the same continuous surface through the wrist, then tuck the
    // two hidden ends inside that surface, as we do at the neckline.
    let wrist = |p: Vec3| {
        let i = usize::from(p.x > 0.);
        let axis = (s.r.wrist[i] - s.r.elbow[i]).normalize();
        (p - s.r.wrist[i]).dot(axis)
    };
    let hand = |p: Vec3| {
        let d = s.hand(p);
        let reach = wrist(p);
        if reach > 0.055 {
            d
        } else {
            field::join(d, skin(p), 0.012) + 0.002 * field::smooth(-0.029, -0.048, reach)
        }
    };
    let hat = |p: Vec3| s.hat(p);
    let top = |p: Vec3| s.top(p);
    let under = |p: Vec3| s.under(p);
    let trousers = |p: Vec3| s.trousers(p);
    let cloth = |p: Vec3| s.skirt(p);
    let shoe = |p: Vec3| s.shoe(p);
    let wrap = |p: Vec3| vec2(p.x.atan2(p.z - drape::AXIS) * 0.150, p.y);
    let legs = |p: Vec3| if skirt { cloth(p) } else { trousers(p) };
    // What the eye can meet from outside.
    let outside = |p: Vec3| {
        let mut d = skin(p);
        if p.y > 0.4 {
            d = d.min(top(p));
        }
        if p.y < 1.12 {
            d = d.min(legs(p));
        }
        if p.y < 0.3 {
            d = d.min(shoe(p));
        }
        if hatted && p.y > 1.2 {
            d = d.min(hat(p));
        }
        d
    };
    let clothes = |p: Vec3| {
        let mut d = 1f32;
        if p.y > 0.4 {
            d = top(p);
        }
        if p.y < 1.12 {
            d = d.min(legs(p));
        }
        if p.y < 0.26 {
            d = d.min(shoe(p));
        }
        d
    };
    let r = s.r;
    let tint = Vec3::ONE;
    let gap = |p: Vec3| face::hole(&s.h, s.r.face(p));
    let hs = r.head_scale;
    let reach = r.wrist[1].x + 0.08;
    let add = |m: &mut Mesh, l: Layer<'_>| m.add(s, l, &outside);
    let layer = |field, lo, hi, cell, kind, color, follows| Layer {
        field,
        cover: None,
        hole: None,
        lo,
        hi,
        cell: cell * detail,
        kind,
        color,
        below: None,
        follows,
        weave: None,
    };
    // The face and neck are finer than the limbs. Both read the same shape,
    // so they overlap without a seam.
    let chin = r.head.y - 0.135 * hs;
    let seam = chin.min(1.475);
    // The coarser neck slips under the finer one where they overlap.
    let tucked = |p: Vec3| {
        let plain = skin(p);
        let i = usize::from(p.x > 0.);
        if p.distance_squared(r.wrist[i]) < 0.085 * 0.085 {
            let reach = wrist(p);
            if reach > 0.035 {
                return plain + 0.035;
            }
            return field::join(plain, s.hand(p), 0.012)
                + 0.002 * field::smooth(-0.028, -0.010, reach);
        }
        plain + 0.0016 * field::smooth(seam - 0.028, seam - 0.016, p.y)
    };
    add(
        &mut m,
        Layer {
            cover: Some(&clothes),
            hole: Some(&gap),
            ..layer(
                &skin,
                vec3(-0.1 * hs, seam - 0.03, -0.12 * hs),
                vec3(0.1 * hs, r.head.y + 0.135 * hs, r.head.z + 0.115 * hs),
                // The entire head is larger relative to a toddler's body.
                // Its screen-space features need the same angular sample
                // density as an adult's, not twice the triangle count.
                0.00268 * hs,
                SKIN,
                tint,
                Follows::Face,
            )
        },
    );
    add(
        &mut m,
        Layer {
            cover: Some(&clothes),
            ..layer(
                &tucked,
                vec3(-reach, 0.05, -0.2),
                vec3(reach, seam + 0.004, 0.24),
                0.0098,
                SKIN,
                tint,
                Follows::Body,
            )
        },
    );
    for i in 0..2 {
        let w = r.wrist[i];
        let tip = w + (w - r.elbow[i]).normalize() * 0.17;
        add(
            &mut m,
            layer(
                &hand,
                w.min(tip) - 0.055,
                w.max(tip) + vec3(0.055, 0.03, 0.075),
                0.00385,
                SKIN,
                tint,
                Follows::Hand(i),
            ),
        );
    }
    if jacket {
        add(
            &mut m,
            Layer {
                cover: Some(&top),
                ..layer(
                    &under,
                    vec3(-0.15, 0.9, -0.13),
                    vec3(0.15, 1.52, 0.24),
                    0.0078,
                    PLAIN,
                    vec3(0.93, 0.92, 0.89),
                    Follows::Body,
                )
            },
        );
    }
    let hem = if look.top == Shirt::Coat { 0.47 } else { 0.78 };
    add(
        &mut m,
        layer(
            &top,
            vec3(-reach, hem, -0.22),
            vec3(reach, 1.54, 0.26),
            // Thick cloth has no fine folds to keep.
            if jacket { 0.0084 } else { 0.0070 },
            TOP,
            Vec3::ONE,
            Follows::Body,
        ),
    );
    if skirt {
        let (waist, hem) = s.skirt_span();
        let kind = if s.dress() { TOP } else { BOTTOM };
        add(
            &mut m,
            Layer {
                weave: Some(&wrap),
                ..layer(
                    &cloth,
                    vec3(-0.34, hem - 0.02, -0.32),
                    vec3(0.34, waist + 0.02, 0.32),
                    0.0090,
                    kind,
                    Vec3::ONE,
                    s.follows_skirt(),
                )
            },
        );
    } else {
        add(
            &mut m,
            Layer {
                cover: Some(&top),
                weave: Some(&wrap),
                ..layer(
                    &trousers,
                    vec3(-0.27, 0.02, -0.22),
                    vec3(0.27, 1.02, 0.22),
                    0.0090,
                    BOTTOM,
                    Vec3::ONE,
                    Follows::Body,
                )
            },
        );
    }
    let sole = if matches!(look.shoes, Shoe::Sneaker | Shoe::Trainer) {
        (Vec3::splat(0.92), PLAIN)
    } else {
        (Vec3::splat(0.4), LEATHER)
    };
    // Trousers fall over the shaft of a boot.
    let worn_over = |p: Vec3| !skirt && p.y > s.cut() + 0.018 && p.y < 0.4;
    for (i, f) in r.ankle.into_iter().enumerate() {
        add(
            &mut m,
            Layer {
                below: (look.shoes != Shoe::Socks).then_some((0.0235, sole.0, sole.1)),
                hole: Some(&worn_over),
                ..layer(
                    &shoe,
                    vec3(f.x - 0.1, -0.006, f.z - 0.12),
                    vec3(f.x + 0.1, 0.25, f.z + 0.22),
                    0.00595,
                    LEATHER,
                    Vec3::ONE,
                    Follows::Foot(i),
                )
            },
        );
    }
    sew::Tailor {
        s,
        m: &mut m,
        fine: detail < 1.5,
    }
    .finish();
    hair::style(s, &mut m, detail < 1.5);
    if hatted {
        add(
            &mut m,
            layer(
                &hat,
                r.head + vec3(-0.2, 0., -0.215) * hs,
                r.head + vec3(0.2, 0.19, 0.2) * hs,
                0.0044,
                HAT,
                Vec3::ONE,
                Follows::Head,
            ),
        );
    }
    face::Sitter {
        head: &s.h,
        at: r.head,
        scale: hs,
        open: &outside,
        skin: Vec3::ONE,
        fine: detail < 1.5,
    }
    .model(&mut m);
    m
}

/// Finished sculptures by look, with the turn each was last asked for, and
/// the looks still being made.
#[derive(Default)]
struct Shelf {
    made: HashMap<u64, (Arc<Sculpture>, u64)>,
    pending: HashSet<u64>,
    turn: u64,
}
static SHELF: LazyLock<Mutex<Shelf>> = LazyLock::new(Default::default);
/// Pictures, tests and measurements wait for every sculpture. A player never
/// does: the frame goes on and the new look follows a moment later.
static HURRY: AtomicBool = AtomicBool::new(false);
/// A few threads of its own, so modelling never holds up a frame.
static WORKSHOP: LazyLock<ThreadPool> = LazyLock::new(|| {
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    ThreadPoolBuilder::new()
        .num_threads((cores / 4).clamp(2, 6))
        .thread_name(|i| format!("sculptor {i}"))
        .build()
        .expect("sculpting threads")
});

pub fn never_wait() {
    HURRY.store(true, Ordering::Relaxed);
}
pub fn waits() -> bool {
    !HURRY.load(Ordering::Relaxed)
}
/// Do this away from the frame.
pub fn later(work: impl FnOnce() + Send + 'static) {
    WORKSHOP.spawn(work);
}

fn mark(bio: &Profile, look: &Outfit) -> u64 {
    let a = &bio.look;
    let mut h = DefaultHasher::new();
    [
        a.breadth, a.build, a.hips, a.jaw, a.cheeks, a.nose, a.lips, a.eye_size, a.eye_gap,
    ]
    .hash(&mut h);
    a.features().shape().hash(&mut h);
    // Young adults share one model until the first gradual change of the jaw and lids.
    [
        a.hair as u8,
        a.beard as u8,
        a.glasses as u8,
        bio.stage() as u8,
        if bio.age < 18 {
            bio.age
        } else {
            bio.age.clamp(31, 80)
        },
    ]
    .hash(&mut h);
    [
        look.top as u8,
        look.bottom as u8,
        look.shoes as u8,
        look.hat as u8,
    ]
    .hash(&mut h);
    h.finish()
}
impl Shelf {
    fn find(&mut self, id: u64) -> Option<Arc<Sculpture>> {
        self.turn += 1;
        let kept = self.made.get_mut(&id)?;
        kept.1 = self.turn;
        Some(kept.0.clone())
    }
    fn keep(&mut self, made: Arc<Sculpture>) {
        self.pending.remove(&made.id);
        self.turn += 1;
        self.made.insert(made.id, (made, self.turn));
        if self.made.len() > 28 {
            let id = *self
                .made
                .iter()
                .min_by_key(|(_, (_, last))| *last)
                .unwrap()
                .0;
            self.made.remove(&id);
        }
    }
    /// Only reserve room for work which can start soon. The caller asks
    /// for the current look on every frame, so a saturated workshop drops
    /// obsolete slider positions instead of queuing them behind one another.
    fn reserve(&mut self, id: u64, workers: usize) -> bool {
        self.pending.len() < workers && self.pending.insert(id)
    }
}

/// The sculpture of this person in this outfit. Made once and kept.
pub fn sculpture(bio: &Profile, look: &Outfit) -> Arc<Sculpture> {
    let id = mark(bio, look);
    if let Some(s) = SHELF.lock().unwrap().find(id) {
        return s;
    }
    let s = shape(bio, *look).hang();
    let rest = Stance::fit(s.r, |v| s.trunk(v));
    let (near, far) = rayon::join(|| sculpt(&s, 1.), || sculpt(&s, 2.1));
    let made = Arc::new(Sculpture {
        id,
        near,
        far,
        rest,
    });
    SHELF.lock().unwrap().keep(made.clone());
    made
}
/// The same sculpture if it is at hand. Otherwise it is started, once.
pub fn ready(bio: &Profile, look: &Outfit) -> Option<Arc<Sculpture>> {
    if waits() {
        return Some(sculpture(bio, look));
    }
    begin(bio, look)
}
fn begin(bio: &Profile, look: &Outfit) -> Option<Arc<Sculpture>> {
    let id = mark(bio, look);
    let mut shelf = SHELF.lock().unwrap();
    let found = shelf.find(id);
    if found.is_none() && shelf.reserve(id, WORKSHOP.current_num_threads()) {
        let (bio, look) = (bio.clone(), *look);
        later(move || drop(sculpture(&bio, &look)));
    }
    found
}

fn step(a: f32, b: f32, x: f32) -> f32 {
    field::smooth(a, b, x)
}
fn wrap(x: f32) -> f32 {
    (x - x.floor() - 0.5).abs()
}
fn speck(x: f32, y: f32) -> f32 {
    let v = (x * 127.1 + y * 311.7).sin() * 43758.547;
    v - v.floor()
}
fn grain(p: Vec2) -> f32 {
    let f = p.floor();
    let t = p - f;
    let k = t * t * (3. - 2. * t);
    let row = |y| speck(f.x, y) * (1. - k.x) + speck(f.x + 1., y) * k.x;
    row(f.y) * (1. - k.y) + row(f.y + 1.) * k.y - 0.5
}
/// The painted layer for the wardrobe pictures. People.wgsl has its twin.
pub fn paint(kind: u8, base: Vec3, at: Vec3, uv: Vec2, tone: &Tone) -> Vec3 {
    let q = (at - Vec3::from_slice(&tone.head)) * tone.head[3];
    let of = |c: &[f32; 4]| Vec3::from_slice(c) * base;
    match kind {
        SKIN => {
            let mut c = face_paint(of(&tone.skin), q, tone);
            if uv.x < 0. {
                let roots =
                    Vec3::from_slice(&tone.hair) * (0.78 + 0.15 * grain(q.truncate() * 850.));
                return c.lerp(roots, -0.84 * uv.x);
            }
            c *= Vec3::ONE.lerp(vec3(1., 0.86, 0.81), uv.y);
            c.lerp(vec3(0.96, 0.755, 0.693), step(0.63, 0.93, uv.x) * 0.38)
        }
        EYES => eye_paint(q, tone),
        CROP => {
            let flow = uv + Vec2::Y * (0.0035 * grain(uv * 42.));
            let wide = grain(flow * vec2(55., 294.));
            let tufts = grain(flow * vec2(140., 824.));
            let fibre = grain(flow * vec2(320., 1950.));
            let hair = Vec3::from_slice(&tone.hair);
            let strands = hair * (0.88 + 0.21 * wide + 0.32 * tufts + 0.34 * fibre);
            let roots = Vec3::from_slice(&tone.skin)
                .lerp(hair * 0.62, if tone.hair[3] == 0.62 { 0.73 } else { 0.95 });
            roots.lerp(strands, base.y)
        }
        HAIR | BEARD => hair_paint(Vec3::from_slice(&tone.hair), base, tone),
        TOP => cloth_paint(of(&tone.main), at, uv, tone.top, true),
        BOTTOM => cloth_paint(of(&tone.cloth), at, uv, tone.bottom, false),
        LEATHER => of(&tone.leather),
        FRAME => vec3(0.112, 0.095, 0.133).lerp(vec3(0.88, 0.651, 0.305), base.x),
        LENS => vec3(0.19, 0.168, 0.22) + Vec3::splat(0.095 * step(-0.002, 0.016, q.y)),
        TRIM => of(&tone.trim),
        HAT => {
            let a = q.x.atan2(q.z + 0.02);
            let h = q.y - 0.16 * q.z;
            let ink = of(&tone.trim).lerp(of(&tone.main), 0.18);
            let shade = match tone.trim[3] as u8 {
                i if i == Hat::Beanie as u8 => {
                    0.925
                        + 0.065
                            * (a * 84. + 0.47 * (h * 1320.).sin()).cos()
                            * step(0.158, 0.122, q.y)
                        - 0.18 * step(0.005, 0., (h - 0.064).abs())
                }
                i if i == Hat::Cap as u8 => {
                    let seam = (a * 3.).cos().abs() * q.x.hypot(q.z + 0.02) / 3.;
                    0.97 - 0.23 * step(0.0019, 0., seam) * step(0.037, 0.041, h)
                        - 0.14 * step(0.0023, 0.0003, (h - 0.039).abs())
                }
                i if i == Hat::Sun as u8 => 0.965 + 0.04 * (q.x.hypot(q.z + 0.01) * 1470.).cos(),
                _ => 0.96,
            };
            ink * shade
        }
        _ => base,
    }
}
fn line(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let (pa, ba) = (p - a, b - a);
    (pa - ba * (pa.dot(ba) / ba.length_squared()).clamp(0., 1.)).length()
}
fn face_paint(base: Vec3, q: Vec3, t: &Tone) -> Vec3 {
    let mut c = base;
    if q.y < -0.15 || q.length_squared() > 0.03 {
        return c;
    }
    // Roots show through the skin along the hairline.
    if t.hair[3] > 0. {
        let edge = hair::scalp(q);
        let ragged = 0.0036
            * (0.5
                + 0.28 * (q.x * 1700. + q.z * 1300.).sin()
                + 0.22 * (q.x * 2900. - q.z * 2300. + 1.3).sin());
        let cover = if t.hair[3] == 0.62 {
            let blade = q.y - 0.24 * q.z;
            let fleck = grain(vec2(q.x.abs() * 0.6 - q.z, q.y) * 1150.);
            let taper = step(-0.032, 0.048, blade);
            (0.053 + 0.92 * taper + fleck * 0.60 * taper).clamp(0., 1.)
        } else {
            t.hair[3]
        };
        let roots = step(-0.0015, 0.011, edge - ragged) * cover;
        c = c.lerp(Vec3::from_slice(&t.hair) * 0.62, roots);
    }
    let x = q.x.abs();
    let right = usize::from(q.x > 0.);
    let [e0, e1, e2, _] = t.express;
    let front = step(0.0, 0.045, q.z);
    let spot = |cx: f32, cy: f32, rx: f32, ry: f32| {
        (-((x - cx) / rx).powi(2) - ((q.y - cy) / ry).powi(2)).exp()
    };
    // Blood shows in the cheeks, the nose and the ears.
    let nose = t.express[3][3];
    let rose = spot(0.045, -0.026, 0.021, 0.016) * (0.40 + 0.59 * t.lip[3])
        + 0.40 * spot(0., nose, 0.014, 0.010)
        + 0.21 * spot(0., -0.104, 0.016, 0.012);
    let ear = 0.4 * step(0.070, 0.078, x) * step(0.02, -0.01, q.z);
    c *= Vec3::ONE.lerp(vec3(1.075, 0.80, 0.82), rose * front + ear);
    // Thin skin around the eyes.
    let thin =
        spot(t.eye[0] - 0.002, t.eye[1] - 0.0135, 0.0165, 0.0065) * (0.14 + 0.82 * t.look[0]);
    c *= Vec3::ONE.lerp(vec3(0.88, 0.82, 0.84), thin * front);
    if t.iris[3] > 0. {
        // Scattered, each with a size and place of its own.
        let (a, b) = (q.x * 430., q.y * 430. + 0.5 * (q.x * 430.).floor());
        let (i, j) = (a.floor(), b.floor());
        let shift = vec2(speck(j, i) - 0.5, speck(i + 9., j) - 0.5) * 0.5;
        let off = (vec2(a - i - 0.5, b - j - 0.5) - shift).length();
        let size = 0.12 + 0.26 * speck(i, j + 5.);
        let dot = step(0.45, 0.75, speck(i, j))
            * step(size + 0.12, size - 0.08, off)
            * (spot(0.034, -0.02, 0.028, 0.014) + 0.8 * spot(0., -0.012, 0.012, 0.012)).min(1.);
        c *= Vec3::ONE.lerp(vec3(0.84, 0.72, 0.65), dot * front);
    }
    if t.skin[3] > 0. {
        let low = step(-0.032, -0.062, q.y + 0.25 * (0.05 - q.z).max(0.))
            * step(-0.02, 0.03, q.z)
            * step(-0.143, -0.099, q.y);
        let lip = spot(0., t.mouth[0], 0.026, 0.0105);
        let grain = 0.8 + 0.4 * speck((q.x * 1700.).floor(), (q.y * 1700.).floor());
        c = c.lerp(
            Vec3::from_slice(&t.brow).lerp(c * 0.55, 0.45),
            t.skin[3] * low * (1. - lip) * grain * 0.72,
        );
    }
    if q.z < 0.03 {
        return c;
    }
    let at = vec2(x, q.y);
    // Skin folds where the muscles gather it.
    let smile = e0[right];
    let corner = vec2(t.mouth[1] + 0.0085, t.mouth[0] + 0.002);
    let fold = line(at, vec2(0.0165, nose + 0.001), corner);
    let crease = (-(fold / 0.0034).powi(2)).exp()
        * (0.05 + 0.34 * t.look[0] + 0.26 * smile.max(0.) + 0.2 * e1[3]);
    let glabella = (-((x - 0.0062) / 0.0013).powi(2)).exp()
        * step(0.012, 0.018, q.y)
        * step(0.036, 0.026, q.y);
    let raised = (0.5 * (e2[0] + e2[1 + right])).max(0.);
    let rows = ((q.y * 640. + 0.6 * (x * 90.).sin()).sin() * 0.5 + 0.5).powi(6);
    let forehead = rows * step(0.040, 0.048, q.y) * step(0.078, 0.064, q.y) * step(0.05, 0.03, x);
    // Lower lid, fan of creases at the temple and a short fold below
    // the mouth. All track the fitted eye and mouth, including wide faces.
    let age = t.look[0];
    let dx = x - t.eye[0];
    let lid_arc = q.y + 0.013 - 18. * dx * dx - 0.12 * dx;
    let lid_mask = step(0.021, 0.010, dx.abs());
    let bag = (-(lid_arc / 0.00155).powi(2)).exp() * lid_mask;
    let side = dx - t.lid[0];
    let ray = |s: f32| (-((q.y - side * s + 0.002) / 0.00125).powi(2)).exp();
    let fan =
        (ray(0.21) + ray(-0.12) + ray(-0.51)) * step(0., 0.005, side) * step(0.022, 0.007, side);
    let marionette = line(
        at,
        corner - vec2(0.004, 0.003),
        corner + vec2(0.001, -0.018),
    );
    let drop = (-(marionette / 0.0024).powi(2)).exp();
    let wear = crease
        + (bag * 0.29 + fan * 0.23 + drop * 0.27) * age
        + glabella * (0.36 * e2[3].max(0.) + 0.25 * age)
        + forehead * (0.20 * raised + 0.32 * age);
    c *= Vec3::ONE.lerp(vec3(0.66, 0.52, 0.48), wear.min(0.8));
    // Lids: a crease, lashes above and a thin line below.
    let lids = express::Lids {
        half: t.lid[0],
        up: t.lid[1],
        low: t.lid[2],
        tilt: t.lid[3],
    };
    let (ex, ey) = (x - t.eye[0], q.y - t.eye[1]);
    let (hi, lo) = lids.edges(ex);
    let (up, low) = (ey - hi, lo - ey);
    let along = step(1.22, 0.96, (ex / t.lid[0]).abs());
    let above = step(-0.001, 0.001, ey - (hi + lo) * 0.5);
    let gap = up.max(low);
    let lid = above * along;
    c *= Vec3::ONE.lerp(
        vec3(0.80, 0.68, 0.66),
        lid * step(0.0084, 0.002, up) * (0.33 - 0.16 * t.look[1]),
    );
    c = c.lerp(
        Vec3::from_slice(&t.shadow),
        lid * step(0.0125, 0.002, up) * t.shadow[3] * 0.75,
    );
    c *= 1.
        - (0.108 + 0.05 * age - 0.05 * t.look[1]) * lid * (-((up - 0.0050) / 0.0014).powi(2)).exp();
    let ink = 0.00043 + 0.00125 * t.cut[2] * step(-0.3, 0.9, ex / t.lid[0]);
    let lash = along * step(ink + 0.0006, ink - 0.0004, gap);
    let tear = along * (1. - above) * (-((ey - lo) / 0.00081).powi(2)).exp();
    let waterline = (c * vec3(1.3, 1.03, 1.04)).lerp(vec3(0.96, 0.74, 0.72), 0.35);
    c = c.lerp(waterline, tear * 0.56);
    let dark = lash
        * (above * (0.53 + 0.47 * t.cut[2] - 0.12 * t.look[1])
            + (1. - above) * (0.03 + 0.55 * t.cut[2]));
    c = c.lerp(vec3(0.118, 0.076, 0.061), dark);
    // A wing of eyeliner.
    let wing = line(
        vec2(ex, ey),
        vec2(t.lid[0] * 0.96, t.lid[3] * t.lid[0]),
        vec2(t.lid[0] * 1.32, t.lid[3] * t.lid[0] + 0.0036),
    );
    c = c.lerp(
        vec3(0.10, 0.07, 0.06),
        step(0.0012, 0.0004, wing) * step(0.45, 0.8, t.cut[2]),
    );
    // Brows, thick by the nose and fine at the temple, drawn hair by hair.
    let along = (x - t.arch[2]) / t.arch[3];
    let k = along.clamp(0., 1.);
    let mid =
        t.arch[0] + t.arch[1] * ((k.powf(1.23) * 2.94).sin() + 0.12 * (1. - k)) - 0.0017 * k * k;
    let thick = 0.0041 * t.brow[3] * (1.02 - 0.72 * k * k) * (0.72 + 0.28 * step(0., 0.12, along));
    let across = (q.y - mid) / thick;
    let brow = step(1.15, 0.45, across.abs()) * step(-0.08, 0.20, along) * step(1.03, 0.82, along);
    let lean = 0.52 + 0.84 * k;
    let hairs = {
        let tuft = x - (q.y - mid) * lean * 1.28;
        (tuft * 3260. + 1.7 * (tuft * 1140.).sin()).sin()
    };
    let hairs = 0.64 + 0.36 * step(-0.7, 0.5, hairs + 0.68 * (1. - across.abs()));
    c = c.lerp(
        Vec3::from_slice(&t.brow),
        brow * (0.96 - 0.16 * step(0.4, 0., along)) * hairs,
    );
    // Nostrils.
    c *= 1.
        - (0.39 - 0.09 * t.look[1])
            * spot(t.nose[0], t.nose[1] - 0.0004, 0.0030 * t.nose[3], 0.0022)
            * step(t.nose[2] - 0.017, t.nose[2] - 0.005, q.z);
    // Lips, darkest where they meet.
    let rest = express::parting(x, &t.mouth);
    let u = (x / t.mouth[1]).min(1.);
    let round = 1. - u * u;
    let bow = 1. - 0.2 * (-(x / 0.0042).powi(2)).exp() + 0.06 * (-((u - 0.3) / 0.16).powi(2)).exp();
    let hi = rest + t.mouth[2] * bow * round.powf(0.95);
    let lo = rest - t.mouth[3] * round.powf(0.80);
    let there = step(0.062, 0.070, q.z) * step(1.0, 0.94, u);
    let lips = step(-0.0010, 0.0005, hi - q.y) * step(-0.0013, 0.0008, q.y - lo) * there;
    let upper = q.y > rest;
    let depth = if upper {
        (q.y - rest) / (hi - rest).max(0.0005)
    } else {
        (rest - q.y) / (rest - lo).max(0.0005)
    };
    let mut lip = Vec3::from_slice(&t.lip);
    lip *= if upper { 0.88 } else { 1.04 };
    lip *= 0.80 + 0.20 * step(0., 0.35, depth);
    lip *= 0.975 + 0.025 * (x * 2400. + 2. * (q.y * 300.).sin()).sin();
    let glow = (-((depth - 0.50) / 0.22).powi(2)).exp() * (1. - u) * if upper { 0.35 } else { 1. };
    lip = lip.lerp(Vec3::ONE, glow * (0.05 + 0.3 * t.cut[3]));
    c = c.lerp(lip, lips * (0.88 - 0.18 * t.look[1]));
    let seam = step(0.00087, 0.00014, (q.y - rest).abs())
        * step(1.03, 0.94, x / t.mouth[1])
        * step(0.045, 0.058, q.z);
    c.lerp(
        lip * vec3(0.66, 0.47, 0.45),
        seam * (0.70 - 0.18 * t.look[1]),
    )
}
/// Half width of the iris as a share of the eyeball.
const IRIS: f32 = 0.414;
fn eye_paint(q: Vec3, t: &Tone) -> Vec3 {
    let side = q.x.signum();
    let n = vec3(q.x - t.eye[0] * side, q.y - t.eye[1], q.z - t.eye[2]) / t.eye[3];
    let look = vec2(
        n.x - t.look[2] * 0.42 + 0.013 * side,
        n.y - t.look[3] * 0.30 - 0.046,
    ) / (IRIS + 0.052 * t.look[1]);
    let d = look.length();
    let iris = Vec3::from_slice(&t.iris);
    // The lid shades the white, and its corners are pink.
    let deep = Vec3::from_slice(&t.skin).dot(vec3(0.3, 0.6, 0.1));
    let lids = express::Lids {
        half: t.lid[0],
        up: t.lid[1],
        low: t.lid[2],
        tilt: t.lid[3],
    };
    let (hi, lo) = lids.edges(q.x.abs() - t.eye[0]);
    let top = hi + (lo - hi) * t.express[3][usize::from(side > 0.)].max(0.) * 0.82;
    let shade = 0.56 + 0.44 * step(0., 0.0062, top - q.y + t.eye[1]);
    let mut c = vec3(0.791, 0.773, 0.753) * (0.84 + 0.16 * step(0.15, 0.6, deep));
    c *= Vec3::ONE.lerp(vec3(0.95, 0.74, 0.68), step(0.43, 0.93, n.x.abs()));
    let turn = look.y.atan2(look.x);
    let rays = 0.96
        + 0.095 * (turn * 17. + 1.3 * (turn * 5.).sin() + 3. * d).sin()
        + 0.065 * (turn * 41. - 4. * d).sin();
    let light = 0.68 + 0.50 * step(0.52, -0.7, look.y);
    let amber = (-((d - 0.536) / 0.146).powi(2)).exp();
    let mut color =
        (iris * (1.07 + 0.11 * amber) + vec3(0.047, 0.035, 0.019) * amber) * rays * light;
    color = color.lerp(iris * 0.28, step(0.77, 0.99, d));
    c = c.lerp(color, step(1.06, 0.94, d));
    c = c.lerp(vec3(0.039, 0.024, 0.022), step(0.50, 0.421, d)) * shade;
    let sky = (-((look.x + 0.14) / 0.65).powi(2) - ((look.y - 0.39) / 0.265).powi(2)).exp();
    c = c.lerp(vec3(0.69, 0.80, 0.92), 0.26 * sky);
    let wet = (-((q.y - t.eye[1] - lo - 0.00054) / 0.00041).powi(2) - (n.x / 0.49).powi(2)).exp();
    c = c.lerp(vec3(0.99, 0.765, 0.62), 0.31 * wet);
    c = c.lerp(
        vec3(1., 0.99, 0.965),
        step(0.214, 0.11, (look + vec2(0.294, -0.29)).length()),
    );
    c.lerp(
        Vec3::ONE,
        0.32 * step(0.129, 0.05, (look + vec2(-0.43, 0.29)).length()),
    )
}
/// `lock` holds how far along it is, how far across, and its own shade.
fn hair_paint(base: Vec3, lock: Vec3, t: &Tone) -> Vec3 {
    let (along, across, own) = (lock.x, lock.y, lock.z);
    let across = across + 0.041 * (along * 6. + own * 33.).sin();
    let fine = grain(vec2(along * 2.1 + own * 98., across * 26. + own * 61.));
    let wide = grain(vec2(along * 1.2 + own * 31., across * 6.7 + own * 53.));
    let streak = step(0.52, 0.72, own) * step(0.05, 0.30, along) * t.streak[3];
    let c = base.lerp(Vec3::from_slice(&t.streak), streak);
    c * (0.899 + 0.132 * own + 0.36 * fine + 0.223 * wide)
        * (0.94 + 0.075 * step(0.01, 0.44, along) - 0.032 * step(0.67, 1., along))
}
/// A fabric cutting on the same scale as the worn design. Centre the
/// cutting on the chest stripe or leg seam so these details are visible.
pub(super) fn cutting(base: Rgb, accent: Rgb, style: Print, top: bool) -> impl Fn(f32, f32) -> Rgb {
    let base = unit(base);
    let ink = partner(base, unit(accent))
        .extend(style as u8 as f32)
        .to_array();
    move |x, y| {
        let u = (x - 0.5) * 0.27;
        let v = if top { 1.237 } else { 0.54 } + (0.5 - y) * 0.175;
        let at = if style == Print::Side {
            vec3(0.16, v, u)
        } else {
            vec3(u, v, 0.11)
        };
        let c = cloth_paint(base, at, vec2(u, v), ink, top);
        (c * 255.).round().to_array().map(|n| n as u8)
    }
}
fn cloth_paint(base: Vec3, at: Vec3, uv: Vec2, second: [f32; 4], top: bool) -> Vec3 {
    let x = at.x.abs();
    let (u, v) = (uv.x, uv.y);
    // Sleeves are laid out beside the front.
    let arm = top && u.abs() > 0.42;
    let ink = Vec3::from_slice(&second);
    let mut c = base;
    let line = |p: f32, w: f32| step(w + 0.012, w - 0.012, wrap(p));
    match second[3] as u32 {
        1 => c = c.lerp(ink, step(0.02, -0.02, wrap(v / 0.058) - 0.25)),
        2 => c = c.lerp(ink, 0.75 * line(u / 0.019 + 0.5, 0.075)),
        3 => {
            let (a, b) = (
                step(0.02, -0.02, wrap(u / 0.052) - 0.24),
                step(0.02, -0.02, wrap(v / 0.052) - 0.24),
            );
            c = c.lerp(ink, 0.36 * a + 0.36 * b);
            c = c.lerp(
                vec3(0.95, 0.9, 0.8),
                0.5 * line(u / 0.052, 0.035).max(line(v / 0.052, 0.035)),
            );
        }
        4 => {
            let row = (v / 0.031).floor();
            let (a, b) = (wrap(u / 0.036 + row * 0.5) * 0.036, wrap(v / 0.031) * 0.031);
            c = c.lerp(ink, step(0.0062, 0.0048, a.hypot(b)));
        }
        5 => {
            let row = (v / 0.055).floor();
            let (a, b) = (u / 0.06 + row * 0.37, v / 0.055);
            let (a, b) = ((a - a.floor() - 0.5) * 0.06, (b - b.floor() - 0.5) * 0.055);
            let turn = b.atan2(a);
            let petal = 0.0125 * (0.62 + 0.38 * (turn * 5. + row).cos());
            let d = a.hypot(b);
            let leaf = ((a - 0.017).powi(2) + ((b + 0.016) * 2.1).powi(2)).sqrt();
            c = c.lerp(vec3(0.36, 0.5, 0.32), 0.8 * step(0.0085, 0.0065, leaf));
            c = c.lerp(ink, step(petal + 0.001, petal - 0.001, d));
            c = c.lerp(vec3(0.95, 0.78, 0.35), step(0.0038, 0.0028, d));
        }
        6 => {
            let indigo = grain(uv * vec2(21., 65.));
            let nap = grain(uv * vec2(425., 170.));
            c *= 0.966 + 0.065 * ((u + v) * 1900.).sin() + 0.081 * indigo + 0.135 * nap;
            let patch = |y: f32, w: f32, a: f32, b: f32| {
                (-((v - y) / a).powi(2) - ((x - w) / b).powi(2)).exp()
            };
            let worn = step(0.008, 0.082, at.z)
                * (0.48 * patch(0.68, 0.098, 0.145, 0.103)
                    + 0.42 * patch(0.473, 0.105, 0.057, 0.071))
                + step(-0.044, -0.117, at.z) * 0.31 * patch(0.816, 0.085, 0.094, 0.093);
            c = c.lerp(c * 1.22 + 0.099, worn * (0.88 + 0.24 * indigo));
            let seam = (at.z - 0.002).abs();
            let thread = step(0.00135, -0.00005, (seam - 0.0042).abs());
            let stitches = 0.67 + 0.33 * (v * 1400.).sin();
            c = c.lerp(
                vec3(0.76, 0.54, 0.31),
                0.7 * thread * stitches * step(0.105, 0.134, x),
            );
        }
        7 => c *= 0.92 + 0.1 * (u * 620.).sin(),
        8 => {
            let band = step(0.056, 0.05, (v - 1.225).abs());
            c = c.lerp(ink, band * if arm { 0. } else { 1. });
        }
        9 => {
            let zig = v - 0.013 * wrap(u / 0.036) * 2.;
            let zone = step(0.075, 0.068, (v - 1.27).abs());
            c = c.lerp(ink, zone * step(0.02, -0.02, wrap(zig / 0.027) - 0.22));
        }
        10 => {
            let zig = u + 0.007 * wrap(v / 0.02) * 2.;
            c *= 0.9 + 0.17 * step(0.05, -0.05, wrap(zig / 0.011) - 0.25);
        }
        11 => {
            c = c.lerp(
                ink,
                step(0.0135, 0.0115, at.z.abs()) * step(0.1, 0.115, x) * step(0.96, 0.95, v),
            )
        }
        _ => c *= 0.985 + 0.03 * (speck((u * 900.).floor(), (v * 900.).floor()) - 0.5),
    }
    if !top {
        let seam = step(0.0024, 0.001, (at.z - 0.002).abs()) * step(0.1, 0.12, x);
        c *= 1. - 0.25 * seam;
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frames_have_two_nose_contacts_and_keep_clear_of_both_eyes() {
        let extremes =
            [(4, 0, 100), (16, 100, 0), (25, 100, 100), (73, 0, 0)].map(|(age, gap, bridge)| {
                let mut p = Profile::new(&mut Dice(2471), age);
                p.look.eye_gap = gap;
                p.look.face = Some(Features {
                    bridge,
                    ..p.look.features()
                });
                p
            });
        let gallery = [3, 8, 15, 28, 74].into_iter().flat_map(|age| {
            PORTRAITS.map(|(_, style)| {
                let mut p = Profile::new(&mut Dice(9277), age);
                let mut features = p.look.features();
                style.apply(&mut p.look, &mut features);
                p.look.face = Some(features);
                p
            })
        });
        for mut p in extremes.into_iter().chain(gallery) {
            let age = p.age;
            let h = Head::new(features(&p));
            assert!(
                h.at(rest(&p).piercing) < 0.,
                "hoop misses the earlobe, age {age}"
            );
            p.look.glasses = Glasses::None;
            let casual = p.look.closet[0];
            let bare = mark(&p, &casual);
            for glasses in [Glasses::Round, Glasses::Square, Glasses::Sun] {
                p.look.glasses = glasses;
                assert_ne!(mark(&p, &casual), bare);
                let s = shape(&p, casual).hang();
                for fine in [true, false] {
                    let mut mesh = Mesh::default();
                    sew::Tailor {
                        s: &s,
                        m: &mut mesh,
                        fine,
                    }
                    .glasses();
                    let mut pad = [false; 2];
                    let mut shade = false;
                    for v in mesh.points {
                        let q = s.r.face(Vec3::from(v.at));
                        let eye = vec3(q.x.abs(), q.y, q.z) - s.h.eye;
                        assert!(
                            eye.length() > s.h.ball + 0.001,
                            "rim clips eye at {q:?} for {age} {glasses:?}"
                        );
                        if v.paint[3] == LENS {
                            shade = true;
                            assert!(eye.z > s.h.ball + 0.003);
                        } else if q.x.abs() < 0.014 && q.y < -0.001 && s.h.at(q).abs() < 0.003 {
                            pad[usize::from(q.x > 0.)] = true;
                        }
                    }
                    assert_eq!(pad, [true, true], "{age} {glasses:?}");
                    assert_eq!(shade, glasses == Glasses::Sun);
                }
            }
        }
    }
    #[test]
    fn hats_seat_below_the_crown_and_leave_the_eyebrows_clear() {
        for age in [3, 8, 22, 73] {
            let bio = Profile::new(&mut Dice(4237), age);
            for hat in [Hat::Cap, Hat::Beanie] {
                let outfit = Outfit {
                    hat,
                    ..bio.look.closet[0]
                };
                let s = shape(&bio, outfit);
                // Probes on the hairline, in local head coordinates.
                let test = |p: Vec3| s.hat(s.r.head + p * s.r.head_scale);
                assert!(
                    test(vec3(0., 0.030, -0.079)) < 0.,
                    "{hat:?} rides high at the back"
                );
                assert!(
                    test(vec3(0., 0.053, 0.064)) < 0.,
                    "{hat:?} tilts off the forehead"
                );
                assert!(test(vec3(0., 0.033, 0.080)) > 0., "{hat:?} over the eyes");
            }
        }
    }
    #[test]
    fn growing_up_changes_the_sculpture_without_a_jump_on_stage_boundaries() {
        let mut bio = Profile::new(&mut Dice(4237), 0);
        let look = bio.look.closet[0];
        for year in 1..=18 {
            let head = head_scale(&bio);
            let youth = build(&bio).young;
            let old = mark(&bio, &look);
            bio.age = year;
            assert_ne!(old, mark(&bio, &look));
            assert!((0.0..0.065).contains(&(head - head_scale(&bio))));
            assert!((0.0..0.1).contains(&(youth - build(&bio).young)));
        }
        assert_eq!(build(&bio).young, 0.);
    }

    #[test]
    fn garment_surfaces_have_consistent_winding() {
        // Test before cutting seams into separate panels. A reversed quad
        // disappears under backface culling and shows a pinhole of the room.
        for (seed, age, style) in [
            (4237, 2, Shirt::Hoodie),
            (27994, 11, Shirt::Button),
            (67589, 27, Shirt::Tee),
        ] {
            let bio = Profile::new(&mut Dice(seed), age);
            let mut clothes = bio.look.closet[bio.look.wearing as usize];
            clothes.top = style;
            let s = shape(&bio, clothes).hang();
            let x = s.r.wrist[1].x + 0.08;
            for cell in [0.007, 0.007 * 2.1] {
                let shell = trace(
                    &|p| s.top(p),
                    vec3(-x, 0.78, -0.22),
                    vec3(x, 1.54, 0.26),
                    cell,
                );
                let mut winding = HashMap::<_, i32>::new();
                for &[a, b, c] in shell.indices.as_chunks::<3>().0 {
                    for (i, j) in [(a, b), (b, c), (c, a)] {
                        *winding.entry((i.min(j), i.max(j))).or_default() +=
                            if i < j { 1 } else { -1 };
                    }
                }
                let gaps = winding.values().filter(|w| **w != 0).count();
                assert_eq!(gaps, 0, "{style:?} {age} at {cell} m");
            }
        }
    }

    #[test]
    fn weave_is_continuous_at_the_side_and_behind_the_elbow() {
        for width in [0, 50, 100] {
            let mut bio = Profile::new(&mut Dice(799), 33);
            bio.look.build = width;
            let mut shirt = bio.look.closet[0];
            shirt.top = Shirt::Hoodie;
            let s = shape(&bio, shirt).hang();
            for i in [0, 1] {
                let x = 0.135 * rig::side(i);
                for y in [0.98, 1.125, 1.233, 1.305, 1.35] {
                    let at = vec3(x, y, drape::AXIS);
                    let shift = Vec3::Z * 0.00025;
                    assert!(
                        s.weave(at + shift, false)
                            .distance(s.weave(at - shift, false))
                            < 0.002
                    );
                }
                let e = s.r.elbow[i];
                let dir = (e - s.r.shoulder[i]).normalize();
                let around = Vec3::Z.cross(dir).normalize();
                let front = dir.cross(around);
                let point = |k: f32| e - dir * 0.08 + 0.047 * (front * k.cos() + around * k.sin());
                for step in 1..=180 {
                    let t = std::f32::consts::TAU * (step as f32) / 180.;
                    assert!(
                        s.weave(point(t), true)
                            .distance(s.weave(point(t - 0.035), true))
                            < 0.004
                    );
                }
            }
        }
    }
    #[test]
    fn long_hair_stays_out_of_the_neckline() {
        for (seed, age) in [(20075, 6), (99265, 52), (41, 28), (24, 3)] {
            let mut bio = Profile::new(&mut Dice(seed), age);
            bio.look.hair = Hair::Long;
            bio.look.beard = FacialHair::None;
            for top in [Shirt::Hoodie, Shirt::Blazer] {
                let mut clothes = bio.look.closet[0];
                clothes.hat = Hat::None;
                clothes.top = top;
                let s = shape(&bio, clothes).hang();
                let mut m = Mesh::default();
                hair::style(&s, &mut m, true);
                let mut locks = [0; 2];
                for v in &m.points {
                    let p = Vec3::from(v.at);
                    if p.z > 0. && p.y < 1.445 {
                        assert!(
                            p.x.abs() > 0.049,
                            "Hair crosses collar on {age} {top:?} at {p:?}"
                        );
                        locks[usize::from(p.x > 0.)] += 1;
                    }
                }
                assert!(locks.into_iter().all(|n| n > 10));
            }
        }
    }
    #[test]
    fn boot_cuffs_cover_the_calf_and_follow_the_same_bones() {
        for width in [0, 50, 100] {
            let mut bio = Profile::new(&mut Dice(314), 33);
            bio.look.build = width;
            bio.look.hips = width;
            let mut outfit = bio.look.closet[0];
            outfit.bottom = Bottom::Shorts;
            outfit.shoes = Shoe::Boot;
            let fit = shape(&bio, outfit);
            for (i, ankle) in fit.r.ankle.iter().enumerate() {
                for mm in (110..=232).step_by(4) {
                    let centre = ankle.with_y(mm as f32 * 0.001);
                    for d in 0..24 {
                        let (x, z) = (d as f32 * std::f32::consts::TAU / 24.).sin_cos();
                        let dir = vec3(x, 0., z);
                        let (mut lo, mut hi) = (0., 0.077);
                        for _ in 0..12 {
                            let m = (lo + hi) * 0.5;
                            if fit.skin(centre + m * dir) < 0. {
                                lo = m;
                            } else {
                                hi = m;
                            }
                        }
                        let p = centre + lo * dir;
                        assert!(fit.shoe(p) < -0.0035, "leg through boot at {p:?}");
                        let a = fit.grip(p, Follows::Body);
                        let b = fit.grip(p, Follows::Foot(i));
                        assert_eq!(
                            (a.bones, a.weights),
                            (b.bones, b.weights),
                            "boot flexes away from shin at {p:?}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn identity_survives_recolouring_but_ages_across_adulthood() {
        let mut bio = Profile::new(&mut Dice(7989), 27);
        let outfit = bio.look.closet[0];
        let young = mark(&bio, &outfit);
        bio.look.skin = crate::life::people::SKIN[3];
        assert_eq!(mark(&bio, &outfit), young);
        let mut age = build(&bio).aged;
        for n in 28..=90 {
            bio.age = n;
            let next = build(&bio).aged;
            assert!(next >= age && next - age < 0.04);
            if next > age {
                assert_ne!(mark(&bio, &outfit), young);
            }
            age = next;
        }
        assert_eq!(age, 1.);
    }
    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "Comb every hairstyle on the full set of faces in release builds"
    )]
    fn hairstyles_leave_both_pupils_visible() {
        let mut clashes = vec![];
        for &haircut in Hair::ALL {
            for (seed, years, width) in [(1, 3, 0), (2, 9, 40), (3, 26, 100), (4, 80, 50)] {
                let mut bio = Profile::new(&mut Dice(seed), years);
                bio.look.hair = haircut;
                bio.look.eye_gap = width;
                bio.look.beard = FacialHair::None;
                let mut top = bio.look.closet[0];
                top.hat = Hat::None;
                let s = shape(&bio, top).hang();
                for fine in [true, false] {
                    let mut hair = Mesh::default();
                    hair::style(&s, &mut hair, fine);
                    // Centre of an iris at rest, checked in the camera's
                    // front view. Count any triangle vertex within 5 mm.
                    let nearest = hair
                        .points
                        .iter()
                        .map(|p| s.r.face(Vec3::from(p.at)))
                        .filter(|q| q.z > s.h.eye.z + s.h.ball)
                        .map(|q| (q.x.abs() - s.h.eye.x).hypot(q.y - s.h.eye.y))
                        .fold(f32::INFINITY, f32::min);
                    if nearest < 0.005 {
                        clashes.push((haircut, years, fine, nearest));
                    }
                }
            }
        }
        assert!(clashes.is_empty(), "Hair in eye {clashes:?}");
    }
    #[test]
    #[ignore = "timing"]
    fn sculpting_time() {
        for i in 0..8 {
            let b = &Profile::new(&mut Dice(i), 12 + i as u8 * 7);
            let t = std::time::Instant::now();
            sculpture(b, &b.look.closet[0]);
            eprintln!("{:.1} ms", t.elapsed().as_secs_f32() * 1000.);
        }
    }
    #[test]
    fn a_long_drag_cannot_queue_obsolete_meshes() {
        let mut shelf = Shelf::default();
        for sample in 0..2000 {
            let _ = shelf.reserve(sample, 6);
        }
        assert_eq!(shelf.pending.len(), 6);
        shelf.pending.remove(&0);
        assert!(!shelf.reserve(2, 6));
        assert!(shelf.reserve(2001, 6));
    }
    #[test]
    fn a_new_look_is_made_away_from_the_frame() {
        let bio = Profile::new(&mut Dice(8127), 41);
        let look = &bio.look.closet[1];
        let start = std::time::Instant::now();
        assert!(begin(&bio, look).is_none());
        let id = mark(&bio, look);
        assert!(begin(&bio, look).is_some() || SHELF.lock().unwrap().pending.contains(&id));
        while begin(&bio, look).is_none() {
            assert!(start.elapsed().as_secs() < 60);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(!SHELF.lock().unwrap().pending.contains(&id));
    }
    #[test]
    #[cfg_attr(
        debug_assertions,
        ignore = "Run the full geometry sweep in release builds"
    )]
    fn detailed_outfit_budget() {
        let mut max = 0;
        for &style in Hair::ALL {
            let mut b = Profile::new(&mut Dice(11086), 43);
            b.look.hair = style;
            b.look.beard = FacialHair::Beard;
            b.look.closet[0].hat = Hat::None;
            b.look.closet[0].top = Shirt::Blazer;
            let s = sculpture(&b, &b.look.closet[0]);
            eprintln!(
                "{style:?}: {} near {} far",
                s.near.points.len(),
                s.far.points.len()
            );
            max = max.max(s.near.points.len());
        }
        assert!(max < 150_000, "detailed resident {max}");
    }
    #[test]
    fn beard_density_follows_the_face_and_leaves_the_lips_clear() {
        let mut b = Profile::new(&mut Dice(11086), 56);
        for style in [
            FacialHair::Beard,
            FacialHair::Mustache,
            FacialHair::Goatee,
            FacialHair::None,
        ] {
            b.look.beard = style;
            let top = b.look.closet[0];
            let shape = shape(&b, top);
            let lips = shape.h.mouth;
            let sculpture = sculpture(&b, &top);
            for mesh in [&sculpture.near, &sculpture.far] {
                let mut chin = 0;
                let mut above = 0;
                for p in &mesh.points {
                    if p.paint[3] != SKIN || p.uv[0] >= 0 {
                        continue;
                    }
                    let q = shape.r.face(Vec3::from(p.at));
                    let x = q.x.abs();
                    assert!(q.y < -0.022 && q.y > -0.14 && q.z > -0.005);
                    let (high, low) = lips.edges(q.x);
                    assert!(
                        x > lips.half * 0.94 || q.y <= low || q.y >= high,
                        "beard pigment on lips {q:?}"
                    );
                    if p.uv[0] < -5000 {
                        if q.y < lips.y - 0.009 {
                            chin += 1;
                        } else if q.y > lips.y {
                            above += 1;
                        }
                    }
                }
                assert_eq!(above > 0, style != FacialHair::None);
                assert_eq!(
                    chin > 0,
                    matches!(style, FacialHair::Beard | FacialHair::Goatee)
                );
            }
        }
    }
    #[test]
    fn scalp_paint_stops_before_the_front_of_the_ear() {
        for mm in -26..12 {
            for z in -28..=3 {
                let q = vec3(0.074, mm as f32 * 0.001, z as f32 * 0.001);
                assert!(hair::scalp(q) <= 0., "hair growing out of {q:?}");
            }
        }
    }
    #[test]
    fn a_sculpture_is_closed_and_firmly_held_by_its_bones() {
        for (seed, age) in [(3, 34), (11, 8), (24, 70), (5, 3)] {
            let bio = Profile::new(&mut Dice(seed), age);
            let s = sculpture(&bio, &bio.look.closet[0]);
            for m in [&s.near, &s.far] {
                assert!(
                    m.points.len() > 6_000 && m.points.len() < 150_000,
                    "{} points for {seed}, {age} with {:?}",
                    m.points.len(),
                    bio.look.hair
                );
                assert_eq!(m.indices.len() % 3, 0);
                assert!(m.indices.iter().all(|&i| (i as usize) < m.points.len()));
                for p in &m.points {
                    assert!(
                        p.at.iter().all(|v| v.is_finite() && v.abs() < 2.2),
                        "Bad point {:?} on {seed} {age} {:?} material {}",
                        p.at,
                        bio.look.hair,
                        p.paint[3]
                    );
                    assert_eq!(p.weights.iter().map(|&w| w as u32).sum::<u32>(), 255);
                    assert!(p.bones.iter().all(|&b| (b as usize) < BONES));
                }
            }
            assert!(s.far.points.len() * 3 < s.near.points.len());
            assert!(Arc::ptr_eq(&s, &sculpture(&bio, &bio.look.closet[0])));
        }
    }
    #[test]
    fn raising_an_arm_does_not_pull_the_jacket_with_it() {
        use super::super::citizen::Pose;
        // A loose chevron jacket, a polo and a pinstriped blazer. The old
        // drape and full axial twist stretched single 9 mm edges by 104 mm.
        for (seed, age) in [(59670, 23), (67589, 27), (43832, 17)] {
            let p = Profile::new(&mut Dice(seed), age);
            let m = sculpture(&p, &p.look.closet[0]);
            let mesh = &m.near;
            for manner in [0, 1, 3] {
                let j = Stance::new(
                    &p,
                    &rest(&p),
                    Pose {
                        manner,
                        beat: 10.,
                        ..Default::default()
                    },
                )
                .joints;
                let at = |v: &Point| Vec3::from(v.at);
                let posed = |v: &Point| Joint::blend(&j, v.bones, v.weights).at(at(v));
                let uv = |v: &Point| vec2(v.uv[0] as f32, v.uv[1] as f32) / 16000.;
                let (mut stretch, mut print) = (0f32, 0f32);
                for t in mesh.indices.as_chunks::<3>().0 {
                    for n in 0..3 {
                        let a = &mesh.points[t[n] as usize];
                        let b = &mesh.points[t[(n + 1) % 3] as usize];
                        if a.paint[3] != TOP
                            || at(a).x.abs() < 0.11
                            || !(1.1..1.4).contains(&at(a).y)
                        {
                            continue;
                        }
                        stretch = stretch.max(posed(a).distance(posed(b)) - at(a).distance(at(b)));
                        print = print.max(uv(a).distance(uv(b)));
                    }
                }
                eprintln!(
                    "Shirt {seed}, stance {manner}: edge stretch {stretch:.4} weave {print:.4}"
                );
                assert!(
                    stretch < 0.02 && print < 0.085,
                    "Distorted sleeve on {seed} pose {manner}"
                );
            }
        }
    }
}

#[cfg(test)]
mod hand_contact {
    use super::super::citizen::Pose;
    use super::*;
    // Compare the centreline of each bent digit to the shirt, accounting
    // for the motion of the trunk with an inverse skinning step.
    #[test]
    fn fingers_stay_outside_the_waist() {
        let mut low = 1f32;
        let mut worst = (0, 0, 0, 0, 0, 0);
        let mut penetration = [1f32; 6];
        let mut largest = 0f32;
        for (seed, age) in [
            (12156, 9),
            (27994, 16),
            (59670, 21),
            (75508, 31),
            (67589, 35),
            (99389, 79),
        ] {
            for (shoulders, body, hip) in [(87, 17, 20), (15, 80, 90), (50, 50, 50)] {
                let mut bio = Profile::new(&mut Dice(seed), age);
                (bio.look.breadth, bio.look.build, bio.look.hips) = (shoulders, body, hip);
                let model = shape(&bio, bio.look.closet[0]).hang();
                let r = Stance::fit(model.r, |v| model.trunk(v));
                for step in 0..260 {
                    let beat = step as f32 * 1.08;
                    let habit = (beat * 0.021) as usize;
                    let pose = Pose {
                        beat,
                        ..Pose::default()
                    };
                    let j = Stance::new(&bio, &r, pose).joints;
                    for i in 0..2 {
                        let frame = r.palm(i);
                        let mut contact = 1f32;
                        for (n, (start, mid, tip)) in Rest::fingers()
                            .chain(Some((Rest::THUMB[0], Rest::THUMB[1], Rest::THUMB[2])))
                            .enumerate()
                        {
                            let digit = rig::finger(i, n);
                            for (k, v) in [(digit, start), (digit, mid), (digit + 1, tip)] {
                                let pt = j[k].at(r.wrist[i] + frame * v);
                                if !(0.86..1.32).contains(&pt.y) {
                                    continue;
                                }
                                let mut q = pt;
                                for _ in 0..2 {
                                    let g = rig::grip(&r, q, rig::Follows::Body, 0.);
                                    let transform = Joint::blend(&j, g.bones, g.weights);
                                    q = transform.turn.conjugate() * (pt - transform.shift);
                                }
                                let d = model.trunk(q);
                                contact = contact.min(d);
                                penetration[habit] = penetration[habit].min(d);
                                if d < low {
                                    low = d;
                                    worst = (age, body, step, i, n, k)
                                }
                            }
                        }
                        if (habit == 1 || (habit == 3 && i == 0))
                            && (0.1..0.9).contains(&(beat * 0.021).fract())
                        {
                            largest = largest.max(contact);
                        }
                    }
                }
            }
        }
        eprintln!("Largest rest gap {largest:.4}");
        eprintln!("Hip gap {low:0.4} at {worst:?}, contact {penetration:?}");
        // Tapered pads are about 8 mm in radius. Allow small contact
        // with the fabric while keeping the centre of every digit out.
        assert!(low > 0.003 && largest < 0.019);
    }
}
