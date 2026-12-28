use super::*;

mod freight;
mod processing;

const SAFETY: Vec3 = vec3(0.91, 0.66, 0.22);

#[cfg(test)]
mod tests;

impl Kit<'_> {
    pub(super) fn stack(&mut self, x: f32, z: f32, h: f32) {
        let p = vec3(x, 0., z);
        self.tube(p, 1.48, h, STEEL, METAL, FAR);
        for y in [0.64, 0.77, 0.90] {
            self.tube(
                p + Vec3::Y * h * y,
                1.53,
                0.062 * h,
                color(0xb95d45),
                PLASTER,
                BLOCK,
            );
        }
        self.tube(p + Vec3::Y * h, 1.69, 0.32, CHARCOAL, METAL, BLOCK);
    }

    pub(super) fn tank(&mut self, x: f32, z: f32, w: f32, h: f32) {
        let p = vec3(x, 0., z);
        self.tube(p, w, h, STONE, TANK, FAR);
        for y in [0.12, 0.84, 1.] {
            self.tube(p + Vec3::Y * y * h, w + 0.09, 0.17, STEEL, METAL, STREET);
        }
        self.tube(p + Vec3::Y * h, w * 0.54, 0.32, CHARCOAL, METAL, BLOCK);
        self.block(
            p + Vec3::Z * (w * 0.5),
            vec3(0.19, h + 0.6, 0.17),
            CHARCOAL,
            METAL,
            CLOSE,
        );
    }

    pub(super) fn factory(&mut self, p: Plan, lot: &Lot) {
        let e = self.parcel.size * 0.5;
        let yard = color(0x727370).lerp(color(0x999488), self.r(73));
        self.pad(yard, PAVEMENT);
        if self.r(74) > 0.38 {
            self.block(
                vec3(0., 0., e.y - 0.16),
                vec3(2. * e.x - 0.56, 1.15, 0.21),
                yard * 0.86,
                PLASTER,
                STREET,
            );
        }

        match lot.variant() {
            0 => self.docks(p, lot),
            1 => self.depot(p, lot),
            2 => self.mill(p, lot),
            3 => self.workshops(p, lot),
            _ => self.foundry(p, lot),
        }
    }

    /// Lay out the handling equipment on either side of the works. Keep the
    /// same handedness when the building grows or the business changes hands.
    fn service_side(&self) -> f32 {
        if self.r(183) < 0.5 { -1. } else { 1. }
    }

    // Match the OFFICE shader's bay spacing. Cover one complete window with
    // the door surround, even on sites with an even number of windows.
    fn office_door(&mut self, face: Vec3, w: f32, h: f32, offset: f32, paint: Vec3) {
        let bay = w / (w / 2.12).round();
        let level = h / (h / 3.7).round();
        let x = ((w * 0.5 + offset) / bay).floor() * bay + 0.5 * (bay - w);
        self.staff_door(face + Vec3::X * x, paint, bay * 0.91, level * 0.92);
    }

    pub(super) fn staff_door(&mut self, face: Vec3, paint: Vec3, width: f32, height: f32) {
        self.block(
            face - Vec3::Z * 0.08,
            vec3(width, height, 0.25),
            CHARCOAL.lerp(paint, 0.22),
            METAL,
            STREET,
        );
        self.block(
            face - Vec3::Z * 0.20,
            vec3(1.36, 2.52, 0.16),
            paint,
            DOOR,
            STREET,
        );
        self.block(
            face + vec3(0., 2.76, -0.53),
            vec3(2.18, 0.16, 1.21),
            paint,
            METAL,
            STREET,
        );
        self.block(
            face + vec3(0., 2.68, -0.88),
            vec3(0.91, 0.082, 0.16),
            WHITE,
            LIGHT,
            CLOSE,
        );
    }

    // A dock-height shutter gets a concrete sill and rubber buffers. At-grade
    // doors take vans directly and have a pair of impact posts instead.
    fn loading_bay(&mut self, face: Vec3, shutter: Vec3, raised: bool) {
        let sill = if raised { 0.94 } else { 0.04 };
        self.block(
            face - Vec3::Z * 0.13,
            vec3(3.99, 4.12, 0.38),
            CHARCOAL,
            PLASTER,
            BLOCK,
        );
        self.block(
            face + vec3(0., sill, -0.34),
            vec3(3.52, 3.91 - sill, 0.18),
            shutter,
            ROLLER,
            BLOCK,
        );
        if raised {
            self.block(
                face - Vec3::Z * 0.37,
                vec3(4., sill, 0.89),
                STEEL,
                PLASTER,
                STREET,
            );
        }
        for side in [-1., 1.] {
            if raised {
                self.block(
                    face + vec3(side * 1.52, 0.22, -0.85),
                    vec3(0.34, 0.76, 0.18),
                    CHARCOAL * 0.55,
                    PLASTER,
                    CLOSE,
                );
            } else {
                self.block(
                    face + vec3(side * 1.91, 0., -0.81),
                    vec3(0.18, 1.05, 0.18),
                    SAFETY,
                    METAL,
                    CLOSE,
                );
            }
        }
    }

    fn guide_lines(&mut self, face: Vec3, half: f32) {
        let distance = face.z + 0.5 * self.parcel.size.y - 0.64;
        for side in [-1., 1.] {
            let line = face + vec3(side * half, 0., -0.26 - 0.5 * distance);
            self.block(line, vec3(0.105, 0.009, distance), SAFETY, PLASTER, STREET);
        }
    }

    fn dock_canopy(&mut self, face: Vec3, width: f32, paint: Vec3) {
        self.block(
            face + vec3(0., 4.14, -1.02),
            vec3(width, 0.23, 2.32),
            CHARCOAL,
            SEAM,
            BLOCK,
        );
        self.block(
            face + vec3(0., 4.1, -2.18),
            vec3(width + 0.05, 0.34, 0.14),
            paint,
            METAL,
            STREET,
        );
        for side in [-1., 1.] {
            self.block(
                face + vec3(side * width * 0.29, 4.06, -1.8),
                vec3((width * 0.25).min(2.1), 0.09, 0.17),
                WHITE,
                LIGHT,
                CLOSE,
            );
        }
    }

    /// A glazed ridge light with a folded metal cap. Sink the glazing into
    /// the slopes so the monitor stays seated for different roof pitches.
    fn monitor(&mut self, ridge: Vec3, width: f32, depth: f32) {
        self.block(
            ridge - Vec3::Y * 0.72,
            vec3(width, 1.52, depth),
            DARK_GLASS,
            GLASS,
            BLOCK,
        );
        self.block(
            ridge + Vec3::Y * 0.76,
            vec3(width + 0.34, 0.17, depth + 0.37),
            STEEL,
            SEAM,
            BLOCK,
        );
        for t in [-0.25, 0., 0.25] {
            self.block(
                ridge + vec3(t * width, -0.62, 0.),
                vec3(0.115, 1.44, depth + 0.07),
                STEEL,
                METAL,
                CLOSE,
            );
        }
    }
}
