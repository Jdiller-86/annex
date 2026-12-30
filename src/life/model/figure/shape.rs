//! The sculpture itself. All measurements are metres on an adult of average
//! height. A child or a tall person is the same sculpture at another scale.
use super::drape::AXIS;
use super::{
    drape::{self, Drape, Fit},
    field::*,
    head::Head,
    rig::{Follows, Grip, Rest, UPPER_ARM, grip, side},
};
use crate::life::people::*;
use glam::{Vec2, Vec3, vec2, vec3};

/// Sliders, from about minus one half to one half.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    pub breadth: f32,
    pub hips: f32,
    pub weight: f32,
    /// How far the figure narrows at the waist.
    pub curve: f32,
    /// Soft to strong, how firm the muscles are and how full the chest.
    pub frame: f32,
    pub tone: f32,
    pub chest: f32,
    pub young: f32,
    pub aged: f32,
}

#[derive(Clone)]
pub struct Shape {
    /// How the shirt hangs on this body.
    pub drape: Drape,
    /// Half width and depth of a skirt at the waist.
    pub girth: [f32; 2],
    pub b: Build,
    pub r: Rest,
    pub h: Head,
    pub look: Outfit,
    pub hair: Hair,
    pub beard: FacialHair,
}

fn even(p: Vec3) -> Vec3 {
    vec3(p.x.abs(), p.y, p.z)
}
impl Shape {
    fn torso(&self, p: Vec3) -> f32 {
        self.trunk_surface(p, true)
    }
    fn trunk_surface(&self, p: Vec3, shoulders: bool) -> f32 {
        let Build {
            breadth,
            hips,
            weight,
            curve,
            aged,
            ..
        } = self.b;
        let q = even(p);
        let slim = 1. - 0.10 * curve - 0.03 * self.b.young;
        let mut d = egg(
            q,
            vec3(0., 0.925, -0.008),
            vec3(0.152 * hips, 0.118, 0.104 * weight),
        );
        d = join(
            d,
            egg(
                q,
                vec3(0.062 * hips, 0.878, -0.05),
                vec3(0.078 * hips, 0.086, 0.07 * weight),
            ),
            0.05,
        );
        d = join(
            d,
            egg(
                q,
                vec3(0., 1.055, 0.004),
                vec3(
                    0.1285 * slim * (0.5 * breadth + 0.5 * hips),
                    0.14,
                    0.09 * weight,
                ),
            ),
            0.09,
        );
        let belly = ((weight - 1.).max(0.) + 0.05 * aged - 0.06 * self.b.tone).max(-0.05);
        d = join(
            d,
            egg(q, vec3(0., 1.03, 0.03), vec3(0.1, 0.1, 0.066 + belly * 0.2)),
            0.07,
        );
        d = join(
            d,
            egg(
                q,
                vec3(0., 1.235, -0.01),
                vec3(0.143 * breadth, 0.18, 0.099 * weight),
            ),
            0.08,
        );
        let bust = (curve * curve * (1. + 0.9 * self.b.chest)).max(0.);
        let firm = (0.5 + 0.5 * self.b.frame).clamp(0., 1.) * (1. - self.b.young);
        d = join(
            d,
            egg(
                q,
                vec3(
                    0.064 * breadth,
                    1.285 - 0.02 * curve,
                    0.046 * weight + 0.012 * curve,
                ),
                vec3(
                    0.07 - 0.004 * bust,
                    0.058 + 0.006 * bust,
                    0.041 + 0.024 * bust + 0.006 * self.b.tone * firm,
                ) * (1. - 0.35 * self.b.young),
            ),
            0.045,
        );
        if !shoulders {
            return d;
        }
        // Shoulder blades, collar bones and the slope up to the neck.
        let s = self.r.shoulder[1];
        d = join(
            d,
            cone(
                q,
                vec3(0.0, 1.382, -0.028),
                s + vec3(-0.016, 0.0, 0.),
                0.060,
                0.0445,
            ),
            0.044,
        );
        d = join(
            d,
            cone(
                q,
                vec3(0.105, 1.391, -0.031),
                vec3(0.016, 1.451, -0.039),
                0.024,
                0.029,
            ),
            0.031,
        );
        d
    }
    fn neck(&self, p: Vec3) -> f32 {
        let w = 0.0405 + 0.0048 * self.b.frame + 0.013 * (self.b.weight - 1.)
            - 0.001 * self.b.curve
            - 0.007 * self.b.young;
        let top = self.r.nape() + vec3(0., 0.045, 0.012) * self.r.head_scale;
        let base = vec3(0., 1.41, -0.022);
        let mut d = cone(p, base, top, w + 0.004, w);
        // Two subtle ridges from behind the jaw down to the sternum.
        // Describe the tendons on the cone so they follow the build slider.
        if p.y > 1.408 && p.y < 1.555 && d.abs() < 0.018 {
            let t = ((p.y - 1.408) / 0.147).clamp(0., 1.);
            let z = p.z - base.lerp(top, t).z;
            let a = p.x.abs().atan2(z);
            let ridge = smooth(0.34, 0., (a - (0.10 + 1.34 * t)).abs());
            let relief = (1. - self.b.young) * (1.26 - self.b.weight).clamp(0.1, 0.4);
            d -= ridge * relief * 0.009 * 4. * t * (1. - t);
        }
        d
    }
    fn arm(&self, p: Vec3) -> f32 {
        let i = usize::from(p.x > 0.);
        let r = &self.r;
        // Use one continuous contour along each bone. Several overlapping
        // capsules used to form visible rings around both elbow and forearm.
        let w = self.b.weight.sqrt()
            * (1. - 0.05 * self.b.curve)
            * (1. + 0.12 * self.b.young)
            * (1. + 0.055 * self.b.frame.max(0.) + 0.085 * self.b.tone);
        let (s, e, h) = (r.shoulder[i], r.elbow[i], r.wrist[i]);
        let axial = |a: Vec3, b: Vec3| {
            let axis = b - a;
            let t = ((p - a).dot(axis) / axis.length_squared()).clamp(0., 1.);
            (t, p - a - axis * t)
        };
        let (t, mut arm) = axial(s, e);
        let biceps = smooth(0.19, 0.54, t) * (1. - smooth(0.57, 0.93, t));
        arm.z -= 0.0045 * biceps;
        let deltoid = 1. - smooth(0.09, 0.52, t);
        let radius = 0.041 + 0.012 * deltoid + 0.005 * biceps - 0.0065 * smooth(0.62, 0.995, t);
        let upper = (arm * vec3(1.035, 1., 0.97)).length() - radius * w;
        let (t, mut fore) = axial(e, h);
        let flex = smooth(0., 0.28, t) * (1. - smooth(0.28, 0.87, t));
        fore.z -= 0.003 * flex;
        let taper = smooth(0.24, 0.95, t);
        let radius = 0.0345 + 0.005 * flex - 0.0085 * taper;
        let lower = (fore * vec3(1. + 0.15 * taper, 1., 0.99)).length() - radius * w;
        join(upper, lower, 0.009)
    }
    fn in_palm(&self, p: Vec3) -> Vec3 {
        let i = usize::from(p.x > 0.);
        let r = &self.r;
        let s = side(i);
        let y = (r.wrist[i] - r.elbow[i]).normalize();
        // The palm faces the thigh, with the thumb in front.
        let z = (Vec3::Z - y * y.z).normalize();
        let x = y.cross(z) * -s;
        let to = p - r.wrist[i];
        vec3(
            to.dot(x) * if x.x * s > 0. { 1. } else { -1. },
            to.dot(y),
            to.dot(z),
        )
    }
    // From here x points away from the body and y towards the fingers.
    fn fingers() -> impl Iterator<Item = (Vec3, Vec3, Vec3)> {
        [
            (0.066, 0.0285),
            (0.076, 0.0095),
            (0.071, -0.0095),
            (0.054, -0.0275),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (len, at))| {
            let k = i as f32;
            let base = vec3(0., 0.081 - 0.004 * (k - 1.).abs(), at);
            let mid = base + vec3(-0.007 - 0.002 * k, len * 0.52, at * 0.08);
            let tip = mid + vec3(-0.017 - 0.003 * k, len * 0.42, -at * 0.05);
            (base, mid, tip)
        })
    }
    const THUMB: [Vec3; 3] = [
        vec3(-0.004, 0.018, 0.026),
        vec3(-0.013, 0.052, 0.05),
        vec3(-0.018, 0.083, 0.054),
    ];

    /// Pack the distance to the nail bed and the warmth of the knuckles
    /// on the existing vertices. Both stay attached as the hand turns.
    pub fn fingertips(&self, p: Vec3) -> Vec2 {
        let q = self.in_palm(p);
        if q.y < 0.010 {
            return Vec2::ZERO;
        }
        let mut nail = 0.0f32;
        let mut flush = 0.0f32;
        for (start, joint, tip) in Self::fingers().chain(std::iter::once((
            Self::THUMB[0],
            Self::THUMB[1],
            Self::THUMB[2],
        ))) {
            let thumb = start == Self::THUMB[0];
            let along = (tip - joint).normalize();
            let back = if thumb { vec3(0.3, 0., 1.) } else { Vec3::X };
            let across = along.cross(back).normalize();
            let out = across.cross(along);
            let local = q - tip;
            let radius = if thumb { 0.0065 } else { 0.0054 };
            let length = if thumb { 0.0082 } else { 0.0067 };
            let offset = vec2(
                local.dot(across) / radius,
                (local.dot(along) + 0.002) / length,
            );
            let bed = (1.8 - offset.length()).min(local.dot(out) * 230. - 0.07);
            nail = nail.max(bed);
            let crease = smooth(0.015, 0., (q - joint).length());
            flush = flush.max(
                crease
                    + 0.62 * smooth(0.023, 0., (q - start).length())
                    + 0.4 * smooth(0.014, 0., local.length()),
            );
        }
        vec2(nail, flush)
    }
    pub fn hand(&self, p: Vec3) -> f32 {
        let q = self.in_palm(p);
        let mut d = oval(
            q,
            vec3(0., -0.02, 0.),
            vec3(0., 0.03, 0.002),
            0.0275,
            0.031,
            vec3(0.62, 1., 1.),
        );
        d = join(
            d,
            slab(
                q,
                vec3(-0.001, 0.052, 0.001),
                vec3(0.0135, 0.036, 0.037),
                0.0125,
            ),
            0.016,
        );
        for (base, mid, tip) in Self::fingers() {
            let finger = cone(q, base, mid, 0.0098, 0.0089).min(cone(q, mid, tip, 0.0089, 0.0073));
            d = join(d, finger, 0.006);
        }
        let [root, knuckle, tip] = Self::THUMB;
        d = join(d, cone(q, root, knuckle, 0.0155, 0.0112), 0.014);
        join(d, cone(q, knuckle, tip, 0.0108, 0.0085), 0.005)
    }
    fn leg(&self, p: Vec3) -> f32 {
        let i = usize::from(p.x > 0.);
        let r = &self.r;
        let w = self.b.weight.sqrt() * (0.55 + 0.45 * self.b.hips) * (1. - 0.05 * self.b.young);
        let (a, k, f) = (r.leg[i], r.knee[i], r.ankle[i]);
        let mut d = cone(p, a - Vec3::Y * 0.02, k, 0.0835 * w, 0.0525 * w);
        d = join(
            d,
            cone(
                p,
                a.lerp(k, 0.2) + Vec3::Z * 0.012,
                a.lerp(k, 0.75) + Vec3::Z * 0.012,
                0.066 * w,
                0.052 * w,
            ),
            0.03,
        );
        d = join(d, cone(p, k, f, 0.0465 * w, 0.0325 * w), 0.03);
        join(
            d,
            egg(
                p,
                k.lerp(f, 0.3) - Vec3::Z * 0.017,
                vec3(0.05, 0.12, 0.05) * w,
            ),
            0.04,
        )
    }
    /// The whole body without the head.
    pub fn limbs(&self, p: Vec3) -> f32 {
        let mut d = f32::MAX;
        if p.y > 0.6 {
            d = self.torso(p);
        }
        if p.y > 0.55 && p.x.abs() > 0.07 {
            d = join(d, self.arm(p), 0.028);
        }
        if p.y < 1.05 {
            let legs = self.leg(p);
            // Keep the thighs apart below the seat.
            d = if d == f32::MAX {
                legs
            } else {
                join(d, legs, 0.05)
            };
        }
        if p.y > 1.26 {
            d = join(d, self.neck(p), 0.028);
        }
        d
    }
    pub fn skin(&self, p: Vec3) -> f32 {
        let body = self.limbs(p);
        if p.y < 1.4 {
            return body;
        }
        join(body, self.h.at(self.r.face(p)) * self.r.head_scale, 0.022)
    }

    fn skull(&self, q: Vec3) -> f32 {
        self.h.skull(q)
    }

    // ---- Clothing -------------------------------------------------------

    pub fn sleeves(&self) -> f32 {
        match self.look.top {
            Shirt::Tee | Shirt::Stripe | Shirt::Overalls => 0.17,
            Shirt::Polo => 0.19,
            Shirt::Dress => 0.12,
            _ => 1.,
        }
    }
    pub fn dress(&self) -> bool {
        self.look.top == Shirt::Dress
    }
    pub fn skirted(&self) -> bool {
        self.dress() || matches!(self.look.bottom, Bottom::Skirt | Bottom::Long)
    }
    /// Room under the cloth, how fast it closes in below the chest, and how
    /// baggy it is.
    fn fit(&self) -> (f32, f32, f32) {
        use Shirt::*;
        let curve = self.b.curve;
        match self.look.top {
            Tee | Stripe | Overalls => (0.0085, 0.06 + 0.26 * curve, 0.35),
            Polo => (0.0095, 0.05 + 0.24 * curve, 0.3),
            Button => (0.0105, 0.05 + 0.20 * curve, 0.5),
            Knit => (0.0165, 0.04 + 0.14 * curve, 0.55),
            Hoodie => (0.0195, 0.02 + 0.08 * curve, 0.9),
            Sweater => (0.0165, 0.04 + 0.12 * curve, 0.6),
            Blazer => (0.0195, 0.10 + 0.22 * curve, 0.12),
            Coat => (0.0225, 0.06 + 0.20 * curve, 0.15),
            Dress => (0.0075, 0.20 + 0.25 * curve, 0.1),
        }
    }
    /// Let the shirt settle on the body.
    pub fn hang(mut self) -> Self {
        let (ease, taper, _) = self.fit();
        let mut body = self.clone();
        body.drape = Drape::default();
        let waist = self.skirt_span().0;
        let probe = |dir: Vec3| {
            let mut r = 0.25;
            for _ in 0..12 {
                r -= body.torso(vec3(0., waist, AXIS) + dir * r) * 0.9;
            }
            r + 0.007
        };
        self.girth = [probe(Vec3::X), probe(Vec3::Z)];
        body.girth = self.girth;
        self.drape = Drape::new(
            |p| {
                // The side seam hangs from below the armhole. Including
                // the shoulder cap here hung the whole shirt off the end
                // of the sleeve, welding it to the arm down to the elbow.
                let d = body.trunk_surface(p.with_y(p.y.min(1.30)), false);
                if p.y > 1.02 {
                    return d;
                }
                // It hangs outside whatever is worn below.
                let below = if body.dress() {
                    f32::MAX
                } else if body.skirted() {
                    body.skirt(p)
                } else {
                    body.trousers(p)
                };
                join(d, body.leg(p), 0.05).min(below + ease - 0.0135)
            },
            Fit { ease, taper },
        );
        self
    }
    pub fn hem(&self) -> f32 {
        match self.look.top {
            Shirt::Tee | Shirt::Stripe => 0.872,
            // The shirt under the bib tucks into the waistband.
            Shirt::Overalls => 0.988,
            Shirt::Polo => 0.868,
            Shirt::Button => 0.852,
            Shirt::Knit | Shirt::Hoodie => 0.872,
            Shirt::Sweater => 0.845,
            Shirt::Blazer => 0.805,
            Shirt::Coat => 0.9,
            Shirt::Dress => 1.02,
        }
    }
    /// Where a long sleeve ends, below the elbow.
    pub fn cuff(&self) -> f32 {
        if self.look.top == Shirt::Button {
            0.240
        } else {
            0.238
        }
    }
    /// The height a jacket is buttoned to.
    pub fn button(&self) -> f32 {
        match self.look.top {
            Shirt::Blazer => 1.125,
            Shirt::Coat => 1.19,
            _ => 1.20,
        }
    }
    /// Radius of the throat where a collar sits.
    pub fn throat(&self) -> f32 {
        0.0520 + 0.0045 * self.b.frame + 0.014 * (self.b.weight - 1.) - 0.006 * self.b.young
    }
    /// The body of a shirt without its sleeves.
    pub fn trunk(&self, p: Vec3) -> f32 {
        let (ease, _, loose) = self.fit();
        let high = smooth(1.27, 1.37, p.y);
        let mut d = 0.;
        if high < 1. {
            d = self.drape.at(p) * (1. - high);
        }
        if high > 0. {
            d += (self.torso(p) - ease) * high;
        }
        d - drape::folds(p, self.hem(), loose) - ease * 0.2
    }
    pub fn sleeve(&self, p: Vec3, i: usize) -> f32 {
        use Shirt::*;
        let (ease, _, loose) = self.fit();
        let r = &self.r;
        let (s, e, h) = (r.shoulder[i], r.elbow[i], r.wrist[i]);
        let dir = (e - s).normalize();
        let along = (p - s).dot(dir);
        let cut = self.sleeves();
        let d = self.arm(vec3(
            if i == 0 {
                p.x.min(-1e-4)
            } else {
                p.x.max(1e-4)
            },
            p.y,
            p.z,
        )) - ease * (0.62 + 0.26 * smooth(0.02, 0.16, along));
        if cut < 0.5 {
            return d - (0.010 + 0.006 * loose) * smooth(0., cut, along);
        }
        let past = (p - e).dot((h - e).normalize());
        let from = p - s - dir * along;
        let around = from.x.atan2(-from.z) * side(i);
        let run = if past > 0. { UPPER_ARM + past } else { along };
        let mut d = d - drape::creases(run, UPPER_ARM, UPPER_ARM + self.cuff(), around, loose);
        // Gathered into the cuff, or straight to the end.
        if matches!(self.look.top, Knit | Hoodie | Sweater | Button) {
            d += 0.0055 * smooth(0.165, 0.205, past) - 0.0035 * smooth(0.11, 0.165, past);
        }
        d
    }
    /// Loose cloth before the neck is opened.
    pub fn uncut(&self, p: Vec3) -> f32 {
        let t = self.look.top;
        let i = usize::from(p.x > 0.);
        let q = even(p);
        let r = &self.r;
        let mut d = both(self.trunk(p), self.hem() - p.y, 0.003);
        if q.x > 0.06 {
            let mut sleeve = self.sleeve(p, i);
            let cut = self.sleeves();
            if cut < 0.5 {
                let dir = (r.elbow[i] - r.shoulder[i]).normalize();
                sleeve = both(sleeve, (p - r.shoulder[i]).dot(dir) - cut, 0.003);
            } else {
                let past = (p - r.elbow[i]).dot((r.wrist[i] - r.elbow[i]).normalize());
                sleeve = both(sleeve, past - self.cuff(), 0.003);
            }
            d = join(d, sleeve, 0.010 + 0.016 * smooth(1.281, 1.356, p.y));
        }
        if t == Shirt::Coat {
            d = join(d, self.flare(p, 1.0, 0.5, 0.03, 0.05), 0.03);
        }
        if t == Shirt::Hoodie {
            let hood = egg(p, vec3(0., 1.435, -0.078), vec3(0.098, 0.056, 0.05));
            let inner = egg(p, vec3(0., 1.478, -0.04), vec3(0.073, 0.05, 0.056));
            d = join(d, carve(hood, inner, 0.012), 0.022);
        }
        d
    }
    /// Loose cloth. The offset grows where a garment hangs free.
    pub fn top(&self, p: Vec3) -> f32 {
        use Shirt::*;
        let t = self.look.top;
        let q = even(p);
        let mut d = self.uncut(p);
        let (at, size) = self.neckline();
        d = carve(d, egg(p, at, size), 0.003);
        if matches!(t, Blazer | Coat | Sweater) {
            // Open to the button, with the shirt showing between.
            let button = self.button();
            let vee = (q.x - (p.y - button) * 0.235).max(-p.z + 0.02);
            d = carve(d, vee, 0.003);
            d = carve(
                d,
                (q.x - 0.0016).max(-p.z + 0.02).max(p.y - button - 0.02),
                0.004,
            );
        }
        d
    }
    /// Everything the eye can meet from outside, for how open a spot is.
    pub fn outside(&self, p: Vec3) -> f32 {
        let mut d = self.skin(p);
        if p.y > 0.4 {
            d = d.min(self.top(p));
        }
        if p.y < 1.12 {
            d = d.min(if self.skirted() {
                self.skirt(p)
            } else {
                self.trousers(p)
            });
        }
        if p.y < 0.3 {
            d = d.min(self.shoe(p));
        }
        d
    }
    /// The bones which carry a point, told apart by the shapes it lies on.
    pub fn grip(&self, p: Vec3, follows: Follows) -> Grip {
        let i = usize::from(p.x > 0.);
        let own = if follows == Follows::Body && p.x.abs() > 0.08 && p.y > 0.8 {
            let (arm, chest) = if self.on_skin(p) {
                (self.arm(p), self.torso(p))
            } else {
                (self.sleeve(p, i), self.trunk(p))
            };
            smooth(-0.052, 0.052, chest - arm)
        } else {
            1.
        };
        grip(&self.r, p, follows, own)
    }
    fn on_skin(&self, p: Vec3) -> bool {
        self.skin(p).abs() < 0.0025
    }
    /// The plane in which a sleeve is sewn on: a point and a direction.
    pub fn scye(&self, i: usize) -> (Vec3, Vec3) {
        self.r.scye(i)
    }
    pub fn armhole(&self, p: Vec3, i: usize) -> f32 {
        let (at, n) = self.scye(i);
        (p - at).dot(n)
    }
    /// Sleeves are cut from their own cloth.
    pub fn on_sleeve(&self, p: Vec3) -> bool {
        p.x.abs() > 0.09 && p.y < 1.5 && {
            let i = usize::from(p.x > 0.);
            let h = self.armhole(p, i);
            h > 0.
                && (p.y > self.r.shoulder[i].y - 0.02 || self.sleeve(p, i) + 0.004 < self.trunk(p))
        }
    }
    /// Place on the cloth, in metres along and across the weave.
    pub fn weave(&self, p: Vec3, sleeve: bool) -> Vec2 {
        if sleeve {
            let i = usize::from(p.x > 0.);
            let r = &self.r;
            let (s, e, h) = (r.shoulder[i], r.elbow[i], r.wrist[i]);
            let dir = (e - s).normalize();
            let bend = smooth(-0.046, 0.046, (p - e).dot(dir));
            let axis = dir.lerp((h - e).normalize(), bend).normalize();
            let run = (p - e).dot(axis);
            let from = p - e - axis * run;
            // Join two sleeve pieces edge to edge. With a full turn a
            // triangle crossing the cut interpolates the entire print.
            let arc = from.x.abs().atan2(from.z) - std::f32::consts::FRAC_PI_2;
            // On the flat inside of the cuff all angles meet at the
            // arm's centre. Fade the arc length into that common point.
            let u = 0.6 + 0.052 * arc * smooth(0., 0.032, from.length());
            return vec2(u * side(i), 1.36 - UPPER_ARM - run);
        }
        // Flat over the chest, then over the shoulder to a seam on top.
        let high = smooth(1.28, 1.37, p.y);
        let mut u = self.drape.across(p);
        if p.z < AXIS {
            let half = self.drape.across(vec3(0., p.y, -0.3));
            let seam = self.drape.across(vec3(0.12, p.y, AXIS));
            let ratio = seam / (half - seam).max(0.01);
            u = ((half - u.abs()) * ratio).copysign(p.x);
        }
        let v = p.y + smooth(1.33, 1.42, p.y) * 0.8 * (0.055 - (p.z + 0.02).abs()).max(0.);
        vec2(u + (p.x * 1.03 - u) * high, v)
    }
    pub fn neckline(&self) -> (Vec3, Vec3) {
        use Shirt::*;
        match self.look.top {
            Button | Polo | Knit => (vec3(0., 1.480, -0.010), vec3(0.071, 0.060, 0.074)),
            Hoodie => (vec3(0., 1.482, -0.004), vec3(0.076, 0.064, 0.080)),
            Dress => (vec3(0., 1.480, 0.026), vec3(0.098, 0.096, 0.090)),
            _ => (vec3(0., 1.480, -0.002), vec3(0.080, 0.068, 0.082)),
        }
    }
    /// The shirt worn beneath an open jacket.
    pub fn under(&self, p: Vec3) -> f32 {
        let d = both(
            self.torso(p) - 0.0062,
            (0.95 - p.y)
                .max(p.x.abs() - 0.115)
                .max(-p.z - 0.01 - smooth(1.36, 1.41, p.y)),
            0.004,
        );
        carve(
            d,
            egg(p, vec3(0., 1.480, -0.010), vec3(0.070, 0.060, 0.073)),
            0.004,
        )
    }
    /// A skirt from the waist, folding more towards the hem.
    fn flare(&self, p: Vec3, waist: f32, hem: f32, spread: f32, fold: f32) -> f32 {
        let t = ((waist - p.y) / (waist - hem)).clamp(0., 1.);
        let hip = smooth(0., 0.13, waist - p.y);
        let turn = p.x.atan2(p.z);
        let wave = 1. + fold * t * (turn * 9. + 1.3 * (turn * 2.).sin()).cos();
        let w = self.b.hips;
        let [gx, gz] = self.girth;
        let rx = (gx + (0.186 * w - gx).max(0.004) * hip + spread * t) * wave;
        let rz = (gz + (0.137 * self.b.weight - gz).max(0.004) * hip + spread * t) * wave;
        let d = (vec2(p.x / rx, (p.z + 0.012) / rz).length() - 1.) * rx.min(rz) * 0.94;
        both(d, (p.y - waist).max(hem - p.y), 0.006)
    }
    pub fn skirt(&self, p: Vec3) -> f32 {
        let (waist, hem) = self.skirt_span();
        let long = hem < 0.4;
        self.flare(
            p,
            waist,
            hem,
            if long { 0.055 } else { 0.05 },
            if long { 0.085 } else { 0.07 },
        )
    }
    pub fn skirt_span(&self) -> (f32, f32) {
        match (self.dress(), self.look.bottom) {
            (true, _) => (1.09, 0.53),
            (_, Bottom::Long) => (1.0, 0.13),
            _ => (1.0, 0.565),
        }
    }
    pub fn follows_skirt(&self) -> Follows {
        let (top, hem) = self.skirt_span();
        Follows::Skirt {
            top: top - 0.08,
            hem,
        }
    }
    pub fn trousers(&self, p: Vec3) -> f32 {
        use Bottom::*;
        let i = usize::from(p.x > 0.);
        let r = &self.r;
        let (a, k, f) = (r.leg[i], r.knee[i], r.ankle[i]);
        let w = self.b.weight.sqrt() * (0.55 + 0.45 * self.b.hips);
        let cut = self.cut();
        let (ease, knee, hem, loose) = match self.look.bottom {
            Jeans => (0.0065, 0.057, 0.0565, 0.3),
            Cuff => (0.0085, 0.061, 0.051, 0.4),
            Jog => (0.0135, 0.065, 0.05, 0.9),
            Shorts => (0.0125, 0.08, 0.08, 0.3),
            _ => (0.0105, 0.067, 0.069, 0.5),
        };
        let mut d = f32::MAX;
        if p.y > 0.6 {
            d = self.torso(p) - ease;
        }
        let mut leg = self.leg(p) - ease;
        // Straight cloth from the thigh over the knee to the hem.
        leg = join(leg, cone(p, a.lerp(k, 0.25), k, 0.078 * w, knee * w), 0.02);
        leg = join(leg, cone(p, k, f - Vec3::Y * 0.03, knee * w, hem * w), 0.02);
        let middle = a.lerp(k, ((a.y - p.y) / (a.y - k.y)).clamp(0., 1.));
        let around = ((p.x - middle.x) * side(i)).atan2(p.z - middle.z);
        leg -= drape::breaks(p.y, k.y, cut, around, loose);
        if self.look.bottom == Shorts {
            leg -= 0.012 * smooth(0.72, 0.54, p.y);
        }
        d = if d == f32::MAX {
            leg
        } else {
            join(d, leg, 0.035)
        };
        both(d, (cut - p.y).max(p.y - 1.0), 0.003)
    }
    /// The height trousers are cut at.
    pub fn cut(&self) -> f32 {
        match self.look.bottom {
            Bottom::Jeans => 0.052,
            Bottom::Cuff => 0.105,
            Bottom::Jog => 0.085,
            Bottom::Shorts => 0.53,
            _ => 0.042,
        }
    }
    pub fn shoe(&self, p: Vec3) -> f32 {
        let i = usize::from(p.x > 0.);
        let f = self.r.ankle[i];
        let a = -side(i) * 0.11;
        let to = p - vec3(f.x, 0., f.z);
        let q = vec3(
            (to.x * a.cos() + to.z * a.sin()) * side(i),
            to.y,
            to.z * a.cos() - to.x * a.sin(),
        );
        use Shoe::*;
        let kind = self.look.shoes;
        // The outline of a foot, wider at the ball and pointing inwards.
        let along = ((q.z + 0.058) / 0.205).clamp(0., 1.);
        let mid = -0.006 * (along * 3.1).sin() + 0.003;
        let wide = 0.0325 + 0.0135 * smooth(0.2, 0.72, along) - 0.004 * along;
        let plan = vec2(q.x - mid, q.z - (-0.058 + 0.205 * along)).length() - wide;
        if kind == Socks {
            // A soft heel, an arch, and one continuous turn over the instep.
            let foot = join(
                egg(q, vec3(0., 0.046, -0.017), vec3(0.036, 0.052, 0.055)),
                egg(q, vec3(-0.003, 0.04, 0.058), vec3(0.038, 0.037, 0.083)),
                0.022,
            );
            let toes = egg(q, vec3(-0.003, 0.021, 0.121), vec3(0.043, 0.026, 0.061));
            let ankle = cone(
                q,
                vec3(0., 0.055, -0.005),
                vec3(0., 0.147, 0.006),
                0.039,
                0.043,
            );
            let knit = join(join(foot, toes, 0.012), ankle, 0.024);
            return both(knit.max(q.y - 0.148), 0.001 - q.y, 0.008);
        }
        let sole = both(plan, (q.y - 0.024).max(0.001 - q.y), 0.006);
        let instep = match kind {
            Slip => 0.062,
            Oxford => 0.082,
            _ => 0.092,
        };
        let crown =
            instep - (instep - 0.050) * smooth(0.27, 0.86, along) - 0.009 * smooth(0.86, 1., along);
        let lift = crown.max(0.02);
        let upper = both(
            plan + 0.003 + 0.32 * (q.y - lift * 0.62).max(0.),
            q.y - lift,
            0.022,
        );
        let mut d = join(sole, upper, 0.0035);
        let leg = vec3(0., 0.09, 0.002);
        match kind {
            Boot => {
                d = join(
                    d,
                    cone(
                        q,
                        leg - Vec3::Y * 0.03,
                        vec3(0., 0.235, -0.006),
                        0.0455,
                        0.0535,
                    ),
                    0.03,
                )
                .min(self.leg(p) - 0.006)
                .max(q.y - 0.238)
            }
            Trainer => {
                d = join(
                    d,
                    cone(q, leg - Vec3::Y * 0.03, vec3(0., 0.142, 0.), 0.0445, 0.0465),
                    0.028,
                )
                .max(q.y - 0.14)
            }
            _ => {
                d = join(
                    d,
                    cone(
                        q,
                        vec3(0., 0.05, -0.012),
                        vec3(0., 0.083, -0.008),
                        0.043,
                        0.0425,
                    ),
                    0.02,
                );
                d = carve(
                    d,
                    egg(
                        q,
                        vec3(0., 0.108, -0.006),
                        vec3(0.037, 0.034, if kind == Slip { 0.062 } else { 0.047 }),
                    ),
                    0.004,
                );
            }
        }
        both(d, 0.001 - q.y, 0.004)
    }
    pub fn hat(&self, p: Vec3) -> f32 {
        let q = self.r.face(p);
        let e = even(q);
        let puff = if self.hair == Hair::Bald {
            0.006
        } else {
            0.0135
        };
        let shell = self.skull(e) - puff;
        let slant = q.y + 0.12 * q.z;
        let d = match self.look.hat {
            Hat::None => return 1.,
            Hat::Beanie => {
                let peak = egg(
                    q,
                    vec3(0., 0.075, -0.026),
                    vec3(0.083, 0.088, 0.1) + puff * 0.5,
                );
                let knit = 0.0011 * (q.x.atan2(q.z) * 34.).sin();
                let fold = both(shell - 0.0095, (slant - 0.074).abs() - 0.021, 0.005);
                join(
                    both(join(shell - 0.004, peak, 0.03), 0.055 - slant, 0.004),
                    fold,
                    0.003,
                ) + knit
            }
            Hat::Band => both(shell - 0.0015, (slant - 0.072).abs() - 0.0135, 0.004),
            Hat::Cap => both(
                join(
                    shell - 0.003,
                    egg(q, vec3(0., 0.06, -0.012), vec3(0.082, 0.086, 0.1)),
                    0.02,
                ),
                0.052 - q.y,
                0.004,
            ),
            Hat::Sun => both(
                join(
                    shell - 0.004,
                    egg(q, vec3(0., 0.062, -0.012), vec3(0.084, 0.082, 0.1)),
                    0.02,
                ),
                0.05 - q.y,
                0.004,
            ),
        };
        d * self.r.head_scale
    }
}
