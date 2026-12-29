//! Apartment, office and high street plans built between the street
//! entrance and the last occupied floor. The entry, site improvements,
//! construction cuts and roof furnishing are shared with the other forms.
use super::*;
use glam::{Vec2, vec2};
use plans::{Block, BlockForm, Design, Roof};

impl Kit<'_> {
    pub(super) fn patterned(&self, b: Building, corner: f32) -> bool {
        if b.high || b.p.floors < 2 {
            return false;
        }
        #[cfg(test)]
        if plans::review::block(self.seed).is_some() {
            return true;
        }
        let (number, side) = self.parcel.frontage();
        let draw = random(self.seed ^ hash(number as u32 + side as u32) ^ 0x36547);
        let rate = if b.commerce && b.p.floors <= 4 {
            0.26
        } else if corner != 0. {
            0.71
        } else {
            0.47
        };
        draw < rate
    }

    pub(super) fn planned_block(
        &mut self,
        b: Building,
        top: Vec3,
        plan: &Design<Block>,
        mirror: bool,
    ) {
        let p = b.p;
        let frame = &plan.build;
        let [rw, rd] = frame.step;
        let style = match b.family {
            Family::Heritage => vec2(1., 1.),
            Family::Contemporary => vec2(0.965, 0.942),
            Family::Garden => vec2(0.943, 0.977),
        };
        let full = vec2(p.width, p.depth);
        let span = full * style;
        let floor = p.floor_height;
        let height = (p.floors - 1) as f32 * floor;
        let mut roof = top + Vec3::Y * height;
        let cap = span * vec2(rw, rd);
        let trim = b.trim();
        let side = if mirror { -1. } else { 1. };
        let facing = if self.family == Family::Heritage {
            BRICK
        } else {
            b.material
        };
        let band = |s: Vec2| vec3(s.x + 0.34, 0.28, s.y + 0.31);
        if frame.form == BlockForm::Court {
            // The two full-depth wings frame a sheltered entry court.
            // A recessed bridge keeps every floor connected to the stair.
            let gap = (span.x * (1. - rw) + 1.32).max(2.38).min(span.x * 0.41);
            let wing = (span.x - gap) * 0.5;
            let middle = (gap + wing) * 0.5;
            let link = top + Vec3::Z * ((span.y - cap.y) * 0.415);
            self.block(
                link,
                vec3(gap + 0.15, height + 0.72, cap.y),
                p.accent.lerp(DARK_GLASS, 0.57),
                CURTAIN,
                FAR,
            );
            self.block(
                link + Vec3::Y * (height + 0.71),
                vec3(gap + 0.09, 0.28, cap.y + 0.29),
                trim,
                METAL,
                DISTRICT,
            );
            self.block(
                link - Vec3::Z * cap.y * 0.5,
                vec3(0.216, height + 0.78, 0.38),
                trim,
                METAL,
                BLOCK,
            );
            let yard = (span.y - cap.y) * 0.915;
            if yard > 1.42 {
                self.roof_garden(
                    top - Vec3::Z * (span.y - yard) * 0.5,
                    gap - 0.35,
                    yard - 0.14,
                );
            }
            for sign in [-1., 1.] {
                let at = top + Vec3::X * (sign * middle);
                let paint = if sign == side {
                    p.wall
                } else {
                    p.wall.lerp(trim, 0.175)
                };
                self.block(at, vec3(wing, height, span.y), paint, facing, FAR);
                let peak = at + Vec3::Y * height;
                let rim = vec2(wing - 0.08, span.y);
                self.block(
                    peak - Vec3::Y * 0.26,
                    vec3(wing + 0.11, 0.27, span.y + 0.51),
                    trim,
                    PLASTER,
                    BLOCK,
                );
                self.plan_roof(b, frame, peak, rim, true);
            }
            return;
        }
        if frame.form == BlockForm::Terrace && p.floors > 2 {
            let first = frame.base.min(p.floors - 1).max(2);
            let h = (first - 1) as f32 * floor;
            let terrace = top + Vec3::Y * h;
            let shift = (span - cap) * vec2(side * 0.253, 0.407);
            self.block(top, vec3(span.x, h, span.y), p.wall, facing, FAR);
            self.block(
                terrace - Vec3::Y * 0.27,
                band(span),
                trim,
                PLASTER,
                DISTRICT,
            );
            let offset = vec3(shift.x, 0., shift.y);
            roof += offset;
            self.block(
                terrace + offset,
                vec3(cap.x, height - h, cap.y),
                p.wall.lerp(trim, 0.22),
                b.material,
                FAR,
            );
            self.planted_step(b, terrace, span, cap, shift);
        } else {
            if frame.form == BlockForm::Row {
                // Keep the first bay behind the continuous cornice.
                // The unbuilt depth becomes a service walk behind it.
                let shift = Vec3::Z * ((span.y - cap.y) * 0.38);
                roof -= shift;
            }
            let base = roof - Vec3::Y * height;
            self.block(base, vec3(cap.x, height, cap.y), p.wall, facing, FAR);
            if frame.form == BlockForm::Loft {
                let front = base - Vec3::Z * (cap.y * 0.5);
                let iron = trim.lerp(CHARCOAL, 0.55);
                for sign in [-1., 1.] {
                    self.block(
                        front + Vec3::X * (sign * (cap.x * 0.5 - 0.29)),
                        vec3(0.46, height, 0.39),
                        trim,
                        PLASTER,
                        DISTRICT,
                    );
                }
                self.block(
                    roof - Vec3::Y * 0.63,
                    vec3(cap.x + 0.41, 0.25, cap.y + 0.38),
                    iron,
                    METAL,
                    BLOCK,
                );
            }
        }
        // A planter is the balcony at a stepped front. Neither an upper
        // slab nor its railing may project through the tree crowns.
        if frame.form != BlockForm::Terrace
            && let Some((centre, width)) = plan.balcony()
        {
            let face = roof - Vec3::Z * (cap.y * 0.5);
            let levels = p.floors - 1;
            // Always face the actual living space. Inset ends leave a
            // full reveal for the quoins and the edge of the canopy.
            for i in 1..=levels.min(2) {
                let door = face + vec3(side * centre * cap.x, -floor * i as f32, 0.);
                self.balcony(b, door, (cap.x * width).max(2.12).min(cap.x * 0.64));
            }
        }
        self.block(roof - Vec3::Y * 0.268, band(cap), trim, PLASTER, BLOCK);
        self.plan_roof(b, frame, roof, cap, false);
        if frame.roof == Roof::Flat {
            let landing = plan.stair();
            let at = roof + vec3(cap.x * landing.x * side, 0.33, cap.y * landing.y);
            let w = cap.x.min(10.) * 0.232;
            let d = cap.y.min(10.) * 0.206;
            self.block(at, vec3(w, 1.83, d), trim, BRICK, BLOCK);
            self.block(
                at + Vec3::Y * 1.8,
                vec3(w + 0.24, 0.17, d + 0.19),
                p.tile,
                METAL,
                BLOCK,
            );
        }
    }

    fn plan_roof(&mut self, b: Building, frame: &Block, at: Vec3, span: Vec2, wing: bool) {
        let modern = self.family == Family::Contemporary;
        let finish = if modern || self.family == Family::Garden {
            SEAM
        } else {
            SHINGLE
        };
        let pitch = frame.pitch * if modern { 0.62 } else { 1. };
        let rise = (0.5 * span.min_element() * pitch).clamp(0.92, 4.51);
        let tint = b.p.tile.lerp(CHARCOAL, if modern { 0.29 } else { 0.1 });
        let size = vec3(span.x + if wing { 0.31 } else { 0.67 }, rise, span.y + 0.64);
        match frame.roof {
            Roof::Flat => self.flat_roof(at, span.x, span.y),
            Roof::Hip => self.piece(Shape::Hip, at, size, tint, finish, DISTRICT),
            Roof::Mansard => {
                self.piece(Shape::Mansard, at, size, tint, SEAM, DISTRICT);
                let glass = vec3(span.x * 0.353, 0.92, span.y * 0.19);
                self.piece(
                    Shape::Lantern,
                    at + Vec3::Y * (rise - 0.027),
                    glass,
                    DARK_GLASS,
                    LANTERN,
                    BLOCK,
                );
            }
            Roof::Gable => {
                self.piece(Shape::Gable, at, size, tint, finish, FAR);
                let stack = if modern {
                    STEEL
                } else {
                    b.p.wall.lerp(color(0x914332), 0.76)
                };
                for sign in [-1., 1.] {
                    let foot = at + vec3(sign * span.x * 0.396, -0.047, span.y * 0.072);
                    self.block(foot, vec3(0.76, rise + 0.69, 1.2), stack, CHIMNEY, DISTRICT);
                    self.piece(
                        Shape::ChimneyCap,
                        foot + Vec3::Y * (rise + 0.67),
                        vec3(0.954, 0.65, 1.38),
                        stack,
                        POTS,
                        STREET,
                    );
                }
            }
            _ => unreachable!("the building library restricts the roof menu"),
        }
    }
}
