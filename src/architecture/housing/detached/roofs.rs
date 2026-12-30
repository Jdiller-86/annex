//! Secondary volumes on sloping roofs. Measure the intersection against
//! the supporting pitch before positioning a wall, flue or dormer.
use super::*;

impl Kit<'_> {
    pub(super) fn corner_bay(&mut self, home: House, bay: f32, rise: f32) {
        let across = home.p.width - bay;
        let diameter = (bay + 0.16).max(2.64).min(across - 0.46);
        let at = home.front
            + vec3(
                -home.side * across * 0.5,
                0.,
                diameter * 0.5 - home.projection,
            );
        // Carry the transom over the eave. The rear of the cap beds into
        // the hip, leaving the original outline intact at long range.
        let head = home.wall_top() + 0.93 + 0.36 * self.r(1142);
        self.piece(
            Shape::Bay,
            at,
            vec3(diameter, head, diameter),
            home.p.wall,
            ORIEL,
            HOUSE_ROOF,
        );
        self.parts.last_mut().unwrap().mount = Mount::Projection;
        let span = diameter + 0.53;
        let height = (span * (0.83 + 0.54 * self.r(1141))).max(rise + 0.18);
        let metal = match self.r(1143) {
            t if t < 0.28 => color(0x417567),
            t if t < 0.49 => color(0x344159),
            _ => home.p.tile * 0.855,
        };
        self.piece(
            Shape::Turret,
            at + Vec3::Y * (head - 0.016),
            vec3(span, height, span),
            metal,
            STEEPLE,
            HOUSE_ROOF,
        );
    }

    pub(super) fn chimney(&mut self, home: House, eave: Vec3, size: Vec3, roof: Shape) {
        // A stack runs up the side of the hearth room. The return and
        // dormer cheeks occupy the street pitch, so keep its flue in
        // the back half of the roof, outside the central skylight strip.
        let hearth = home.design.hearth();
        let flank = if hearth.x < 0. { -1. } else { 1. };
        let dx = home.side * flank * home.p.width * (hearth.x.abs() + 0.069).clamp(0.254, 0.364);
        let dz = home.p.depth * (hearth.y + 0.049).clamp(0.113, 0.26);
        let at = eave + vec3(dx, -0.04, dz);
        let width = 0.82 + 0.23 * self.r(842);
        // Sample the point nearest the ridge. Follow the exact breaks
        // in the mesh even at the clipped ends of a half-hipped roof.
        let x = (dx.abs() - 0.5 * width).max(0.) / size.x;
        let z = (dz - 0.374).max(0.) / size.z;
        let level = match roof {
            Shape::Gable if home.roof == Roof::Front => 1. - 2. * x,
            Shape::Jerkinhead => (1. - 2. * x).min(0.629 + (0.5 - z) * 0.371 / 0.158),
            Shape::Dutch => {
                if x <= 0.341 {
                    1. - 2. * z
                } else {
                    (1. - 2. * z).min((0.5 - x) * 0.462 / 0.159)
                }
            }
            Shape::Hip => (1. - 2. * z).min((0.5 - x) / 0.31),
            Shape::Gambrel => (1. - z * 0.32 / 0.34).min((0.5 - z) * 0.68 / 0.16),
            Shape::ShedRoof => (0.5 - z).max(0.1),
            Shape::Saltbox => (0.5 - z) / 0.661,
            Shape::Mansard => 1f32.min(0.68 + (0.389 - x.max(z)) * 0.32 / 0.144),
            _ => 1. - 2. * z,
        };
        let height = size.y * level + 0.60 + 0.73 * self.r(843);
        let brick = color(0x8b4030).lerp(color(0xc58b69), self.r(844));
        self.block(at, vec3(width, height, 0.748), brick, CHIMNEY, HOUSE_ROOF);
        self.piece(
            Shape::ChimneyCap,
            at + Vec3::Y * (height - 0.01),
            vec3(width + 0.21, 0.558, 0.94),
            brick,
            POTS,
            CLOSE,
        );
    }

    pub(super) fn dormers(
        &mut self,
        home: House,
        eave: Vec3,
        size: Vec3,
        roof: Shape,
        finish: f32,
    ) {
        let (w, rise) = (home.p.width, size.y);
        let shed = roof == Shape::Gambrel;
        let count = if shed || w < 7.53 {
            1
        } else if w > 12.03 && self.r(801) > 0.44 {
            3
        } else {
            2
        };
        let width = if shed {
            w * (0.425 + 0.148 * self.r(18))
        } else {
            (w * 0.247).clamp(1.68, 2.37)
        };
        // Cross-sections in mesh.rs reach 68% of the gambrel rise
        // at 16% of its run. Sink the cheeks and sill into that slope.
        let inset = if shed { 0.063 } else { 0.106 };
        let sill = rise * inset * if shed { 0.68 / 0.16 } else { 2. };
        let cap_rise = if shed { 0.24 } else { 0.38 * width };
        let height = (sill + 1.64).min(0.944 * rise - cap_rise);
        let spacing = w * if count == 3 { 0.298 } else { 0.437 };
        let depth = size.z * (0.47 - inset);
        let tint = home.p.wall.lerp(home.trim, 0.58);
        for j in 0..count {
            let x = (j as f32 - (count - 1) as f32 * 0.5) * spacing;
            let at = eave + vec3(x, 0., (inset - 0.5) * size.z);
            self.block(
                at + Vec3::Z * (depth * 0.5),
                vec3(width, height, depth),
                tint,
                DORMER,
                HOUSE_ROOF,
            );
            // Pass the exact sill height. A clipped window under a low
            // eave never crosses the roof, whatever the roof pitch.
            self.parts.last_mut().unwrap().data.color[3] = sill;
            let cap = at + vec3(0., height - 0.01, depth * 0.5 - 0.135);
            let extent = vec3(width + 0.284, cap_rise, depth + 0.27);
            if shed {
                self.block(cap, extent, home.p.tile, SEAM, HOUSE_ROOF);
            } else {
                self.front_gable(cap, extent, home.p.tile, finish, HOUSE_ROOF);
            }
        }
    }
}
