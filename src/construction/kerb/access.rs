//! A pavement can be substantially higher than a garden on the downhill
//! side of a street. Find how much of the adjoining path can take up the
//! change. Keep a turning space at the porch and a clear side entrance.
use super::*;
use std::ops::Range;

const MAX_RISE: f32 = 0.176;
const PITCH: f32 = 0.307;

impl Entry {
    pub(super) fn fit(
        self,
        land: &Land,
        road: &[Section],
        parts: &mut Vec<Piece>,
        range: Range<usize>,
    ) -> Piece {
        let drive = self.template.mount == Mount::Drive;
        let mut depth = self.depth;
        let mut end = self.lawn(land, depth) + self.top;
        let grade = |h: Vec2| (h - self.y).abs().max_element();
        let severe = grade(end) > depth * if drive { 0.164 } else { 0.204 };
        if severe
            && (drive || self.template.mount == Mount::Walk)
            && let Some(id) = range.clone().find(|&id| self.meets(&parts[id]))
        {
            let room = self.room(&parts[range.clone()], &parts[id]);
            let mut reach = depth;
            // Extending the ramp downhill changes the required rise.
            // Retrace the new end on each pass, stopping before any door.
            for _ in 0..10 {
                let desired = if drive {
                    grade(end) / 0.17
                } else {
                    (1. + (grade(end) / MAX_RISE).ceil()) * PITCH
                };
                let further = desired.min(room);
                if further <= reach + 0.035 {
                    break;
                }
                reach = further;
                end = self.lawn(land, reach) + self.top;
            }
            if reach > depth {
                self.shorten(land, &mut parts[id], reach - depth);
                depth = reach;
            }
        }

        if drive && depth > self.depth {
            self.park(land, &mut parts[range], depth, end);
        }
        if self.template.mount == Mount::Walk && severe {
            let rises = (grade(end) / MAX_RISE).ceil().max(2.) as u32;
            // Fit a level tread at either end of the run. Its two sides
            // retain the measured crossfall, including on a cambered street.
            let pitch = depth / (rises + 1) as f32;
            for i in 1..=rises {
                let h = self.y.lerp(end, i as f32 / rises as f32);
                let a = i as f32 * pitch;
                parts.push(self.panel(land, a..a + pitch, h, h, TREAD));
            }
            if rises >= 3 && self.width > 1. {
                self.rails(land, parts, end, rises, pitch);
            }
            self.threshold(land, road, parts, pitch, self.y, TREAD)
        } else {
            let finish = if drive || self.template.data.color[0] < 0.39 {
                DRIVE
            } else {
                JOIN
            };
            self.threshold(land, road, parts, depth, end, finish)
        }
    }

    fn meets(self, p: &Piece) -> bool {
        let [w, _, d, k] = p.data.scale;
        if k != crate::architecture::PAVEMENT || !p.draped() || (w - self.width).abs() > 0.01 {
            return false;
        }
        let at = self.local(p);
        at.x.abs() < 0.01 && (at.y - d * 0.5 - self.depth).abs() < 0.025
    }

    fn room(self, parts: &[Piece], walk: &Piece) -> f32 {
        let drive = self.template.mount == Mount::Drive;
        let mut limit = (self.depth + walk.data.scale[2] - 0.12).min(if drive { 10. } else { 6.7 });
        for other in parts {
            if std::ptr::eq(other, walk) {
                continue;
            }
            let [w, _, d, k] = other.data.scale;
            if !matches!(other.mount, Mount::Porch | Mount::Tread | Mount::Landing)
                && !(k == crate::architecture::PAVEMENT
                    && other.draped()
                    && other.mount != Mount::Plot)
            {
                continue;
            }
            let at = self.local(other);
            if at.x.abs() <= (w + self.width) * 0.5 + 0.025 && at.y > self.depth {
                // Stop before a perpendicular strip joining a shared walk.
                limit = limit.min(at.y - d * 0.5 - 0.18);
            }
        }
        limit
    }

    fn shorten(self, land: &Land, walk: &mut Piece, amount: f32) {
        let [x, y, z, yaw] = walk.data.origin;
        let at = vec2(x, z);
        let pos = at + self.axis.perp() * (amount * 0.5);
        let top = land.height(pos) + (y - land.height(at));
        walk.data.origin = world(pos, top).extend(yaw).to_array();
        walk.data.scale[2] -= amount;
    }

    fn rails(self, land: &Land, parts: &mut Vec<Piece>, end: Vec2, rises: u32, pitch: f32) {
        let start = 0.5 * pitch;
        let run = rises as f32 * pitch;
        let intervals = (run / 1.32).ceil().max(1.) as u32;
        let hand = vec3(0.176, 0.19, 0.206);
        let yaw = self.template.data.origin[3];
        let mut rail = |at: Vec2, y: f32, size: Vec3, slope: f32| {
            parts.push(Piece::new(
                Shape::Box,
                Instance::new(world(at, y), size, yaw, 4.9, hand, slope),
                449.,
            ));
            parts.last_mut().unwrap().mount = Mount::Walk;
        };
        for side in [-1., 1.] {
            if side > 0. && self.width < 1.45 {
                continue;
            }
            let x = side * (self.width * 0.5 - 0.07);
            let project = |pair: Vec2| pair.x + (pair.y - pair.x) * (0.5 + x / self.width);
            let a = project(self.y);
            let b = project(end);
            let grade = (b - a) / run;
            for i in 0..=intervals {
                let d = run * i as f32 / intervals as f32;
                let at = self.at(x, start + d);
                let y = a + d * grade;
                let low = land.height(at).min(y) - 0.026;
                rail(at, low, vec3(0.051, y + 0.913 - low, 0.051), 0.);
            }
            let mid = self.at(x, start + 0.5 * run);
            for (h, w) in [(0.89, 0.062), (0.452, 0.031)] {
                rail(mid, (a + b) * 0.5 + h, vec3(w, w, run + 0.094), grade);
            }
        }
    }

    /// Both axles belong to the new ramp, even if one straddles its end.
    /// Sample each wheel so a crossfall doesn't lift one side of the car.
    fn park(self, land: &Land, parts: &mut [Piece], depth: f32, end: Vec2) {
        for p in parts {
            if !matches!(p.shape, Shape::Sedan | Shape::Estate | Shape::Delivery)
                || p.data.scale[3] != 14.
            {
                continue;
            }
            let center = self.local(p);
            let [w, _, d, _] = p.data.scale;
            let axle = p.shape.axle() * d;
            if center.x.abs() > 0.03 || center.y - axle > depth || center.y < self.depth {
                continue;
            }
            let x = w * 0.445;
            let wheel = |x: f32, z: f32| {
                let at = center + vec2(x, z);
                if at.y > depth {
                    return land.height(self.at(at.x, at.y)) + self.top;
                }
                // The top of a panel uses the same diagonal as Geometry::block.
                let u = at.x / self.width + 0.5;
                let v = at.y / depth;
                self.y.x
                    + u * (self.y.y - self.y.x)
                    + v * (end.x - self.y.x)
                    + u.min(v) * (end.y - end.x - self.y.y + self.y.x)
            };
            let a = vec2(wheel(-x, -axle), wheel(x, -axle));
            let b = vec2(wheel(-x, axle), wheel(x, axle));
            let across = 0.5 * ((a.y - a.x) + (b.y - b.x)) / (2. * x);
            let along = (b - a).element_sum() / (4. * axle);
            // Two signed 12-bit slopes, exactly representable in a float.
            let pack = |v: f32| (v.clamp(-1., 1.) * 2047.).round() + 2048.;
            p.data.color[3] = pack(across) + pack(along) * 4096.;
            p.data.origin[1] = (a + b).element_sum() * 0.25 + 0.009;
            p.data.scale[3] = 14.005;
            p.set_draped(false);
        }
    }
}
