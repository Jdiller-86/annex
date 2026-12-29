//! Broad, unbroken street walls, fluted crowns, chamfered apartment
//! towers and wedge-topped offices. The podium is shared with the
//! ordinary street kit. Each occupied tier ends on a planned floor.
use super::*;

pub(super) enum Profile {
    Arcade,
    Lantern,
    Gallery,
    Prism,
}

impl Kit<'_> {
    /// A distinctive roof belongs near one local high point. Jitter the
    /// centres within their blocks so neighbouring streets need not line
    /// up. The result is independent of the order lots happen to grow in.
    fn highlight(&self, spacing: f32, radius: f32) -> bool {
        let p = self.parcel.pos / spacing;
        let cell = p.floor().as_ivec2();
        let seed = pair(cell.x, cell.y) ^ 0xab79d;
        let centre = glam::vec2(random(seed), random(seed ^ 0x173f)) * 0.54 + 0.23;
        (p - cell.as_vec2()).distance_squared(centre) < radius * radius
    }

    pub(super) fn profile(&self, b: Building) -> Option<Profile> {
        if !b.high || b.p.width < 10.2 || b.p.depth < 10.2 {
            return None;
        }
        // Reserve the corner office form for its open stair and lift.
        if self.family == Family::Contemporary && b.form == if b.commerce { 2 } else { 4 } {
            return None;
        }
        let choice = self.r(0x8112);
        let tall = b.p.floors >= 21;
        match self.family {
            Family::Heritage if tall && self.highlight(119., 0.114) => Some(Profile::Lantern),
            Family::Heritage if choice < 0.491 => Some(Profile::Arcade),
            Family::Heritage if choice < 0.539 => Some(Profile::Gallery),
            Family::Contemporary if tall && self.highlight(89., 0.162) => Some(Profile::Prism),
            Family::Contemporary if choice < 0.218 => Some(Profile::Gallery),
            Family::Contemporary if choice < 0.414 => Some(Profile::Arcade),
            Family::Garden if choice < 0.229 => Some(Profile::Gallery),
            Family::Garden if choice < 0.446 => Some(Profile::Arcade),
            _ => None,
        }
    }

    /// Keep a broad roof near the street. A pair of end bays project
    /// slightly beyond the parapet, or hold up an inset upper arcade.
    pub(super) fn arcade(&mut self, b: Building, top: Vec3, podium: u32, step: [f32; 2]) {
        let p = b.p;
        let levels = p.floors - podium;
        let trim = b.trim();
        let width = p.width * (0.951 - b.form as f32 * 0.016) * (0.708 + 0.33 * step[0]);
        let run = match b.family {
            Family::Heritage => 0.874,
            Family::Contemporary => 0.819,
            Family::Garden => 0.794,
        };
        let depth = p.depth * (run + (b.form % 3) as f32 * 0.027) * (0.672 + 0.386 * step[1]);
        let raised = self.r(1108) < 0.48;
        let upper = if raised { 2 + b.form as u32 % 4 } else { 0 };
        let shaft = (levels - upper) as f32 * p.floor_height;
        let wing = (width * (0.088 + 0.062 * self.r(1109))).max(1.44);
        let end = (depth * 0.132).clamp(1.66, 2.45);
        let paint = p
            .wall
            .lerp(trim, if self.r(1111) < 0.5 { 0.1 } else { 0.42 });
        self.block(top, vec3(width, shaft, depth), p.wall, b.material, FAR);
        let trim_y = top + Vec3::Y * shaft;
        let cap = trim_y + Vec3::Y * (upper as f32 * p.floor_height);
        let rise = match b.family {
            Family::Heritage if raised => 1.62,
            Family::Heritage => 0.89,
            Family::Garden => 0.37,
            Family::Contemporary => 2.46,
        };
        for side in [-1., 1.] {
            for back in [-1., 1.] {
                let a = top
                    + vec3(
                        side * (0.5 * width - wing * 0.34),
                        0.,
                        back * (0.5 * depth - end * 0.28),
                    );
                self.block(
                    a,
                    vec3(wing, shaft + rise, end),
                    paint,
                    b.material,
                    DISTRICT,
                );
                let coping = a + Vec3::Y * (shaft + rise - 0.08);
                self.block(
                    coping,
                    vec3(wing + 0.42, 0.36, end + 0.42),
                    trim,
                    PLASTER,
                    BLOCK,
                );
                if b.family == Family::Heritage {
                    self.block(
                        coping + Vec3::Y * 0.36,
                        vec3(wing * 0.73, 0.56, end * 0.71),
                        paint,
                        PLASTER,
                        STREET,
                    );
                }
            }
        }
        self.block(
            trim_y - Vec3::Y * 0.63,
            vec3(width + 0.78, 0.796, depth + 0.78),
            trim,
            PLASTER,
            DISTRICT,
        );
        if raised {
            let w = width * (0.64 + 0.13 * self.r(1113));
            let d = depth * (0.59 + 0.14 * self.r(1114));
            self.block(trim_y, vec3(w, cap.y - trim_y.y, d), paint, b.material, FAR);
            self.block(
                cap - Vec3::Y * 0.27,
                vec3(w + 0.79, 0.45, d + 0.79),
                trim,
                PLASTER,
                DISTRICT,
            );
            if self.r(1112) < 0.43 {
                let roof = cap + Vec3::Y * 0.178;
                self.piece(
                    Shape::Mansard,
                    roof,
                    vec3(w + 0.18, 2.23 + 2.19 * self.r(1116), d + 0.18),
                    p.tile,
                    SEAM,
                    DISTRICT,
                );
            }
        } else {
            let sign = if self.r(1115) > 0.5 { 1. } else { -1. };
            let head = cap + vec3(sign * 0.207 * width, 0.156, 0.126 * depth);
            let h = 2.59 + self.r(1118) * 2.74;
            let size = vec3(width * 0.355, h, depth * 0.423);
            self.block(head, size, p.tile, METAL, DISTRICT);
            self.block(
                head + Vec3::Y * h,
                vec3(size.x + 0.52, 0.32, size.z + 0.52),
                trim,
                PLASTER,
                BLOCK,
            );
            if b.family == Family::Garden {
                self.roof_garden(
                    cap + vec3(-sign * width * 0.33, 0.16, -depth * 0.21),
                    2.16,
                    2.19,
                );
            }
        }
        // A deep string course ties the four corners together.
        let band = (levels - upper) / 3;
        self.block(
            top + Vec3::Y * (band as f32 * p.floor_height - 0.39),
            vec3(width + 0.42, 0.54, depth + 0.42),
            trim,
            PLASTER,
            BLOCK,
        );
    }

    /// A masonry shaft with a deep, three-stage lantern and a copper
    /// finial. The piers on the lower shoulders end in paired pinnacles.
    pub(super) fn lantern_tower(&mut self, b: Building, top: Vec3, podium: u32) {
        let p = b.p;
        let levels = p.floors - podium;
        let upper = 3 + b.form as u32 % 5;
        let lower = (levels - upper) as f32 * p.floor_height;
        let w = p.width * (0.976 - 0.01 * b.form as f32);
        let d = p.depth * 0.911;
        let trim = b.trim().lerp(color(0xe8dfc5), 0.43);
        let shoulder = top + Vec3::Y * lower;
        let cap = shoulder + Vec3::Y * (upper as f32 * p.floor_height);
        let brass = p.accent.lerp(color(0xbc9056), 0.63);
        self.block(top, vec3(w, lower, d), p.wall, b.material, FAR);
        self.block(
            shoulder - Vec3::Y * 0.46,
            vec3(w + 0.85, 0.61, d + 0.85),
            trim,
            PLASTER,
            DISTRICT,
        );
        let tower = vec3(w * 0.659, cap.y - shoulder.y, d * 0.645);
        self.block(shoulder, tower, p.wall.lerp(trim, 0.29), b.material, FAR);
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let base = top + vec3(x * (0.5 * w - 0.927), 0., z * (0.5 * d - 0.91));
                self.block(
                    base,
                    vec3(2.48, lower + 2.35, 2.46),
                    trim,
                    PLASTER,
                    DISTRICT,
                );
                self.piece(
                    Shape::Hip,
                    base + Vec3::Y * (lower + 2.34),
                    vec3(2.72, 1.895, 2.72),
                    p.tile,
                    SEAM,
                    DISTRICT,
                );
                let rib =
                    shoulder + vec3(x * (0.5 * tower.x - 0.23), 0., z * (0.5 * tower.z - 0.23));
                self.block(rib, vec3(0.91, tower.y + 0.48, 0.91), trim, PLASTER, BLOCK);
            }
        }
        self.block(
            cap - Vec3::Y * 0.39,
            vec3(tower.x + 0.75, 0.71, tower.z + 0.75),
            brass,
            METAL,
            DISTRICT,
        );
        let lantern = cap + Vec3::Y * 0.316;
        let diameter = tower.x.min(tower.z).min(14.);
        let rise = (diameter * (1.348 + self.r(1133) * 0.72)).min(24.);
        let patina = match (self.r(1134) * 4.) as usize {
            0 => color(0x418582),
            1 => color(0x556055),
            2 => color(0x3c4c5a),
            _ => color(0x966738),
        };
        self.piece(
            Shape::Belfry,
            lantern,
            vec3(diameter, rise, diameter),
            patina,
            BELFRY,
            DISTRICT,
        );
        let mast = lantern + Vec3::Y * (rise - 0.12);
        let height = 3.75 + self.r(1135) * 8.68;
        self.block(mast, vec3(0.34, height, 0.34), brass, METAL, DISTRICT);
        self.block(
            mast + Vec3::Y * (height - 0.19),
            vec3(0.57, 0.86, 0.57),
            color(0xff6934),
            LIGHT,
            BLOCK,
        );
    }

    /// Gallery apartments put the main rooms around a clipped polygon,
    /// with a straight brick core on the inland side. Project the balcony
    /// slabs as one ring each so the shadow turns the curved corners.
    pub(super) fn gallery_tower(&mut self, b: Building, top: Vec3, podium: u32, step: [f32; 2]) {
        let p = b.p;
        let levels = p.floors - podium;
        let h = levels as f32 * p.floor_height;
        let w = p.width * (0.73 + 0.019 * b.form as f32) * (0.763 + step[0] * 0.264);
        let d = p.depth * (0.822 + 0.066 * self.r(1136)) * (0.744 + step[1] * 0.318);
        let trim = b.trim();
        let plan = top - Vec3::Z * (0.5 * (p.depth - d) - 0.77);
        let cap = plan + Vec3::Y * h;
        let core = top + Vec3::Z * (0.302 * p.depth);
        let shaft = match b.family {
            Family::Heritage => vec3(0.53 * w, h + 4.19, p.depth * 0.38),
            Family::Garden => vec3(0.412 * w, h + 1.18, p.depth * 0.29),
            Family::Contemporary => vec3(0.312 * w, h + 3.87, p.depth * 0.39),
        };
        let skin = if b.family == Family::Garden {
            p.wall.lerp(color(0x627c7d), 0.51)
        } else {
            p.wall
        };
        self.piece(Shape::Bay, plan, vec3(w, h, d), skin, 3.9, FAR);
        self.block(core, shaft, p.wall, b.material, FAR);
        self.block(
            core + Vec3::Y * shaft.y,
            vec3(shaft.x + 0.627, 0.412, shaft.z + 0.43),
            trim,
            PLASTER,
            DISTRICT,
        );
        let pitch = if b.commerce { 5 } else { 3 };
        let band = if b.commerce { 0.74 } else { 1.615 };
        for level in (pitch..levels).step_by(pitch as usize) {
            let high = level as f32 * p.floor_height;
            self.piece(
                Shape::Bay,
                plan + Vec3::Y * (high - 0.38),
                vec3(w + band, 0.443, d + band),
                trim,
                PLASTER,
                BLOCK,
            );
            if !b.commerce {
                let rail = if level % 2 == 0 {
                    b.p.accent
                } else {
                    DARK_GLASS
                };
                self.piece(
                    Shape::Bay,
                    plan + Vec3::Y * (high + 0.058),
                    vec3(w + band - 0.22, 0.87, d + band - 0.22),
                    rail,
                    GLASS,
                    STREET,
                );
            }
        }
        self.piece(
            Shape::Bay,
            cap - Vec3::Y * 0.41,
            vec3(w + 1.344, 0.65, d + 1.344),
            trim,
            PLASTER,
            DISTRICT,
        );
        let deck = cap + vec3(0., 0.233, -0.164 * d);
        let height = match b.family {
            Family::Heritage => 2.65,
            Family::Contemporary => 3.02 + self.r(1139) * 3.28,
            Family::Garden => 2.91,
        };
        let size = vec3(w * 0.565, height, d * 0.398);
        let material = if b.family == Family::Garden {
            ROOF_LIGHT
        } else {
            CURTAIN
        };
        self.block(deck, size, skin, material, DISTRICT);
        let roof = deck + Vec3::Y * size.y;
        if b.family == Family::Heritage {
            self.piece(
                Shape::Mansard,
                roof,
                vec3(size.x + 0.59, 5.78, size.z + 0.52),
                p.tile,
                SEAM,
                DISTRICT,
            );
            return;
        }
        if b.family == Family::Garden {
            self.piece(
                Shape::Gable,
                roof,
                vec3(size.x + 0.58, 1.92, size.z + 0.42),
                skin,
                ATRIUM,
                DISTRICT,
            );
            return;
        }
        self.block(
            roof,
            vec3(size.x + 1.07, 0.36, size.z + 0.93),
            trim,
            METAL,
            DISTRICT,
        );
    }

    /// A tall glazed blade with a broad inclined atrium. A lower service
    /// wing is shifted to one side to make a terrace at the change of floor.
    pub(super) fn prism_tower(&mut self, b: Building, top: Vec3, podium: u32) {
        let p = b.p;
        let levels = p.floors - podium;
        let low = (levels as f32 * (0.515 + 0.238 * self.r(1141))).round() * p.floor_height;
        let h = levels as f32 * p.floor_height;
        let sign = if self.r(1142) < 0.5 { -1. } else { 1. };
        let w = p.width * (0.628 + 0.023 * b.form as f32);
        let d = p.depth * 0.885;
        let blade = top + Vec3::X * sign * (p.width - w) * 0.45;
        let lip = b.trim();
        let dark = p.wall.lerp(color(0x183243), 0.593);
        let wing = top - Vec3::X * sign * (p.width * 0.5 - w * 0.234);
        let ledge = wing + Vec3::Y * low;
        self.block(wing, vec3(0.468 * w, low, d * 0.796), dark, OFFICE, FAR);
        self.block(
            ledge - Vec3::Y * 0.24,
            vec3(0.468 * w + 0.584, 0.44, d * 0.796 + 0.56),
            lip,
            PLASTER,
            DISTRICT,
        );
        self.block(blade, vec3(w, h, d), p.wall, CURTAIN, FAR);
        let cap = blade + Vec3::Y * h;
        let rise = (w * 0.74 + 4.13 * self.r(1146)).clamp(8.0, 21.45);
        let roof = self.parts.len();
        self.piece(
            Shape::ShedRoof,
            cap,
            vec3(w + 0.16, rise, d + 0.16),
            dark,
            ATRIUM,
            DISTRICT,
        );
        let turn = self.r(1143) < 0.5;
        if turn {
            self.parts[roof].data.origin[3] += std::f32::consts::PI;
        }
        let back = if turn { 1. } else { -1. };
        for side in [-1., 1.] {
            let edge = side * (w * 0.5 - 0.18);
            let fin = blade + vec3(edge, 0., back * 0.5 * d);
            self.block(
                fin,
                vec3(0.732, h + rise + 1.88, 0.88),
                lip,
                PLASTER,
                DISTRICT,
            );
            self.block(
                blade + vec3(edge, 0., -back * 0.5 * d),
                vec3(0.69, h + 1.2, 0.748),
                lip,
                METAL,
                DISTRICT,
            );
        }
        self.block(
            cap + vec3(0., rise - 0.23, back * d * 0.5),
            vec3(w + 0.58, 0.428, 0.68),
            lip,
            METAL,
            DISTRICT,
        );
        if b.form.is_multiple_of(2) {
            let at = cap + vec3(-sign * w * 0.29, rise + 0.197, back * d * 0.5);
            let height = 8.87 + self.r(1145) * 10.45;
            self.block(at, vec3(0.683, height * 0.39, 0.65), lip, METAL, DISTRICT);
            self.block(
                at + Vec3::Y * (height * 0.38),
                vec3(0.28, height * 0.62, 0.25),
                lip,
                METAL,
                DISTRICT,
            );
            self.block(
                at + Vec3::Y * (height - 0.08),
                vec3(0.52, 0.75, 0.51),
                color(0xfe5344),
                LIGHT,
                BLOCK,
            );
        }
    }
}
