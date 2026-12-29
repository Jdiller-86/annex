//! A new apartment or office block opens from the bottom up. Trim the final
//! plan at the highest enclosed storey so setbacks, tower shapes, facades and
//! the location of the ground floor survive each construction phase.
use super::*;

impl Lot {
    /// Age advances in economic steps. Saves already store it.
    pub fn build_steps(&self) -> u32 {
        if matches!(self.zone, Zone::Housing | Zone::Commerce | Zone::Office) {
            match self.stage {
                2 if self.zone == Zone::Housing => 2,
                2 => 3,
                3 => 6,
                _ => 0,
            }
        } else {
            0
        }
    }
}

impl Kit<'_> {
    pub(super) fn rising(&mut self, lot: &Lot, p: Plan, first: usize) {
        let steps = lot.build_steps();
        if lot.age >= steps {
            return;
        }
        let floors = 1 + (p.floors - 1) * (lot.age + 1) / (steps + 1);
        let level = floors as f32 * p.floor_height;
        let cut = self.elevation + level;
        let mut platform = None;
        let mut area = 0.;
        // Remove completed roof props and upper facades, retaining original
        // ordering of the pad and ground-floor pieces for the traffic map.
        for i in (first..self.parts.len()).rev() {
            let piece = &mut self.parts[i];
            let [x, y, z, _] = piece.data.origin;
            let [w, h, d, m] = piece.data.scale;
            if y >= cut - 0.01 {
                self.parts.swap_remove(i);
                continue;
            }
            if y + h < cut - 0.01 || matches!(piece.shape, Shape::Crown | Shape::Pine) {
                continue;
            }
            piece.data.scale[1] = (cut - y).max(0.01);
            if (3.0..4.).contains(&m) && w * d > area {
                let anchor = self.parcel.local(glam::vec2(x, z));
                platform = Some((piece.shape, vec3(anchor.x, level, anchor.y), w, d));
                area = w * d;
            }
        }
        let Some((shape, base, w, d)) = platform else {
            return;
        };
        let levels = (p.floors - floors).min(2);
        let deck_height = levels as f32 * p.floor_height;
        let concrete = color(0xaba9a1);
        let safety = color(0xd5772b);
        let top = base + Vec3::Y * deck_height;
        let round = matches!(shape, Shape::Tube | Shape::Bay);
        for n in 0..=levels {
            let at = base + Vec3::Y * (n as f32 * p.floor_height);
            self.piece(
                shape,
                at,
                vec3(w + 0.28, 0.26, d + 0.28),
                concrete,
                PLASTER,
                FAR,
            );
            self.piece(
                shape,
                at - Vec3::Y * 0.14,
                vec3(w + 0.4, 0.19, d + 0.4),
                safety,
                METAL,
                BLOCK,
            );
        }
        // Central lift core and reinforced columns tied into each slab.
        self.block(
            base,
            vec3(0.35 * w, deck_height + 1.75, 0.36 * d),
            STONE,
            PLASTER,
            FAR,
        );
        let ring = if round { 0.299 } else { 0.433 };
        for j in 0..8 {
            let side = [-1., 0., 1., 1., 1., 0., -1., -1.][j];
            let back = [-1., -1., -1., 0., 1., 1., 1., 0.][j];
            let r = if round && j % 2 == 1 { 0.43 } else { ring };
            let column = base + vec3(side * r * w, 0., back * r * d);
            self.block(
                column,
                vec3(0.47, deck_height + 0.93, 0.47),
                concrete,
                PLASTER,
                DISTRICT,
            );
            self.block(
                column + Vec3::Y * (deck_height + 0.93),
                vec3(0.11, 0.65, 0.11),
                CHARCOAL,
                METAL,
                CLOSE,
            );
        }
        if lot.stage == 3 && self.r(861) < 0.46 {
            self.crane(top);
        } else {
            for n in 0..2 {
                let at = top + vec3(w * (0.23 + n as f32 * 0.065), 0.28, 0.);
                self.block(at, vec3(0.43, 0.55, d * 0.37), COPPER, METAL, STREET);
            }
        }
    }

    fn crane(&mut self, top: Vec3) {
        // Aim each climbing crane around its own lift core. Its bearing
        // is stable from the first slab through to the last.
        let parcel = self.parcel;
        self.parcel.pos = parcel.locate(top.xz());
        self.parcel.yaw += self.r(862) * std::f32::consts::TAU;
        let at = vec3(2.65, top.y + 0.2, 0.);
        let enamel = if self.r(863) < 0.3 {
            color(0xd54c1a)
        } else {
            color(0xf4b022)
        };
        self.piece(
            Shape::Crane,
            at,
            vec3(20., 17., 1.6),
            enamel,
            METAL,
            DISTRICT,
        );
        self.block(
            at + vec3(-8.4, 11.22, 0.),
            vec3(2.55, 1.34, 1.81),
            STONE,
            PLASTER,
            BLOCK,
        );
        self.block(
            at + vec3(-2.3, 10.25, 1.21),
            vec3(1.87, 1.66, 1.14),
            DARK_GLASS,
            GLASS,
            BLOCK,
        );
        self.block(
            at + vec3(-2.3, 10.16, 1.21),
            vec3(1.92, 0.54, 1.2),
            enamel,
            METAL,
            BLOCK,
        );
        self.block(
            at + vec3(6.4, 5.49, 0.),
            vec3(0.34, 0.64, 0.31),
            CHARCOAL,
            METAL,
            STREET,
        );
        self.block(
            at + vec3(-3., 16.7, 0.),
            vec3(0.28, 0.34, 0.28),
            color(0xfa371c),
            LIGHT,
            BLOCK,
        );
        self.parcel = parcel;
    }
}
