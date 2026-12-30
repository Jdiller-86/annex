//! People as continuous sculptures. Each look is modelled once as smooth
//! volumes, meshed, and then bent by a skeleton on the graphics card. The
//! wardrobe pictures bend the same mesh on the processor.
mod field;
pub mod rig;
mod shape;
use super::citizen::Stance;
use crate::life::people::*;
use bytemuck::{Pod, Zeroable};
use field::{Field, trace};
use glam::{Vec3, vec3};
use rayon::{ThreadPool, ThreadPoolBuilder};
pub use rig::{BONES, Joint, Rest};
use rig::{Follows, grip};
pub use shape::Build;
use shape::{EYE, Shape};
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

/// One corner of the sculpture, in the resting pose.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Point {
    pub at: [f32; 3],
    /// The last component is how open the spot is to the light around it.
    pub normal: [i16; 4],
    pub paint: [u8; 4],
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
}

/// Everything painted on rather than modelled. Shared with room.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Tone {
    pub skin: [f32; 4],   // stubble
    pub lip: [f32; 4],    // blush
    pub brow: [f32; 4],   // weight
    pub iris: [f32; 4],   // how far the lids are closed
    pub eye: [f32; 4],    // place and radius in the face
    pub head: [f32; 4],   // origin and inverse scale
    pub mouth: [f32; 4],  // fullness, freckles, how far it is open, age
    pub top: [f32; 4],    // second colour and print
    pub bottom: [f32; 4], // second colour and print
    pub cut: [f32; 4],    // hem of the top, front closure, hair kind, gaze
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
        let at = Vec3::from(p.at);
        let n = vec3(p.normal[0] as f32, p.normal[1] as f32, p.normal[2] as f32);
        let mut out = (Vec3::ZERO, Vec3::ZERO);
        for (&b, &w) in p.bones.iter().zip(&p.weights) {
            if w > 0 {
                let (j, w) = (&self.joints[b as usize], w as f32 / 255.);
                out.0 += j.at(at) * w;
                out.1 += j.turn * n * w;
            }
        }
        (
            out.0 * self.scale,
            (out.1 / self.scale).normalize_or(Vec3::Y),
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
/// Prints are chosen by the garment and its colours, so an outfit keeps its
/// cloth from one day to the next.
fn prints(o: &Outfit) -> (f32, f32) {
    let seed = o.main.iter().chain(&o.accent).fold(7u32, |h, &c| {
        h.wrapping_mul(31).wrapping_add(u32::from(c) >> 2)
    });
    let pick = |list: &[u8]| list[(seed >> 3) as usize % list.len()] as f32;
    let top = match o.top {
        Shirt::Stripe => 1.,
        Shirt::Button => pick(&[2, 3, 3, 0]),
        Shirt::Dress => pick(&[5, 4, 5, 3]),
        Shirt::Tee => pick(&[0, 0, 4, 1, 8]),
        Shirt::Polo => pick(&[0, 1, 0]),
        Shirt::Knit => pick(&[7, 9, 7]),
        Shirt::Sweater => 7.,
        Shirt::Blazer => pick(&[0, 2, 10]),
        Shirt::Coat => pick(&[10, 0]),
        Shirt::Hoodie => 0.,
        Shirt::Overalls => pick(&[1, 0, 3]),
    };
    let bottom = match o.bottom {
        Bottom::Jeans => 6.,
        Bottom::Skirt | Bottom::Long => pick(&[5, 3, 4, 0]),
        Bottom::Jog => 11.,
        _ => 0.,
    };
    (top, bottom)
}

fn offset(t: u8) -> f32 {
    (t as f32 / 100. - 0.5) * 2.
}
fn head_scale(bio: &Profile) -> f32 {
    match bio.stage() {
        Stage::Toddler => 1.42,
        Stage::Child => 1.24,
        Stage::Teen => 1.13,
        _ => 1.09,
    }
}
pub fn build(bio: &Profile) -> Build {
    let a = &bio.look;
    let young = match bio.stage() {
        Stage::Toddler => 1.,
        Stage::Child => 0.75,
        Stage::Teen => 0.25,
        _ => 0.,
    };
    let lean = offset(a.hips) - offset(a.breadth);
    Build {
        breadth: (1. + offset(a.breadth) * 0.13 + offset(a.build) * 0.05) * (1. - 0.07 * young),
        hips: (1. + offset(a.hips) * 0.12 + offset(a.build) * 0.07) * (1. - 0.05 * young),
        weight: 1. + offset(a.build) * 0.24,
        curve: field::smooth(-0.45, 0.5, lean) * (1. - young),
        jaw: offset(a.jaw),
        cheeks: offset(a.cheeks),
        nose: offset(a.nose),
        lips: offset(a.lips),
        eye_size: offset(a.eye_size),
        eye_gap: offset(a.eye_gap),
        young,
        aged: if bio.stage() == Stage::Elder { 1. } else { 0. },
    }
}
pub fn rest(bio: &Profile) -> Rest {
    let b = build(bio);
    Rest::new(0.389 * b.breadth, 0.32 * b.hips, head_scale(bio))
}
fn shape(bio: &Profile, look: Outfit) -> Shape {
    Shape {
        b: build(bio),
        r: rest(bio),
        look,
        hair: bio.look.hair,
        beard: if bio.stage().adult() {
            bio.look.beard
        } else {
            FacialHair::None
        },
    }
}

pub fn tone(bio: &Profile, look: &Outfit, stance: &Stance) -> Tone {
    let a = &bio.look;
    let s = shape(bio, *look);
    let (eye, r) = s.eye();
    let skin = unit(a.skin);
    let hair = unit(a.hair_tint);
    let (top, bottom) = prints(look);
    // A mouth is a warmer, deeper version of the skin around it.
    let lip = skin * vec3(0.86, 0.62, 0.60) * 0.55 + unit(a.lip) * 0.45;
    let stubble = match a.beard {
        _ if !bio.stage().adult() => 0.,
        FacialHair::Stubble => 0.55,
        FacialHair::Beard | FacialHair::Goatee => 0.35,
        _ => 0.,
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
    let kind = match a.hair {
        Hair::Curl | Hair::Coils | Hair::Twin => 1.,
        Hair::Fade | Hair::Bald => 2.,
        _ => 0.,
    };
    let main = unit(look.main);
    let cloth = if look.top == Shirt::Dress {
        main
    } else {
        unit(look.fabric)
    };
    Tone {
        skin: skin.extend(stubble).to_array(),
        lip: lip.extend(if a.blush { 1. } else { 0.25 }).to_array(),
        brow: (hair * 0.68)
            .extend(1. + 0.45 * offset(a.eyebrows))
            .to_array(),
        iris: unit(a.eye).extend(stance.closed).to_array(),
        eye: eye.extend(r).to_array(),
        head: s.r.head.extend(1. / s.r.head_scale).to_array(),
        mouth: [
            1. + 0.3 * offset(a.lips),
            f32::from(a.freckles),
            stance.open,
            s.b.aged,
        ],
        top: partner(main, unit(look.accent)).extend(top).to_array(),
        bottom: partner(cloth, unit(look.accent)).extend(bottom).to_array(),
        cut: [hem, closure, kind, stance.gaze],
    }
}

struct Layer<'a> {
    field: &'a Field<'a>,
    /// Surface under another garment, which nobody will ever see.
    cover: Option<&'a Field<'a>>,
    lo: Vec3,
    hi: Vec3,
    cell: f32,
    kind: u8,
    color: Vec3,
    /// Colour of the part below a height, as for the sole of a shoe.
    below: Option<(f32, Vec3)>,
    follows: Follows,
}
impl Mesh {
    fn add(&mut self, rest: &Rest, l: Layer<'_>, open: &Field<'_>) {
        use rayon::prelude::*;
        let s = trace(l.field, l.lo, l.hi, l.cell);
        let hidden: Vec<bool> = s
            .points
            .par_iter()
            .map(|&p| l.cover.is_some_and(|c| c(p) < -0.0035))
            .collect();
        // Skin under a sleeve or hair is neither shaded nor stored.
        let mut place = vec![u32::MAX; s.points.len()];
        let mut seen = Vec::with_capacity(s.points.len());
        let base = self.points.len() as u32;
        for t in s.indices.as_chunks::<3>().0 {
            if t.iter().all(|&i| hidden[i as usize]) {
                continue;
            }
            for &i in t {
                let slot = &mut place[i as usize];
                if *slot == u32::MAX {
                    *slot = base + seen.len() as u32;
                    seen.push(i as usize);
                }
                self.indices.push(*slot);
            }
        }
        let points: Vec<Point> = seen
            .par_iter()
            .map(|&i| {
                let (p, n) = (s.points[i], s.normals[i]);
                let mut light = 1.;
                for (d, k) in [(0.012, 0.32), (0.035, 0.3), (0.085, 0.26)] {
                    light -= k * (1. - (open(p + n * d) / d).clamp(0., 1.));
                }
                let color = match l.below {
                    Some((y, c)) if p.y < y => c,
                    _ => l.color,
                };
                let g = grip(rest, p, l.follows);
                let [r, gr, b] = (color * 255.).round().to_array().map(|v| v as u8);
                let [x, y, z] = (n * 32767.).round().to_array().map(|v| v as i16);
                Point {
                    at: p.to_array(),
                    normal: [x, y, z, (light.clamp(0.1, 1.) * 32767.) as i16],
                    paint: [r, gr, b, l.kind],
                    bones: g.bones,
                    weights: g.weights,
                }
            })
            .collect();
        self.points.extend(points);
    }
    fn eyes(&mut self, s: &Shape, rows: u32) {
        let (eye, r) = s.eye();
        for side in [-1., 1.] {
            let base = self.points.len() as u32;
            let center = s.r.head + vec3(eye.x * side, eye.y, eye.z) * s.r.head_scale;
            let cols = rows * 2;
            for j in 0..=rows {
                for i in 0..=cols {
                    // The pole looks forwards, where the iris is.
                    let (a, b) = (
                        j as f32 / rows as f32 * std::f32::consts::FRAC_PI_2 * 1.15,
                        i as f32 / cols as f32 * std::f32::consts::TAU,
                    );
                    let n = vec3(a.sin() * b.cos(), a.sin() * b.sin(), a.cos());
                    let [x, y, z] = (n * 32767.).to_array().map(|v| v as i16);
                    self.points.push(Point {
                        at: (center + n * r * s.r.head_scale).to_array(),
                        normal: [x, y, z, 30400],
                        paint: [255, 255, 255, EYES],
                        bones: [rig::HEAD as u8, 0, 0, 0],
                        weights: [255, 0, 0, 0],
                    });
                }
            }
            for j in 0..rows {
                for i in 0..cols {
                    let a = base + j * (cols + 1) + i;
                    let b = a + cols + 1;
                    self.indices.extend([a, b, b + 1, a, b + 1, a + 1]);
                }
            }
        }
    }
}

fn sculpt(bio: &Profile, look: Outfit, detail: f32) -> Mesh {
    let s = shape(bio, look);
    let mut m = Mesh::default();
    let skirt = s.skirted();
    let hatted = look.hat != Hat::None;
    let jacket = matches!(look.top, Shirt::Blazer | Shirt::Coat | Shirt::Sweater);
    let bald = s.hair == Hair::Bald;
    let skin = |p: Vec3| s.skin(p);
    let hand = |p: Vec3| s.hand(p);
    let hair = |p: Vec3| s.hair(p);
    let hat = |p: Vec3| s.hat(p);
    let top = |p: Vec3| s.top(p);
    let under = |p: Vec3| s.under(p);
    let trousers = |p: Vec3| s.trousers(p);
    let cloth = |p: Vec3| s.skirt(p);
    let shoe = |p: Vec3| s.shoe(p);
    let collar = |p: Vec3| s.collar(p);
    let band = |p: Vec3| s.band(p);
    let bib = |p: Vec3| s.bib(p);
    let beard = |p: Vec3| s.whiskers(p);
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
        if p.y > 1.2 {
            if !bald {
                d = d.min(hair(p));
            }
            if hatted {
                d = d.min(hat(p));
            }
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
        if p.y > 1.45 && !bald {
            d = d.min(hair(p));
        }
        d
    };
    let r = s.r;
    let a = &bio.look;
    let tint = unit(a.skin);
    let hs = r.head_scale;
    let reach = r.wrist[1].x + 0.08;
    let add = |m: &mut Mesh, l: Layer<'_>| m.add(&r, l, &outside);
    let layer = |field, lo, hi, cell, kind, color, follows| Layer {
        field,
        cover: None,
        lo,
        hi,
        cell: cell * detail,
        kind,
        color,
        below: None,
        follows,
    };
    // The face and neck are finer than the limbs. Both read the same shape,
    // so they overlap without a seam.
    let chin = r.head.y - 0.135 * hs;
    add(
        &mut m,
        Layer {
            cover: Some(&clothes),
            ..layer(
                &skin,
                vec3(-0.1 * hs, chin.min(1.475) - 0.03, -0.12 * hs),
                vec3(0.1 * hs, r.head.y + 0.135 * hs, r.head.z + 0.115 * hs),
                0.0027,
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
                &skin,
                vec3(-reach, 0.05, -0.2),
                vec3(reach, chin.min(1.475) + 0.004, 0.24),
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
                0.0036,
                SKIN,
                tint,
                Follows::Hand(i),
            ),
        );
    }
    let main = unit(look.main);
    let fabric = unit(look.fabric);
    let accent = unit(look.accent);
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
                    partner(main, accent).lerp(Vec3::splat(0.93), 0.45),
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
            if jacket { 0.0082 } else { 0.0064 },
            TOP,
            main,
            Follows::Body,
        ),
    );
    if s.collared() {
        let jacket = matches!(look.top, Shirt::Blazer | Shirt::Coat);
        add(
            &mut m,
            layer(
                &collar,
                vec3(-0.13, 1.4, -0.12),
                vec3(0.13, 1.53, 0.12),
                0.0026,
                TOP,
                if jacket {
                    main
                } else {
                    main.lerp(Vec3::ONE, 0.07)
                },
                Follows::Body,
            ),
        );
    }
    if s.banded() {
        let (color, kind) = if look.top == Shirt::Stripe {
            (partner(main, accent), PLAIN)
        } else {
            (main * 0.93, PLAIN)
        };
        add(
            &mut m,
            layer(
                &band,
                vec3(-0.12, 1.36, -0.12),
                vec3(0.12, 1.53, 0.15),
                0.0034,
                kind,
                color,
                Follows::Body,
            ),
        );
    }
    if look.top == Shirt::Overalls {
        add(
            &mut m,
            layer(
                &bib,
                vec3(-0.21, 0.95, -0.2),
                vec3(0.21, 1.5, 0.24),
                0.0048,
                BOTTOM,
                fabric,
                Follows::Body,
            ),
        );
    }
    if skirt {
        let (waist, hem) = s.skirt_span();
        let (kind, color) = if s.dress() {
            (TOP, main)
        } else {
            (BOTTOM, fabric)
        };
        add(
            &mut m,
            layer(
                &cloth,
                vec3(-0.34, hem - 0.02, -0.32),
                vec3(0.34, waist + 0.02, 0.32),
                0.009,
                kind,
                color,
                s.follows_skirt(),
            ),
        );
    } else {
        add(
            &mut m,
            Layer {
                cover: Some(&top),
                ..layer(
                    &trousers,
                    vec3(-0.27, 0.02, -0.22),
                    vec3(0.27, 1.02, 0.22),
                    0.0085,
                    BOTTOM,
                    fabric,
                    Follows::Body,
                )
            },
        );
    }
    let leather = unit(look.footwear);
    let sole = if matches!(look.shoes, Shoe::Sneaker | Shoe::Trainer) {
        Vec3::splat(0.92)
    } else {
        leather * 0.45
    };
    for (i, f) in r.ankle.into_iter().enumerate() {
        add(
            &mut m,
            Layer {
                below: Some((0.0235, sole)),
                ..layer(
                    &shoe,
                    vec3(f.x - 0.1, -0.006, f.z - 0.12),
                    vec3(f.x + 0.1, 0.25, f.z + 0.22),
                    0.0046,
                    LEATHER,
                    leather,
                    Follows::Foot(i),
                )
            },
        );
    }
    let shade = unit(a.hair_tint);
    if !bald {
        let long = matches!(s.hair, Hair::Long | Hair::Braid | Hair::Pony | Hair::Locks);
        let low = if long { -0.3 } else { -0.13 };
        add(
            &mut m,
            layer(
                &hair,
                r.head + vec3(-0.135, low, -0.245) * hs,
                r.head + vec3(0.135, 0.18, 0.125) * hs,
                if long { 0.0048 } else { 0.004 },
                HAIR,
                shade,
                Follows::Hair,
            ),
        );
    }
    if matches!(
        s.beard,
        FacialHair::Mustache | FacialHair::Goatee | FacialHair::Beard
    ) {
        add(
            &mut m,
            layer(
                &beard,
                r.head + vec3(-0.09, -0.14, -0.03) * hs,
                r.head + vec3(0.09, -0.02, 0.115) * hs,
                0.0027,
                HAIR,
                shade * 0.9,
                Follows::Face,
            ),
        );
    }
    if hatted {
        add(
            &mut m,
            layer(
                &hat,
                r.head + vec3(-0.2, 0., -0.215) * hs,
                r.head + vec3(0.2, 0.19, 0.2) * hs,
                0.0044,
                PLAIN,
                accent,
                Follows::Head,
            ),
        );
    }
    m.eyes(&s, if detail > 1.5 { 6 } else { 12 });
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
    [
        a.skin,
        a.hair_tint,
        look.main,
        look.fabric,
        look.footwear,
        look.accent,
    ]
    .hash(&mut h);
    [a.hair as u8, a.beard as u8, bio.stage() as u8].hash(&mut h);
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
        if self.made.len() >= 28 {
            let mut turns: Vec<u64> = self.made.values().map(|v| v.1).collect();
            turns.sort_unstable();
            let old = turns[turns.len() / 2];
            self.made.retain(|_, v| v.1 > old);
        }
        self.made.insert(made.id, (made, self.turn));
    }
}

/// The sculpture of this person in this outfit. Made once and kept.
pub fn sculpture(bio: &Profile, look: &Outfit) -> Arc<Sculpture> {
    let id = mark(bio, look);
    if let Some(s) = SHELF.lock().unwrap().find(id) {
        return s;
    }
    let (near, far) = rayon::join(|| sculpt(bio, *look, 1.), || sculpt(bio, *look, 2.1));
    let made = Arc::new(Sculpture { id, near, far });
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
    if found.is_none() && shelf.pending.insert(id) {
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
/// Distance to the edge of the open eye, from outside, in face metres.
fn almond(x: f32, y: f32, r: f32, young: f32) -> (f32, f32) {
    let k = r / EYE;
    let (lift, round, tall) = (
        0.0016 * (x / r),
        0.0205 * k,
        0.0066 * k * (1. + 0.12 * young),
    );
    let up = (x * x + (y - lift + round - tall * 1.12).powi(2)).sqrt() - round;
    let low = (x * x + (y - lift - round + tall * 0.8).powi(2)).sqrt() - round;
    (up, low)
}
/// The painted layer for the wardrobe pictures. room.wgsl has its twin.
pub fn paint(kind: u8, base: Vec3, at: Vec3, tone: &Tone) -> Vec3 {
    let q = (at - Vec3::from_slice(&tone.head)) * tone.head[3];
    match kind {
        SKIN => face_paint(base, q, tone),
        EYES => eye_paint(q, tone),
        HAIR => hair_paint(base, q, tone.cut[2]),
        TOP => cloth_paint(base, at, tone.top, true, tone),
        BOTTOM => cloth_paint(base, at, tone.bottom, false, tone),
        _ => base,
    }
}
fn face_paint(base: Vec3, q: Vec3, t: &Tone) -> Vec3 {
    let mut c = base;
    if q.y < -0.15 || q.length_squared() > 0.03 {
        return c;
    }
    let x = q.x.abs();
    let front = step(0.0, 0.045, q.z);
    let spot = |cx: f32, cy: f32, rx: f32, ry: f32| {
        (-((x - cx) / rx).powi(2) - ((q.y - cy) / ry).powi(2)).exp()
    };
    let rose = spot(0.045, -0.027, 0.02, 0.016) * (0.22 + 0.5 * t.lip[3])
        + 0.3 * spot(0., -0.034, 0.012, 0.01);
    c *= Vec3::ONE.lerp(vec3(1.05, 0.82, 0.79), rose * front);
    if t.mouth[1] > 0. {
        let (a, b) = (q.x * 380., q.y * 380. + 0.5 * (q.x * 380.).floor());
        let off = (a - a.floor() - 0.5).hypot(b - b.floor() - 0.5);
        let dot = step(0.74, 0.86, speck(a.floor(), b.floor()))
            * step(0.48, 0.2, off)
            * spot(0.034, -0.02, 0.028, 0.014);
        c *= Vec3::ONE.lerp(vec3(0.72, 0.58, 0.5), dot * front);
    }
    if t.skin[3] > 0. {
        let low = step(-0.03, -0.06, q.y + 0.25 * (0.05 - q.z).max(0.)) * step(-0.02, 0.03, q.z);
        let lip = spot(0., -0.0625, 0.026, 0.011);
        let grain = 0.75 + 0.5 * speck((q.x * 1500.).floor(), (q.y * 1500.).floor());
        c = c.lerp(
            Vec3::from_slice(&t.brow),
            t.skin[3] * low * (1. - lip) * grain * 0.75,
        );
    }
    if t.cut[2] > 1.5 {
        let scalp = step(0.0, 0.03, (q - vec3(0., -0.03, 0.105)).length() - 0.105)
            * step(-0.055, -0.02, q.y);
        c = c.lerp(Vec3::from_slice(&t.brow) * 1.2, scalp * 0.5);
    }
    if q.z < 0.03 {
        return c;
    }
    // Lids: a crease, lashes above and a thin line below.
    let (ex, ey, r) = (x - t.eye[0], q.y - t.eye[1], t.eye[3]);
    let (up, low) = almond(ex, ey, r, 0.);
    let near = step(0.026, 0.02, ex.hypot(ey));
    let edge = up.max(low);
    let above = step(-0.001, 0.001, ey);
    c *= 1. - near * above * 0.16 * (-((up - 0.0048) / 0.0016).powi(2)).exp();
    c *= Vec3::ONE.lerp(
        vec3(0.86, 0.76, 0.74),
        near * above * step(0.0085, 0.001, up) * 0.55,
    );
    let lash = near * step(0.0019, 0.0009, edge);
    c = c.lerp(vec3(0.1, 0.07, 0.06), lash * (0.3 + 0.62 * above));
    // Brows, thick by the nose and fine at the temple.
    let along = (x - 0.0125) / 0.041;
    let arch = 0.0282 + 0.0042 * (along.clamp(0., 1.) * 2.5).sin() - 0.002 * along;
    let thick = 0.0027 * t.brow[3] * (1.05 - 0.75 * along.clamp(0., 1.));
    let brow = step(1.25, 0.55, (q.y - arch).abs() / thick)
        * step(-0.06, 0.05, along)
        * step(1.04, 0.86, along);
    let hairs = 0.72 + 0.28 * ((x * 2300. + q.y * 1500.).sin() * 0.5 + 0.5);
    c = c.lerp(Vec3::from_slice(&t.brow), brow * 0.8 * hairs);
    // Nostrils and lips.
    c *= 1. - 0.62 * spot(0.0062, -0.0452, 0.0033, 0.0021) * step(0.07, 0.085, q.z);
    let u = (x / 0.0245).min(1.);
    let rest = -0.0628 + 0.0012 * u * u;
    let bow = 1. - 0.22 * (-(x / 0.0045).powi(2)).exp();
    let hi = rest + 0.0082 * t.mouth[0] * (1. - u * u) * bow;
    let lo = rest - 0.0098 * t.mouth[0] * (1. - u * u).powf(0.75);
    let lips = step(-0.0008, 0.0006, hi - q.y)
        * step(-0.0009, 0.0006, q.y - lo)
        * step(1., 0.93, u)
        * step(0.045, 0.06, q.z);
    let lip = Vec3::from_slice(&t.lip) * if q.y > rest { 0.9 } else { 1.05 };
    c = c.lerp(lip, lips * 0.85);
    let gap = step(0.0016, 0.0009, (q.y - rest).abs()) * step(1., 0.9, u) * step(0.045, 0.06, q.z);
    let inner = if t.mouth[2] > 0.2 && q.y > rest - 0.0001 {
        vec3(0.9, 0.87, 0.82)
    } else {
        vec3(0.27, 0.1, 0.1)
    };
    c.lerp(inner, gap * (0.6 + 0.4 * t.mouth[2].min(1.)))
}
fn eye_paint(q: Vec3, t: &Tone) -> Vec3 {
    let side = q.x.signum();
    let n = vec3(q.x - t.eye[0] * side, q.y - t.eye[1], q.z - t.eye[2]) / t.eye[3];
    let lid = 0.75 - 1.35 * t.iris[3];
    if t.iris[3] > 0.05 && n.y > lid {
        let lash = step(0.12, 0.04, n.y - lid);
        return (Vec3::from_slice(&t.skin) * 0.9).lerp(vec3(0.1, 0.07, 0.06), lash);
    }
    let look = vec3(n.x - t.cut[3], n.y - 0.05, 0.);
    let d = look.length();
    let iris = Vec3::from_slice(&t.iris);
    let mut c = vec3(0.88, 0.865, 0.84) * (1. - 0.32 * step(0.15, 0.6, n.y));
    let rays = 0.9 + 0.2 * (look.y.atan2(look.x) * 22.).sin();
    let color = (iris * 0.72).lerp(iris * 1.55 + 0.06, step(0.45, 0.2, d)) * rays;
    c = c.lerp(color, step(0.565, 0.53, d));
    c = c.lerp(iris * 0.22, step(0.565, 0.545, d) * step(0.45, 0.53, d));
    c = c.lerp(Vec3::splat(0.03), step(0.27, 0.235, d));
    let glint = vec3(look.x + 0.17, look.y - 0.2, 0.).length();
    c.lerp(Vec3::ONE, step(0.12, 0.08, glint))
}
fn hair_paint(base: Vec3, q: Vec3, kind: f32) -> Vec3 {
    if kind > 0.5 {
        let f = 330.;
        let q = q + vec3((q.y * 130.).sin(), (q.z * 150.).sin(), (q.x * 140.).sin()) * 0.0035;
        let v = (q.x * f).sin() * (q.y * f + 1.).cos() + (q.y * f).sin() * (q.z * f + 2.).cos();
        return base * (0.86 + 0.16 * v);
    }
    let turn = q.x.atan2(q.z + 0.02);
    let fine = (turn * 71. + 6. * (turn * 13.).sin() + q.y * 24.).sin();
    let wide = (turn * 27. + 3. * (q.y * 21.).sin()).sin();
    base * (0.9 + 0.13 * fine + 0.14 * wide) * (0.86 + 0.2 * step(-0.12, 0.12, q.y))
}
fn cloth_paint(base: Vec3, at: Vec3, second: [f32; 4], top: bool, t: &Tone) -> Vec3 {
    let x = at.x.abs();
    let arm = top && x > 0.2;
    // Wrapped around the body, so a print is not stretched at the sides.
    let u = if arm {
        // Around the sleeve.
        (x - 0.162 - (1.378 - at.y) * 0.42).atan2(at.z + 0.012 - 0.12 * (1.12 - at.y).max(0.))
            * 0.055
    } else {
        at.x.atan2(at.z) * 0.135
    };
    let v = at.y;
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
            // Denim: twill, worn thighs and knees, and orange stitching.
            c *= 0.94 + 0.09 * ((u + v) * 1900.).sin();
            let worn = step(0.02, 0.09, at.z)
                * (step(0.9, 0.72, v) * 0.55 + (-((v - 0.48) / 0.08).powi(2)).exp() * 0.35);
            c = c.lerp(
                c * 1.25 + 0.13,
                worn * (0.7 + 0.3 * (v * 60. + u * 90.).sin()),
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
    // The way it was cut and sewn: hems, side seams and a front.
    if top {
        let stitch = |d: f32| 1. - 0.24 * step(0.0022, 0.0008, d.abs());
        c *= stitch(v - t.cut[0] - 0.02);
        if t.cut[1] > 0.5 && at.z > 0. && x < 0.02 && !arm {
            let low = if t.cut[1] > 1.5 && t.cut[1] < 2.5 {
                1.3
            } else {
                0.
            };
            if v > low && t.cut[1] < 2.5 {
                c *= stitch(x - 0.0135);
                let b = (wrap(v / 0.075) * 0.075).hypot(at.x);
                c = c.lerp(vec3(0.93, 0.9, 0.84), step(0.0056, 0.0046, b));
            }
        }
    } else {
        let seam = step(0.0024, 0.001, (at.z - 0.002).abs()) * step(0.1, 0.12, x);
        c *= 1. - 0.25 * seam;
        c *= 1. - 0.22 * step(0.0024, 0.001, (v - 0.965).abs());
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn a_sculpture_is_closed_and_firmly_held_by_its_bones() {
        for (seed, age) in [(3, 34), (11, 8), (24, 70), (5, 3)] {
            let bio = Profile::new(&mut Dice(seed), age);
            let s = sculpture(&bio, &bio.look.closet[0]);
            for m in [&s.near, &s.far] {
                assert!(
                    m.points.len() > 6_000 && m.points.len() < 150_000,
                    "{}",
                    m.points.len()
                );
                assert_eq!(m.indices.len() % 3, 0);
                assert!(m.indices.iter().all(|&i| (i as usize) < m.points.len()));
                for p in &m.points {
                    assert!(p.at.iter().all(|v| v.is_finite() && v.abs() < 2.2));
                    assert_eq!(p.weights.iter().map(|&w| w as u32).sum::<u32>(), 255);
                    assert!(p.bones.iter().all(|&b| (b as usize) < BONES));
                }
            }
            assert!(s.far.points.len() * 3 < s.near.points.len());
            assert!(Arc::ptr_eq(&s, &sculpture(&bio, &bio.look.closet[0])));
        }
    }
}
