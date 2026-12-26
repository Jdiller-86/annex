use super::*;

impl Kit<'_> {
    /// A projecting brick tower climbs past a lower, tiled main hall.
    /// Both wings rise from the same podium. Windows, courses and balconies
    /// share the floor grid even where the two roofs meet.
    pub(super) fn masonry(&mut self, b: Building, top: Vec3) {
        let p = b.p;
        let stories = p.floors - (top.y / p.floor_height).round() as u32;
        let height = stories as f32 * p.floor_height;
        let trim = b.trim();
        let (w, d) = (p.width * 0.973, p.depth * 0.857);
        let hand = if self.r(259) < 0.5 { -1. } else { 1. };
        let span = w * (0.32 + 0.046 * b.form as f32);
        let offset = match b.form % 3 {
            0 => 0.,
            1 => 0.43,
            _ => 0.29,
        } * (w - span)
            * hand;
        let tower = top + vec3(offset, 0., -p.depth * 0.085);
        let depth = p.depth * 0.82;
        let face = tower - Vec3::Z * depth * 0.5;
        let lower = top + Vec3::Z * p.depth * 0.068;
        let drop = if b.high {
            (stories as f32 * (0.17 + 0.18 * self.r(260))).round()
        } else {
            1. + f32::from(stories > 4 && b.form.is_multiple_of(2))
        };
        let shoulders = height - drop * p.floor_height;
        let eave = lower + Vec3::Y * shoulders;
        let roof = tower + Vec3::Y * height;
        self.block(lower, vec3(w, shoulders, d), p.wall, b.material, FAR);
        self.block(
            tower,
            vec3(span, height, depth),
            p.wall.lerp(trim, 0.15),
            b.material,
            FAR,
        );
        let reveal = trim.lerp(p.wall, 0.25);
        for side in [-1., 1.] {
            let pier = lower + vec3(side * (0.5 * w - 0.23), 0., -d * 0.5);
            self.block(pier, vec3(0.47, shoulders, 0.43), reveal, PLASTER, BLOCK);
            let edge = face + Vec3::X * (side * (0.5 * span - 0.17));
            self.block(edge, vec3(0.39, height, 0.56), trim, PLASTER, BLOCK);
            self.block(edge, vec3(0.52, 0.77, 0.67), reveal, PLASTER, CLOSE);
        }
        self.block(
            eave - Vec3::Y * 0.34,
            vec3(w + 0.69, 0.35, d + 0.69),
            trim,
            PLASTER,
            BLOCK,
        );
        let pitch = (d * 0.19).min(2.85);
        self.piece(
            Shape::Hip,
            eave,
            vec3(w + 0.74, pitch, d + 0.72),
            p.tile,
            SHINGLE,
            DISTRICT,
        );
        let crown = vec3(span + 0.61, (span * 0.42).min(5.48), depth + 0.66);
        self.block(
            roof - Vec3::Y * 0.43,
            vec3(span + 0.57, 0.44, depth + 0.61),
            trim,
            PLASTER,
            DISTRICT,
        );
        if !b.high && b.form.is_multiple_of(2) {
            self.front_gable(roof, crown, p.tile, SHINGLE, FAR);
            let front = roof - Vec3::Z * (crown.z * 0.5 + 0.03);
            self.front_gable(
                front,
                vec3(span - 0.18, crown.y * 0.91, 0.08),
                reveal,
                PLASTER,
                STREET,
            );
            self.block(
                front + vec3(0., 0.37, -0.05),
                vec3(span * 0.26, crown.y * 0.35, 0.12),
                DARK_GLASS,
                GLASS,
                STREET,
            );
        } else {
            self.piece(Shape::Hip, roof, crown, p.tile, SEAM, FAR);
            if b.high && b.form % 3 != 1 {
                let bell = roof + Vec3::Y * (crown.y - 1.44);
                let rise = if b.form.is_multiple_of(3) { 5.32 } else { 3.45 };
                self.block(
                    bell,
                    vec3(span * 0.43, rise, depth * 0.27),
                    trim,
                    OFFICE,
                    DISTRICT,
                );
                self.piece(
                    Shape::Hip,
                    bell + Vec3::Y * rise,
                    vec3(span * 0.43 + 0.76, rise * 0.91, depth * 0.27 + 0.72),
                    p.tile,
                    SEAM,
                    DISTRICT,
                );
                if b.form.is_multiple_of(3) {
                    let mast = bell + Vec3::Y * (rise * 1.89);
                    self.block(mast, vec3(0.27, 4.62, 0.27), COPPER, METAL, BLOCK);
                    self.block(
                        mast + Vec3::Y * 4.61,
                        vec3(0.43, 0.53, 0.43),
                        color(0xffad42),
                        LIGHT,
                        BLOCK,
                    );
                }
            }
        }
        let stride = if b.high { 3 } else { 2 };
        for floor in (1..stories).step_by(stride) {
            let at = face + Vec3::Y * (floor as f32 * p.floor_height);
            if b.commerce {
                self.block(
                    at - Vec3::Y * 0.16,
                    vec3(span + 0.23, 0.29, 0.92),
                    trim,
                    PLASTER,
                    STREET,
                );
            } else {
                self.balcony(b, at, span * (0.52 + 0.096 * b.wealth as f32));
            }
        }
    }

    /// Each successive wing withdraws from the street by a full planting
    /// bed. The opposite flank steps in or out according to the address.
    pub(super) fn garden_steps(&mut self, b: Building, top: Vec3) {
        let p = b.p;
        let levels = p.floors - (top.y / p.floor_height).round() as u32;
        let count = if b.high {
            3 + (b.form % 2) as u32
        } else {
            2 + u32::from(levels >= 5 && b.form.is_multiple_of(2))
        };
        let lean = [-0.44, 0.22, 0., 0.44, -0.22, 0.33, -0.37, 0.1, -0.1][b.form];
        let trim = b.trim();
        let wood = color(0x995d35).lerp(color(0xd19656), self.r(621));
        let leaf = color(0x4b783d).lerp(color(0x8aa342), self.r(622));
        let inset = p.width * (0.19 + 0.035 * b.form as f32);
        let retreat = p.depth * (0.33 + 0.036 * (b.form % 4) as f32);
        let mut start = 0;
        for i in 0..count {
            let f = i as f32 / (count - 1) as f32;
            let end = ((i + 1) * levels).div_ceil(count);
            let h = (end - start) as f32 * p.floor_height;
            let w = p.width * 0.96 - inset * f;
            let d = p.depth * 0.96 - retreat * f;
            let base = top
                + vec3(
                    inset * f * lean,
                    start as f32 * p.floor_height,
                    retreat * f * 0.5,
                );
            let face = base - Vec3::Z * d * 0.5;
            let roof = base + Vec3::Y * h;
            let parapet = roof - Vec3::Y * 0.24;
            let last = i + 1 == count;
            let paint = p.wall.lerp(trim, 0.37 * f);
            self.block(base, vec3(w, h, d), paint, b.material, FAR);
            self.block(
                parapet,
                vec3(w + 0.84, 0.39, d + 0.83),
                trim,
                PLASTER,
                DISTRICT,
            );
            let edge = face + Vec3::Y * (h + 0.14);
            let step = retreat / (count - 1) as f32;
            let bed = (step * 0.59).min(1.58);
            let planting = bed * 0.5 - 0.19;
            self.block(
                edge + Vec3::Z * planting,
                vec3(w - 0.48, 0.88 + f * 0.35, bed),
                leaf,
                HEDGE,
                BLOCK,
            );
            let hand = if lean < 0. { 1. } else { -1. };
            if last || (i == 0 && b.high) {
                // Keep the crown outside the next setback, even on a shallow
                // avenue plot. The root is buried in the raised trough.
                let q = edge + vec3(hand * w * 0.27, 0.68 + f * 0.35, planting);
                let clearance = if last {
                    // Front edge of the pavilion eave.
                    0.40 * d - 0.755
                } else {
                    // On narrow ledges grow below the next projecting balcony.
                    step - 0.55
                } - planting;
                let mut h = (3.01 + self.r(676 + i) * 1.62).min(clearance / 0.38);
                if !last && h * 0.38 > step - planting - 1.21 {
                    h = h.min(p.floor_height - 0.89);
                }
                self.tree_at(q, h, 684 + i);
            }
            let screen = face + Vec3::X * (hand * (0.5 * w - 0.67));
            self.block(screen, vec3(1.29, h, 0.51), wood, TIMBER, STREET);
            if !b.commerce {
                self.block(
                    screen - Vec3::Z * 0.26,
                    vec3(0.18, h, 0.38),
                    trim,
                    PLASTER,
                    CLOSE,
                );
            }
            if last {
                let q = roof + vec3(-0.12 * w * hand, 0.14, 0.13 * d);
                let span = w * (0.46 + 0.11 * self.r(651));
                let range = if b.high { DISTRICT } else { BLOCK };
                self.block(q, vec3(span, 1.76, 0.46 * d), wood, TIMBER, range);
                self.piece(
                    if b.form.is_multiple_of(3) {
                        Shape::Gable
                    } else {
                        Shape::Hip
                    },
                    q + Vec3::Y * 1.76,
                    vec3(span + 1.59, 1.46, 0.46 * d + 1.51),
                    p.tile,
                    SEAM,
                    range,
                );
                self.block(
                    q - Vec3::Z * (0.23 * d),
                    vec3(span * 0.68, 1.56, 0.18),
                    DARK_GLASS,
                    GLASS,
                    STREET,
                );
            }
            let stride = if b.commerce && b.high {
                4
            } else if b.commerce {
                3
            } else {
                2
            };
            for floor in (1..end - start).step_by(stride) {
                let beam = face + vec3(-hand * 0.078 * w, floor as f32 * p.floor_height, -0.49);
                let span = w * (0.40 + 0.116 * b.wealth as f32);
                self.block(beam, vec3(span, 0.19, 1.38), trim, PLASTER, STREET);
                if !b.commerce {
                    self.block(
                        beam + vec3(0., 0.18, -0.47),
                        vec3(span, 0.86, 0.43),
                        leaf * 0.87,
                        HEDGE,
                        STREET,
                    );
                }
            }
            start = end;
        }
    }
}
