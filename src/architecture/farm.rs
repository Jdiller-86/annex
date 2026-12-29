//! Metres in parcel space. The barn, side equipment, service lane and two
//! fields share their edges so adding another shed can't plant through it.
mod buildings;
mod fields;
#[cfg(test)]
mod tests;

use super::*;
use std::ops::Range;

const YARD: f32 = 0.12;
const HARDSTANDING: f32 = 11.05;
const GRAVEL: Vec3 = vec3(0.71, 0.63, 0.50);

impl Kit<'_> {
    pub(super) fn farm(&mut self, p: Plan, lot: &Lot) {
        let first = self.parts.len();
        let kind = lot.variant();
        let e = self.parcel.size * 0.5;
        let left = -e.x + 3.1 + self.r(1500) * 3.4;
        let road = -e.y + 2.1 + self.r(1501) * 1.15;
        let front = road + 5.25 + self.r(1502) * 1.8;
        let back = front + p.depth;
        let barn = vec3(left + p.width * 0.5, YARD, front + p.depth * 0.5);
        let side = left + p.width;
        let lane = side + 7.9..side + 12.2;
        let end = e.y - 1.95;
        let outer = lane.end + 0.65..e.x - 7.15;

        // Grass verges carry through to the kerb. Only the entrance is paved.
        let verge = match kind {
            0 | 3 => 0xa49e5b,
            2 => 0x978d55,
            _ => 0x83904d,
        };
        self.pad(color(verge) * (0.91 + self.r(1510) * 0.14), LAWN);
        let gate = if kind == 1 {
            barn.x - p.width * 0.25
        } else {
            barn.x
        };
        self.apron(gate, 6.4, YARD);
        self.hardstanding(gate - 3.2..gate + 3.2, -e.y..road, GRAVEL);
        self.hardstanding(left - 1.35..lane.end, road..back + 2.3, GRAVEL);
        self.farmyard(barn, p, lot);
        let start = self.outbuildings(outer.clone(), road, barn, p, lot);

        // A pair of wheel tracks runs straight off the apron into the headland.
        for x in [lane.start + 1.22, lane.end - 1.22] {
            let z = back + 2.3;
            self.block(
                vec3(x, 0., (z + end) * 0.5),
                vec3(0.63, 0.015, end - z),
                color(0x9c855e),
                LAWN,
                STREET,
            );
        }
        self.plant_field(-e.x + 1.42..lane.start - 0.65, back + 3.6..end, kind, 0);
        self.plant_field(outer, start..end, kind, 1);

        let leaf = color(0x526935) * (0.93 + self.r(1521) * 0.19);
        for (a, b) in [(-e.x + 1., gate - 3.6), (gate + 3.6, e.x - 1.)] {
            self.block(
                vec3((a + b) * 0.5, 0., -e.y + 0.83),
                vec3(b - a, 0.76 + 0.38 * self.r(1523), 0.82),
                leaf,
                HEDGE,
                STREET,
            );
        }
        self.block(
            vec3(0., 0., e.y - 0.75),
            vec3(e.x * 2. - 1.5, 1.23, 0.87),
            leaf,
            HEDGE,
            STREET,
        );
        // Leave the windbreak its own strip, including space for the crowns.
        for j in 0..6 {
            self.tree(
                e.x - 3.72 + self.r(2230 + j) * 0.48,
                -e.y + 5.2 + j as f32 * (e.y * 2. - 11.6) / 5. + self.r(2270 + j) * 1.2,
                6.2 + 2.5 * self.r(250 + j),
                224 + j,
            );
        }

        // These forms are laterally symmetric. Mirror their positions together
        // so the driveway, loading doors and crop access stay aligned.
        if self.r(1535) < 0.5 {
            let axis = self.parcel.along();
            for part in &mut self.parts[first..] {
                let p = glam::vec2(part.data.origin[0], part.data.origin[2]);
                let reflected = p - 2. * axis * (p - self.parcel.pos).dot(axis);
                part.data.origin[0] = reflected.x;
                part.data.origin[2] = reflected.y;
            }
        }
    }

    fn hardstanding(&mut self, x: Range<f32>, z: Range<f32>, tint: Vec3) {
        self.block(
            vec3((x.start + x.end) * 0.5, 0., (z.start + z.end) * 0.5),
            vec3(x.end - x.start, YARD, z.end - z.start),
            tint,
            HARDSTANDING,
            DISTRICT,
        );
        self.parts.last_mut().unwrap().mount = Mount::Paint;
    }

    // Return the first plantable depth across the lane. At low density the
    // second field can run right up to the front hedge.
    fn outbuildings(&mut self, x: Range<f32>, road: f32, barn: Vec3, p: Plan, lot: &Lot) -> f32 {
        let kind = lot.variant();
        let tunnels = match kind {
            4 => lot.stage + 1,
            1 if lot.stage > 1 => lot.stage - 1,
            0 | 3 if lot.stage > 1 => 0,
            _ => return road + 0.68,
        };
        let available = x.end - x.start;
        let span = if tunnels > 0 {
            (5.94 * tunnels as f32).min(available)
        } else {
            11.85 + self.r(1511) * 2.75
        };
        let a = x.start + (available - span) * self.r(1512);
        let front = barn.z - p.depth * 0.5 - 0.8 + self.r(1513) * 2.5;
        let depth = p.depth * (0.77 + self.r(1514) * 0.37);
        let back = front + depth;
        self.hardstanding(x.start - 0.65..a + span, road..front, GRAVEL);
        self.hardstanding(a..a + span, front..back, color(0xa79370));

        if tunnels > 0 {
            let pitch = span / tunnels as f32;
            let width = pitch - 0.68;
            for j in 0..tunnels {
                let cx = a + (j as f32 + 0.5) * pitch;
                let base = vec3(cx, YARD, (front + back) * 0.5);
                let length = depth - 1.1;
                self.block(
                    base,
                    vec3(width, 0.54, length),
                    color(0x897c5e),
                    PAVEMENT,
                    BLOCK,
                );
                self.piece(
                    Shape::Tunnel,
                    base + Vec3::Y * 0.54,
                    vec3(width, 2.58, length),
                    color(0xc4ded9) * (0.94 + 0.08 * self.r(962 + j as u32)),
                    15.8,
                    BLOCK,
                );
                self.block(
                    base - Vec3::Z * (length * 0.5 + 0.052),
                    vec3(1.53, 2.34, 0.12),
                    STEEL,
                    ROLLER,
                    STREET,
                );
            }
        } else {
            let shed = vec3(a + span * 0.5, YARD, (front + back) * 0.5);
            self.block(
                shed,
                vec3(span - 1.4, 3.64, depth - 1.4),
                p.wall.lerp(STEEL, 0.27),
                SHED,
                BLOCK,
            );
            self.front_gable(
                shed + Vec3::Y * 3.64,
                vec3(span - 0.65, 2.12, depth - 0.58),
                p.tile.lerp(CHARCOAL, 0.31),
                SEAM,
                BLOCK,
            );
            self.block(
                vec3(shed.x, YARD, front + 0.63),
                vec3(6.74, 3.28, 0.15),
                CHARCOAL,
                ROLLER,
                STREET,
            );
        }
        back + 1.4
    }
}
