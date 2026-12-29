//! Street entrances, continuous rows of shops and their back lanes.
//! The existing floor plate, lot boundaries and playable addresses stay put.
//! Nothing in this pass reserves ground or creates simulated residents.
use super::*;
use crate::architecture::yard::{BAY, PARKING, PAVERS, ROW, TARMAC};

impl Kit<'_> {
    pub(super) fn entrance(&mut self, lot: &Lot, first: usize) {
        let p = lot.plan();
        let approach = Approach::new(lot, p);
        let half = self.parcel.size * 0.5;
        let front = -half.y + approach.depth;
        let shop = lot.zone == Zone::Commerce;
        let width = match lot.zone {
            Zone::Housing => 2.51,
            Zone::Office => 3.82,
            _ => 3.22,
        };
        self.walk(0., width, front + 0.1);
        if lot.zone == Zone::Housing {
            return;
        }
        if approach.parking {
            self.motor_court(approach.depth, width);
        } else {
            // A band of paving under the awnings, with a cross path just
            // wide enough for two people to pass beside the shop displays.
            let paved = (approach.depth - 0.15).min(4.68);
            self.finish_ground(
                vec2(0., front - paved * 0.5),
                vec2(p.width + 0.28, paved),
                if shop && self.family == Family::Heritage {
                    color(0xa3816c)
                } else {
                    STONE
                },
                PAVERS,
                0.,
            );
            if shop && p.floors <= 4 {
                self.shop_row(p, front);
            }
        }
        if lot.stage < 3 {
            let x = plans::service_x(&self.parts[first..], p.width).unwrap_or_default();
            self.rear_access(p, front + p.depth, shop, x);
        }
    }

    fn finish_ground(&mut self, at: Vec2, size: Vec2, tint: Vec3, material: f32, code: f32) {
        self.block(
            vec3(at.x, -0.09, at.y),
            vec3(size.x, 0.10, size.y),
            tint,
            material,
            BLOCK,
        );
        let part = self.parts.last_mut().unwrap();
        part.mount = Mount::Paint;
        part.data.color[3] = code;
    }

    // Put actual parking in a sufficiently deep yard. Leave a central walk,
    // a clear aisle across the street side, and the cafe strip by the door.
    fn motor_court(&mut self, depth: f32, walk: f32) {
        let half = self.parcel.size * 0.5;
        let inside = 0.5 * walk + 0.42;
        let spaces = ((half.x - inside - 0.55) / BAY).floor() as u32;
        if spaces == 0 {
            return;
        }
        let span = spaces as f32 * BAY;
        let z = -half.y + depth - 2.51 - ROW * 0.5;
        for side in [-1., 1.] {
            let x = side * (inside + 0.5 * span);
            self.finish_ground(
                vec2(x, z),
                vec2(span + 0.84, ROW + 0.7),
                TARMAC,
                PARKING,
                1.,
            );
            for n in 0..spaces {
                let salt = 0x6a4 + n + if side > 0. { 16 } else { 0 };
                let slot = side * (inside + (n as f32 + 0.5) * BAY);
                if self.r(salt) < 0.56 {
                    self.parked(slot, z, false, salt + 171);
                }
                self.block(
                    vec3(slot, 0., z + 2.60),
                    vec3(1.65, 0.14, 0.16),
                    STONE,
                    PLASTER,
                    CLOSE,
                );
            }
            self.apron(side * (inside + 2.04), 3.96, 0.03);
        }
    }

    /// Span part of the narrow gap between shops with a glass display, a
    /// projecting lintel and a lower roof. A service alley breaks the row.
    fn shop_row(&mut self, p: Plan, front: f32) {
        let (number, side) = self.parcel.frontage();
        let edge = (self.parcel.size.x - p.width) * 0.5;
        let length = edge - 0.38;
        if length < 1.26 || self.family == Family::Garden {
            return;
        }
        let cornice = self.family == Family::Heritage;
        let colour = if cornice {
            p.wall.lerp(color(0x974f32), 0.33)
        } else {
            p.wall.lerp(CHARCOAL, 0.44)
        };
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            if (number + side + i).is_multiple_of(4) {
                continue;
            }
            let depth = (p.depth * (0.52 + self.r(0x5a3 + i as u32) * 0.40)).min(p.depth - 1.26);
            let x = s * (p.width + length - 0.08) * 0.5;
            let inner = front + 0.78;
            let h = 3.02 + 0.24 * self.r(0xaa8);
            let at = vec3(x, 0., inner + 0.5 * depth);
            self.block(at, vec3(length, h, depth), colour, SHOP, DISTRICT);
            self.block(
                at + Vec3::Y * h,
                vec3(length + 0.14, 0.25, depth + 0.24),
                STEEL * 0.82,
                MEMBRANE,
                BLOCK,
            );
            self.block(
                vec3(x, h - 0.32, inner - 0.32),
                vec3(length + 0.07, 0.33, 0.73),
                p.accent,
                if cornice { PLASTER } else { METAL },
                STREET,
            );
        }
    }

    // Known wall positions leave a reliable service entrance, even when
    // an upgrade shortens a corner lot. A shallow passage needs no props.
    fn rear_access(&mut self, p: Plan, rear: f32, shop: bool, x: f32) {
        let half = self.parcel.size * 0.5;
        let spare = half.y - rear;
        if spare < 2.2 {
            return;
        }
        let hand = if x == 0. {
            if self.r(0x8035) < 0.5 { 1. } else { -1. }
        } else {
            x.signum()
        };
        let entry = vec3(x, 0., rear);
        self.block(
            entry + Vec3::Z * 0.021,
            vec3(1.55, 2.56, 0.112),
            STEEL,
            DOOR,
            STREET,
        );
        self.block(
            entry + vec3(0., 2.62, 0.54),
            vec3(2.21, 0.15, 1.23),
            CHARCOAL,
            METAL,
            STREET,
        );
        if spare < 3.6 {
            return;
        }
        let inner = -hand * p.width * 0.27;
        if shop && self.r(0x2d9) < 0.71 {
            let bin = vec3(inner, 0., rear + 1.45);
            self.block(bin, vec3(1.92, 1.18, 1.11), color(0x365456), METAL, STREET);
            self.block(
                bin + Vec3::Y * 1.16,
                vec3(2., 0.16, 1.17),
                CHARCOAL,
                PLASTER,
                CLOSE,
            );
        } else if spare > 4.7 {
            self.bench(vec3(inner, 0., rear + 1.52), 2.06);
        }
        if spare < 5.6 {
            return;
        }
        let shade = -hand * (half.x - 2.57);
        let at = vec3(shade, 0., half.y - 2.45);
        self.boxed_tree(at, 4.91 + 1.26 * self.r(0xb669), 0x16d);
        if spare > 8.4 && half.x > 9. {
            self.yard_lamp(vec3(hand * (half.x - 1.05), 0., half.y - 1.05));
        }
    }
}
