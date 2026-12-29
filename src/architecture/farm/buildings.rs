use super::*;

impl Kit<'_> {
    pub(super) fn farmyard(&mut self, at: Vec3, p: Plan, lot: &Lot) {
        let kind = lot.variant();
        if matches!(kind, 1 | 4) {
            self.packing_house(at, p, lot);
            return;
        }
        let (w, d) = (p.width, p.depth);
        let h = p.floor_height * p.floors as f32;
        let front = at - Vec3::Z * d * 0.5;
        let wall = match kind {
            2 => color(0xe6c899).lerp(p.wall, 0.56),
            3 if self.family == Family::Heritage => p.wall.lerp(color(0x9a3429), 0.56),
            _ => p.wall,
        };
        // Main walls continue through the yard slab down to the parcel pad.
        // The slab fades with the smaller buildings at block distance.
        self.block(
            vec3(at.x, 0., at.z),
            vec3(w, h + YARD, d),
            wall,
            match (self.family, kind) {
                (Family::Contemporary, 2) => OFFICE_BAY,
                (_, 2) => BRICK_BAY,
                (Family::Contemporary, _) => DRIVE_THROUGH,
                _ => BARN,
            },
            FAR,
        );

        // Painted corner boards and a pair of sliding doors on a header rail.
        for sign in [-1., 1.] {
            self.block(
                front + Vec3::X * sign * (w * 0.5 - 0.1),
                vec3(0.32, h, 0.28),
                WHITE,
                PLASTER,
                STREET,
            );
        }
        if kind == 2 {
            self.block(front, vec3(7.1, 4.18, 0.16), wall * 0.93, PLASTER, STREET);
        }
        self.block(front, vec3(5.06, 4.04, 0.28), WHITE, PLASTER, STREET);
        self.block(
            front - Vec3::Z * 0.17,
            vec3(4.63, 3.81, 0.14),
            if kind == 2 {
                COPPER
            } else {
                wall.lerp(COPPER, 0.31) * 0.68
            },
            TIMBER,
            STREET,
        );
        self.block(
            front - Vec3::Z * 0.24,
            vec3(0.13, 3.84, 0.14),
            WHITE,
            PLASTER,
            STREET,
        );
        self.block(
            front + vec3(0., 3.99, -0.19),
            vec3(6.53, 0.14, 0.3),
            CHARCOAL,
            METAL,
            STREET,
        );
        match kind {
            0 => self.granary(at, p, lot.stage),
            2 => self.winery(at, p, lot.stage),
            _ => self.hay_barn(at, p, wall, lot.stage),
        }
    }

    fn granary(&mut self, at: Vec3, p: Plan, stage: u8) {
        let (w, d) = (p.width, p.depth);
        let h = p.floor_height * p.floors as f32;
        let (shape, rise) = match self.family {
            Family::Heritage => (Shape::Gable, 2.2 + d * 0.083),
            Family::Contemporary => (Shape::Box, 0.46),
            Family::Garden => (Shape::Hip, 1.11 + d * 0.11),
        };
        let roof = p.tile.lerp(STEEL, 0.42);
        self.piece(
            shape,
            at + Vec3::Y * h,
            vec3(w + 0.94, rise, d + 0.83),
            roof,
            SEAM,
            FAR,
        );
        if self.family == Family::Contemporary {
            for z in [-0.28, 0., 0.28] {
                self.block(
                    at + vec3(0., h + rise, z * d),
                    vec3(w * 0.89, 0.26, d * 0.22),
                    DARK_GLASS,
                    SOLAR,
                    BLOCK,
                );
            }
        }

        // The bin pitch fits even a shortened parcel. Keep a separate strip
        // for the bucket elevator and land the conveyor on every bin throat.
        let edge = at.x + w * 0.5;
        let axis = edge + 4.84;
        let pitch = ((d + 0.9) / stage as f32).min(5.52);
        let length = pitch * (stage - 1) as f32;
        let height = 8.8 + stage as f32 + 1.45 * self.r(78);
        let transfer = height + 1.15;
        for i in 0..stage {
            let z = at.z - length * 0.5 + i as f32 * pitch;
            self.tank(axis, z, pitch - 0.55, height);
            if stage > 1 {
                self.tube(
                    vec3(axis, height, z),
                    0.74,
                    transfer - height,
                    STEEL,
                    METAL,
                    BLOCK,
                );
            }
        }
        if stage > 1 {
            let tower = vec3(edge + 1.42, 0., at.z);
            self.block(tower, vec3(1.52, transfer + 1.56, 2.58), p.wall, SHED, FAR);
            self.piece(
                Shape::Gable,
                tower + Vec3::Y * (transfer + 1.56),
                vec3(2.04, 0.83, 3.15),
                roof,
                SEAM,
                FAR,
            );
            self.block(
                vec3(axis, transfer, at.z),
                vec3(0.94, 0.65, length + 1.12),
                STEEL,
                METAL,
                BLOCK,
            );
            self.block(
                vec3((axis + tower.x) * 0.5, transfer, at.z),
                vec3(axis - tower.x - 0.86, 0.61, 1.18),
                STEEL,
                METAL,
                BLOCK,
            );
        }
    }

    // Reserve the distant silhouette for tall grain bins. Short irrigation
    // and fermenting tanks can fade with the other yard equipment.
    fn yard_tank(&mut self, x: f32, z: f32, diameter: f32, h: f32) {
        let first = self.parts.len();
        self.tank(x, z, diameter, h);
        for part in &mut self.parts[first..] {
            part.max_distance = part.max_distance.min(BLOCK);
        }
    }

    fn winery(&mut self, at: Vec3, p: Plan, stage: u8) {
        let (w, d) = (p.width, p.depth);
        let h = p.floor_height * p.floors as f32;
        let roof = at + Vec3::Y * h;
        let (pitch, cap, tile, surface) = match self.family {
            Family::Heritage => (3.72, 2.91, color(0xad5340).lerp(p.tile, 0.22), SHINGLE),
            Family::Contemporary => (1.14, 1.34, p.tile, SEAM),
            Family::Garden => (2.73, 1.98, p.tile, SEAM),
        };
        self.piece(
            Shape::Hip,
            roof,
            vec3(w + 1.03, pitch, d + 1.),
            tile,
            surface,
            FAR,
        );
        let tower = roof - vec3(w * 0.25, 0., d * 0.21);
        let rise = pitch + 1.89 + 0.61 * stage as f32;
        // Keep the lower parapet solid where the tiled roof meets the tower.
        self.block(tower, vec3(4.72, pitch, 4.58), p.wall * 0.94, PLASTER, FAR);
        self.block(
            tower + Vec3::Y * pitch,
            vec3(4.72, rise - pitch, 4.58),
            p.wall,
            match self.family {
                Family::Contemporary => CURTAIN,
                Family::Garden => SIDING,
                Family::Heritage => BRICK,
            },
            FAR,
        );
        self.block(
            tower + Vec3::Y * (rise - 0.26),
            vec3(5.03, 0.26, 4.93),
            WHITE,
            PLASTER,
            BLOCK,
        );
        self.piece(
            Shape::Hip,
            tower + Vec3::Y * rise,
            vec3(5.47, cap, 5.3),
            tile,
            surface,
            FAR,
        );

        for i in 0..stage {
            let z = at.z + (i as f32 - 0.5 * (stage - 1) as f32) * 4.19;
            self.yard_tank(at.x + w * 0.5 + 3.96, z, 3.72, 5.1 + stage as f32 * 0.7);
        }
        // Keep the barrel court beside the entrance, clear of the door track.
        let count = ((w * 0.5 - 3.8) / 1.53).floor().min(4.) as u32;
        for j in 0..count {
            let base = at + vec3(-w * 0.5 + 1.14 + j as f32 * 1.53, 0., -0.5 * d - 1.58);
            self.tube(base, 1.21, 1.32, color(0x925831), TIMBER, STREET);
            self.tube(base + Vec3::Y * 0.61, 1.24, 0.12, CHARCOAL, METAL, CLOSE);
        }
    }

    fn hay_barn(&mut self, at: Vec3, p: Plan, wall: Vec3, stage: u8) {
        let (w, d) = (p.width, p.depth);
        let h = p.floor_height * p.floors as f32;
        let rise = match self.family {
            Family::Heritage => 5.39,
            Family::Contemporary => 4.23,
            Family::Garden => 4.82,
        } + 0.044 * d;
        let roof = p.tile.lerp(color(0x344651), 0.26);
        let eave = at + Vec3::Y * h;
        self.piece(
            Shape::Gambrel,
            eave,
            vec3(w + 0.62, rise, d + 1.04),
            roof,
            SEAM,
            FAR,
        );
        // Slightly longer, lower sections leave white bargeboards around
        // painted timber on both gable ends, with a continuous fascia below.
        self.piece(
            Shape::Gambrel,
            eave - Vec3::Y * 0.055,
            vec3(w + 0.8, rise - 0.04, d + 0.8),
            WHITE,
            PLASTER,
            BLOCK,
        );
        self.piece(
            Shape::Gambrel,
            eave - Vec3::Y * 0.12,
            vec3(w + 0.92, rise - 0.24, d + 0.22),
            wall,
            TIMBER,
            BLOCK,
        );
        let loft = eave + vec3(w * 0.5 + 0.49, 0.74, 0.);
        self.block(loft, vec3(0.22, 2.96, 3.24), WHITE, PLASTER, STREET);
        self.block(
            loft + vec3(0.13, 0.14, 0.),
            vec3(0.14, 2.67, 2.91),
            CHARCOAL * 0.48,
            TIMBER,
            STREET,
        );
        for sign in [-1., 1.] {
            self.block(
                loft + vec3(0.01, 0.15, sign * 2.41),
                vec3(0.14, 2.64, 1.51),
                wall * 0.74,
                TIMBER,
                STREET,
            );
        }
        self.block(
            loft + vec3(0.52, 2.96, 0.),
            vec3(1.18, 0.17, 3.56),
            roof,
            METAL,
            STREET,
        );
        self.block(
            loft + vec3(0.88, 3.15, 0.),
            vec3(1.95, 0.16, 0.19),
            COPPER,
            TIMBER,
            STREET,
        );

        let vents = if stage > 1 && w > 17. { 2 } else { 1 };
        for i in 0..vents {
            let x = (i as f32 - (vents - 1) as f32 * 0.5) * w * 0.52;
            let vent = eave + vec3(x, rise - 0.72, 0.);
            self.block(vent, vec3(2.14, 2.43, 2.02), WHITE, SHED, BLOCK);
            self.block(
                vent + Vec3::Y * 2.25,
                vec3(2.37, 0.18, 2.22),
                WHITE,
                PLASTER,
                STREET,
            );
            self.shed_roof(vent + Vec3::Y * 2.43, vec3(2.77, 1.37, 2.66), roof, BLOCK);
        }

        // The adjoining hay shelter sits below the loft. Posts and roof
        // share a fade band so the open roof never survives its supports.
        let shelter = at + Vec3::X * (w * 0.5 + 3.95);
        self.shed_roof(
            shelter + Vec3::Y * 2.84,
            vec3(6.63, 1.19, d + 0.55),
            roof,
            BLOCK,
        );
        for i in [-1., 1.] {
            for j in [-1., 0., 1.] {
                self.block(
                    shelter + vec3(i * 2.95, 0., j * (d * 0.5 - 0.3)),
                    vec3(0.24, 2.89, 0.24),
                    WHITE,
                    PLASTER,
                    BLOCK,
                );
            }
        }
        for i in 0..3 {
            self.block(
                shelter + Vec3::Z * ((i as f32 - 1.) * d * 0.27),
                vec3(5.14, 1.62 + 0.34 * i as f32, d * 0.235),
                color(0xd1ae67),
                HAY,
                BLOCK,
            );
        }
    }

    fn packing_house(&mut self, at: Vec3, p: Plan, lot: &Lot) {
        let (w, d) = (p.width, p.depth);
        let orchard = lot.variant() == 1;
        let bays = if orchard { 2 } else { 3 };
        let main = if orchard { 0 } else { 1 };
        let bay = w / bays as f32;
        let front = at.z - d * 0.5;
        let h = p.floor_height * p.floors as f32 * 0.69 + 1.24;
        let roof = p.tile.lerp(STEEL, 0.27);
        // Staggered wings flank a higher drive-through bay with a hooded
        // field door. Keep the bay joints tight without coincident roof faces.
        for i in 0..bays {
            let loading = i == main;
            let cx = at.x - w * 0.5 + (i as f32 + 0.5) * bay;
            let setback = if loading {
                0.
            } else {
                1.05 + self.r(180 + i) * 1.29
            };
            let top = if loading { h + 1.34 } else { h };
            let base = vec3(cx, 0., at.z + setback * 0.5);
            let ridge = base + Vec3::Y * (top + YARD);
            let rise = match self.family {
                Family::Heritage => 1.52 + 0.154 * bay,
                Family::Contemporary => 0.61 + 0.095 * bay,
                Family::Garden => 1.17 + 0.121 * bay,
            };
            self.block(
                base,
                vec3(bay, top + YARD, d - setback),
                if loading {
                    p.wall
                } else {
                    p.wall.lerp(STONE, 0.23)
                },
                DRIVE_THROUGH,
                FAR,
            );
            let size = vec3(bay, rise, d - setback + 0.86);
            if loading {
                self.front_gable(ridge, size, roof, SEAM, FAR);
            } else {
                self.shed_roof(ridge, size, roof * 1.13, FAR);
            }
            self.block(
                vec3(cx, YARD, front + setback - 0.08),
                vec3(0.68 * bay, 3.48, 0.19),
                STEEL,
                ROLLER,
                STREET,
            );
            if loading {
                self.front_gable(
                    ridge - Vec3::Y * 0.04,
                    vec3(bay - 0.23, rise - 0.1, d + 1.01),
                    p.wall,
                    PLASTER,
                    BLOCK,
                );
                for end in [-1., 1.] {
                    self.block(
                        ridge + vec3(0., rise * 0.17, end * (d * 0.5 + 0.54)),
                        vec3(0.25 * bay, rise * 0.32, 0.13),
                        DARK_GLASS,
                        GLASS,
                        STREET,
                    );
                }
                let rear = vec3(cx, YARD, at.z + d * 0.5);
                self.block(rear, vec3(bay * 0.71, 3.65, 0.21), WHITE, PLASTER, STREET);
                self.block(
                    rear + Vec3::Z * 0.14,
                    vec3(bay * 0.66, 3.44, 0.13),
                    STEEL * 0.82,
                    ROLLER,
                    STREET,
                );
                self.block(
                    rear + vec3(0., 3.63, 0.76),
                    vec3(bay * 0.87, 0.18, 1.65),
                    roof,
                    METAL,
                    STREET,
                );
            }
        }
        let stall = vec3(at.x + w * 0.5 + 3.75, YARD, front + 0.31);
        let slope = 0.072;
        self.block(
            stall + Vec3::Y * 2.68,
            vec3(5.56, 0.22, 5.42),
            p.accent,
            CANVAS,
            STREET,
        );
        // Canvas uses tint.w for pitch instead of a material seed.
        self.parts.last_mut().unwrap().data.color[3] = slope;
        for i in [-1., 1.] {
            for j in [-1., 1.] {
                self.block(
                    stall + vec3(2.55 * i, 0., 2.44 * j),
                    vec3(0.15, 2.74 + 2.44 * j * slope, 0.15),
                    color(0x73543a),
                    TIMBER,
                    STREET,
                );
            }
        }
        for j in 0..4 {
            let q = stall + vec3((j as f32 - 1.5) * 1.01, 0., -1.32);
            self.block(q, vec3(0.95, 0.81, 1.38), color(0xb38d54), TIMBER, STREET);
            self.block(
                q + Vec3::Y * 0.81,
                vec3(0.89, 0.17, 1.26),
                color([0xc69945, 0x8ca153, 0xb24425, 0xcf8328][j]),
                VINES,
                CLOSE,
            );
        }
        let z = at.z + 0.17 * d;
        if orchard {
            self.car(vec3(stall.x, YARD, z), 993);
        } else {
            self.yard_tank(stall.x, z, 4.66, 4. + lot.stage as f32);
        }
    }
}
