//! Low planting between the entrance and drive. Keep the walk, its turn
//! and both possible letterbox positions clear on mirrored lots.
use super::*;

struct Border {
    center: Vec3,
    across: bool,
    side: f32,
    length: f32,
    spread: f32,
}

impl Border {
    fn fit(kit: &Kit<'_>, home: House, walk: &Walk) -> Option<Self> {
        // Positive x runs towards the drive. A shared approach has a strip
        // in front of the cross path. Longer beds can flank a straight walk.
        let side = home.side;
        let shared = walk.turn.is_some();
        let across = shared || kit.r(863) < 0.38;
        let start = if across && !shared {
            side * walk.gate_post(side) + 0.4
        } else {
            side * walk.porch.landing.x + 0.5 * walk.width + 0.32
        };
        let span = side * home.drive_edge() - start - if shared { 0.92 } else { 0.73 };
        let front = -0.5 * kit.parcel.size.y + if across { 0.45 } else { 1.38 };
        let depth = walk.turn.unwrap_or(walk.porch.landing.z) - front - 0.34;
        let (run, room) = if across { (span, depth) } else { (depth, span) };
        if run < 1.95 || room < 1.04 {
            return None;
        }
        let length = run.min(3.55 + 1.86 * kit.r(864));
        let spread = room.min(1.88 + 0.64 * kit.r(865));
        let along = 0.5 * length + (run - length) * kit.r(866);
        let offset = 0.5 * spread + (room - spread) * if across { kit.r(867) } else { 0.04 };
        let (x, z) = if across {
            (along, offset)
        } else {
            (offset, along)
        };
        Some(Self {
            center: vec3(side * (start + x), 0., front + z),
            side,
            across,
            length,
            spread,
        })
    }

    // The back of the bed faces the house, or the walk on a long bed.
    fn at(&self, along: f32, y: f32, back: f32) -> Vec3 {
        self.center
            + if self.across {
                vec3(self.side * along, y, back)
            } else {
                vec3(-self.side * back, y, along)
            }
    }

    fn size(&self, length: f32, height: f32, depth: f32) -> Vec3 {
        if self.across {
            vec3(length, height, depth)
        } else {
            vec3(depth, height, length)
        }
    }
}

impl Kit<'_> {
    pub(super) fn walk_border(&mut self, home: House, walk: &Walk, formal: bool, foliage: Vec3) {
        let choice = self.r(860);
        let sage = color(0x567b43).lerp(color(0xa4ac54), self.r(861));
        if formal && choice < 0.88 {
            self.gate_hedge(home, walk, foliage, sage, choice);
            return;
        }
        let Some(bed) = Border::fit(self, home, walk) else {
            return;
        };
        if self.family == Family::Contemporary && (home.wealth > 1 || choice > 0.38) {
            self.evergreen_screen(home, &bed, foliage, sage);
            return;
        }
        let edged = match self.family {
            Family::Heritage => {
                home.wealth < 3 && (choice < 0.34 || (walk.turn.is_some() && choice < 0.79))
            }
            Family::Garden => home.wealth == 1 && choice < 0.42,
            Family::Contemporary => false,
        };
        if edged {
            self.border_wall(home, &bed);
        }

        // Stagger two contrasting shrubs in front of the wall. The taller
        // silhouettes can stand alone at street range on an unedged bed.
        let bronze = color(0xb66341);
        let accent = if self.r(868) < 0.28 { bronze } else { sage };
        let inset = if edged { 0.21 } else { 0. };
        let reach = bed.spread - 2. * inset;
        let h = 1.22 + 0.55 * self.r(869);
        let range = if edged || h < 1.6 { CLOSE } else { STREET };
        if self.family == Family::Garden
            && (home.wealth == 1 || (home.wealth == 2 && choice < 0.46))
        {
            self.piece(
                Shape::Scrub,
                bed.at(0., 0., -reach * 0.26 - inset),
                bed.size(bed.length * 0.46, 0.82, reach * 0.46),
                if self.r(873) < 0.45 {
                    bronze
                } else {
                    sage * 1.12
                },
                1.8,
                CLOSE,
            );
        }
        for (u, v, width, height, tint, lod) in [
            (-0.16, 0.06, 0.67, h, foliage, range),
            (0.23, -0.08, 0.53, 0.84 + 0.44 * self.r(870), accent, CLOSE),
        ] {
            self.piece(
                Shape::Scrub,
                bed.at(bed.length * u, 0., reach * v - inset),
                bed.size(bed.length * width, height, reach * 0.82),
                tint,
                1.8,
                lod,
            );
        }
    }

    fn gate_hedge(&mut self, home: House, walk: &Walk, foliage: Vec3, sage: Vec3, choice: f32) {
        // Continue the gate on the far side of the stone letterbox.
        // Leave space to turn into the drive at the open end.
        let side = home.side;
        let start = side * walk.gate_post(side) + GATE_PIER_WIDTH * 0.5 - 0.01;
        let length = (side * home.drive_edge() - start - 0.71).min(4.35 + 3.35 * self.r(862));
        if length < 1. {
            return;
        }
        let at = vec3(
            side * (start + length * 0.5),
            0.,
            -0.5 * self.parcel.size.y + GATE_SETBACK,
        );
        let modern = self.family == Family::Contemporary;
        if modern {
            self.block(at, vec3(length, 0.32, 0.82), home.trim, PLASTER, CLOSE);
            self.block(
                at + Vec3::Y * 0.31,
                vec3(length - 0.16, 0.52, 0.62),
                foliage,
                HEDGE,
                CLOSE,
            );
        } else {
            self.block(at, vec3(length, 0.72, 0.61), foliage, HEDGE, STREET);
        }
        if modern || (self.family == Family::Garden && choice < 0.33) {
            self.piece(
                Shape::Scrub,
                at + vec3(side * (length * 0.5 - 0.51), 0., 1.21),
                vec3(1.54, 1.46, 1.42),
                sage,
                1.8,
                CLOSE,
            );
        }
    }

    fn evergreen_screen(&mut self, home: House, bed: &Border, foliage: Vec3, sage: Vec3) {
        // Echo the broad timber blade and paired fins beside the glazing.
        let (length, spread) = (bed.length, bed.spread);
        let lod = if home.wealth == 3 { CLOSE } else { STREET };
        self.block(
            bed.center,
            bed.size(length, 0.24, spread * 0.74),
            home.trim.lerp(STONE, 0.25),
            PLASTER,
            lod,
        );
        self.block(
            bed.at(-0.16 * length, 0.23, -spread * 0.07),
            bed.size(0.58 * length, 0.49, spread * 0.48),
            foliage,
            HEDGE,
            lod,
        );
        if home.wealth > 1 && self.r(872) > 0.27 {
            for (u, width, height) in [
                (-0.31, 0.22, 1.25),
                (-0.155, 0.042, 1.18),
                (-0.08, 0.042, 1.12),
            ] {
                self.block(
                    bed.at(u * length, 0.23, spread * 0.26),
                    bed.size(length * width, height, 0.15),
                    home.wood,
                    TIMBER,
                    CLOSE,
                );
            }
        }
        self.piece(
            Shape::Scrub,
            bed.at(0.316 * length, 0.22, 0.),
            bed.size(0.35 * length, 1.26, spread * 0.63),
            sage,
            1.8,
            CLOSE,
        );
    }

    fn border_wall(&mut self, home: House, bed: &Border) {
        let garden = self.family == Family::Garden;
        let back = 0.5 * bed.spread - 0.18;
        let post = if garden { 0.23 } else { 0.35 };
        let panel = bed.length - 2. * post + 0.02;
        for end in [-1., 1.] {
            self.block(
                bed.at(end * (bed.length - post) * 0.5, 0., back),
                vec3(post, 0.74, post),
                if garden { home.wood } else { STONE },
                if garden { TIMBER } else { PLASTER },
                CLOSE,
            );
        }
        let at = bed.at(0., 0., back);
        if garden {
            self.block(at, bed.size(panel, 0.54, 0.16), home.wood, TIMBER, STREET);
        } else {
            self.block(
                at,
                bed.size(panel, 0.52, 0.24),
                home.p.wall * 0.79,
                PLASTER,
                STREET,
            );
            self.block(
                at + Vec3::Y * 0.51,
                bed.size(panel, 0.09, 0.33),
                STONE,
                PLASTER,
                CLOSE,
            );
        }
    }
}
