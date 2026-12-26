//! The ordinary 23 × 25 m park site. Its street address picks the plan,
//! the local building family supplies the finishes, and the site seed
//! varies the planting and which side of the court gets the promenade.
use super::*;

const PATH: f32 = 2.56;
const RIBBED_GLASS: f32 = 15.8;
const PARK_WATER: f32 = 15.9;
const LEAVES: f32 = 1.8;
const ROCK: f32 = 1.7;

impl Kit<'_> {
    pub(super) fn park(&mut self) {
        // Each frontage bucket is a little narrower than a park. Offset
        // opposite addresses so facing and adjoining parks don't repeat.
        let (number, side) = self.parcel.frontage();
        match (number + 2 * side) % 4 {
            0 => self.fountain_square(),
            1 => self.winter_garden(),
            2 => self.pickleball_court(),
            _ => self.pond_walk(),
        }
    }

    fn park_entry(&mut self, x: f32, end: f32) {
        self.walk(x, PATH, end);
        let sign = vec3(if x < 0. { x + 3.78 } else { x - 3.78 }, 0., -11.52);
        self.block(sign, vec3(3.16, 0.65, 0.38), STONE, PLASTER, STREET);
        self.sign(
            sign + Vec3::Y * 0.65,
            vec3(3.66, 0.62, 0.19),
            color(0x406752),
            29,
        );
    }

    fn park_tree(&mut self, x: f32, z: f32, salt: u32) {
        // Bound the broadest possible crown at the property line.
        let half = self.parcel.size * 0.5;
        let room = (half.x - x.abs()).min(half.y - z.abs()) - 0.1;
        self.tree(
            x,
            z,
            (6.7 + self.r(72 + salt) * 3.68).min(room / 0.365),
            21 + salt,
        );
    }

    // The ornamental trees spread low and wide, leaving the view across
    // the garden open above them. Turn each crown around its own trunk.
    fn ornamental(&mut self, at: Vec3, h: f32, tint: Vec3, salt: u32) {
        let width = 3.45 + self.r(salt + 167) * 0.42;
        self.piece(Shape::Crown, at, vec3(width, h, width), tint, 1., STREET);
        self.parts.last_mut().unwrap().data.origin[3] += self.r(salt + 217) * std::f32::consts::TAU;
    }

    fn path_lamp(&mut self, x: f32, z: f32) {
        let post = vec3(x, 0., z);
        self.block(post, vec3(0.11, 2.81, 0.11), SLATE, METAL, STREET);
        // A shallow downlight casts a pool on the path in the night pass.
        self.block(
            post + Vec3::Y * 2.81,
            vec3(0.51, 0.13, 0.51),
            WHITE,
            LIGHT,
            STREET,
        );
    }

    fn fountain_square(&mut self) {
        // The four walks tuck under the round paving by a few centimetres
        // at the corners. Leave a clear 1.6 m circuit around the basin.
        self.park_entry(0., -4.6);
        self.block(
            vec3(0., 0., 8.55),
            vec3(PATH, WALK_HEIGHT, 7.9),
            STONE,
            PAVEMENT,
            BLOCK,
        );
        for side in [-1., 1.] {
            self.block(
                vec3(8.05 * side, 0., 0.),
                vec3(6.9, WALK_HEIGHT, PATH),
                STONE,
                PAVEMENT,
                BLOCK,
            );
            for j in 0..4 {
                let salt = if side < 0. { j } else { j + 10 };
                self.park_tree(
                    side * (7.25 + 0.9 * self.r(55 + salt)),
                    -8.86 + j as f32 * 5.91 + 0.65 * (self.r(120 + salt) - 0.5),
                    salt,
                );
            }
            for z in [-6.29, 6.29] {
                self.block(
                    vec3(side * 4.93, 0., z),
                    vec3(0.78, 0.59, 4.12),
                    color(0x54703e),
                    HEDGE,
                    STREET,
                );
            }
            self.bench(vec3(5.69 * side, 0., 1.68), 2.05);
            self.path_lamp(1.8 * side, -6.18 * side);
        }
        let stone = match self.family {
            Family::Heritage => color(0xe6c69e),
            Family::Contemporary => WHITE,
            Family::Garden => color(0xb1b59c),
        };
        let pool = color(0x266b76);
        self.tube(Vec3::ZERO, 9.96, 0.083, STONE, PAVEMENT, BLOCK);
        self.tube(Vec3::ZERO, 6.37, 0.52, stone, PLASTER, DISTRICT);
        self.tube(Vec3::Y * 0.52, 5.69, 0.022, pool, PARK_WATER, DISTRICT);
        self.tube(Vec3::Y * 0.54, 0.86, 1.19, STONE, PLASTER, BLOCK);
        self.tube(Vec3::Y * 1.73, 2.76, 0.21, stone, PLASTER, BLOCK);
        self.tube(Vec3::Y * 1.94, 2.52, 0.02, pool, PARK_WATER, STREET);
        let jet = color(0xb2edf7);
        self.tube(Vec3::Y * 1.96, 0.25, 0.91, jet, PARK_WATER, STREET);
        for side in [-1., 1.] {
            self.block(
                vec3(1.395 * side, 0.54, 0.),
                vec3(0.077, 1.42, 0.29),
                jet,
                PARK_WATER,
                CLOSE,
            );
        }
    }

    fn winter_garden(&mut self) {
        self.park_entry(0., 1.5);
        self.block(
            vec3(0., 0., 2.65),
            vec3(16.2, WALK_HEIGHT, 2.3),
            STONE,
            PAVEMENT,
            BLOCK,
        );
        // A tall palm house between low propagation ranges. The entrance
        // meets the cross path and is sized for the sliding-door material.
        let (glass, trim, rise) = match self.family {
            Family::Heritage => (color(0x639999), WHITE, 2.66),
            Family::Contemporary => (color(0x6499b2), SLATE, 1.72),
            Family::Garden => (color(0x73a893), color(0xe7d6ac), 2.21),
        };
        let hall = vec3(0., 0., 7.5);
        self.block(hall, vec3(7.68, 3.2, 7.4), glass, CURTAIN, DISTRICT);
        self.piece(
            Shape::Tunnel,
            hall + Vec3::Y * 3.2,
            vec3(7.78, rise, 7.52),
            glass * 1.24,
            RIBBED_GLASS,
            DISTRICT,
        );
        self.block(
            hall + Vec3::Y * 3.07,
            vec3(7.89, 0.18, 7.62),
            trim,
            METAL,
            STREET,
        );
        self.block(
            hall + Vec3::Y * (3.17 + rise),
            vec3(0.52, 0.19, 7.62),
            trim,
            METAL,
            STREET,
        );
        self.block(
            vec3(0., WALK_HEIGHT, 3.77),
            vec3(3.38, 3., 0.24),
            DARK_GLASS,
            GLASS,
            BLOCK,
        );
        self.bench(vec3(-5.98, 0., 4.16), 2.55);

        let flowers = [
            (0xcd585f, 0xf1adba),
            (0x986fc1, 0xe7b7da),
            (0xc74d78, 0xf4cf9d),
        ][(hash(self.seed ^ 691) % 3) as usize];
        for side in [-1., 1.] {
            let wing = vec3(side * 5.94, 0., 7.7);
            self.block(wing, vec3(4.2, 2.32, 5.8), glass * 0.9, CURTAIN, BLOCK);
            self.piece(
                Shape::Tunnel,
                wing + Vec3::Y * 2.32,
                vec3(4.2, rise * 0.56, 5.94),
                glass * 1.18,
                RIBBED_GLASS,
                BLOCK,
            );
            self.block(
                vec3(side * 1.77, 0., 3.72),
                vec3(0.16, 3.2 + rise * 0.86, 0.21),
                trim,
                METAL,
                STREET,
            );
            self.path_lamp(side * 1.63, side * 3.1 - 4.65);

            // Clipped box, low flowering shrubs, then the blossom canopy.
            for (j, z) in [-7.87, -2.23].into_iter().enumerate() {
                let salt = j as u32 + if side > 0. { 12 } else { 0 };
                self.park_tree(side * (8.1 + self.r(37 + salt) * 0.46), z, salt);
                let bed = vec3(side * 4.11, 0., z);
                self.block(bed, vec3(3.78, 0.28, 4.06), color(0x426535), HEDGE, BLOCK);
                self.ornamental(
                    bed + vec3(0., 0.28, 0.52),
                    3.19 + 0.71 * j as f32 + 0.7 * self.r(salt + 209),
                    color(if j == 0 { 0x9aab51 } else { flowers.1 }),
                    salt,
                );
                self.piece(
                    Shape::Scrub,
                    bed + vec3(0., 0.28, -0.77),
                    vec3(3.73, 1.08, 2.43),
                    color(flowers.0),
                    LEAVES,
                    CLOSE,
                );
            }
        }
    }

    fn pickleball_court(&mut self) {
        let apron = vec3(10.16, WALK_HEIGHT, 18.9);
        // The promenade runs beside the runoff, in front of the bench.
        // Mirror it independently of the court paint and the local style.
        let side = if self.r(484) < 0.5 { -1. } else { 1. };
        let path_x = side * (apron.x + PATH) * 0.5;
        self.park_entry(path_x, apron.z * 0.5);
        self.seating(vec3(side * 8.01, 0., 0.), 2.48, Vec3::X * side);
        for end in [-1., 1.] {
            self.path_lamp(side * 7.91, end * 3.81);
            self.park_tree(side * 9.12, end * 7.21, if end < 0. { 2 } else { 7 });
            self.block(
                vec3(-side * 5.97, 0., end * 4.68),
                vec3(0.83, 0.83, 8.81),
                color(0x4a713c),
                HEDGE,
                STREET,
            );
        }
        for i in 0..4 {
            self.park_tree(
                -side * (8.12 + 0.34 * self.r(106 + i)),
                -8.4 + 5.6 * i as f32,
                i + 12,
            );
        }

        // 20 × 44 ft between the outside edges, with a 7 ft kitchen
        // either side of the net. Abut the stripes to avoid coplanar paint.
        let (play, kitchen) = match self.family {
            Family::Heritage => (color(0xb3563a), color(0x548472)),
            Family::Contemporary => (color(0x376bb0), color(0x369aa4)),
            Family::Garden => (color(0x3f837d), color(0x87a349)),
        };
        let (width, length, no_volley) = (6.1, 13.41, 2.13);
        let stripe = 0.06;
        let inside = width - 2. * stripe;
        let service = length * 0.5 - stripe - no_volley;
        let paint = WALK_HEIGHT + 0.012;
        self.block(Vec3::ZERO, apron, color(0x3c6959), PLASTER, DISTRICT);
        self.block(
            Vec3::Y * WALK_HEIGHT,
            vec3(width, 0.012, length),
            play,
            PLASTER,
            DISTRICT,
        );
        self.block(
            Vec3::Y * paint,
            vec3(inside, 0.009, 2. * no_volley),
            kitchen,
            PLASTER,
            BLOCK,
        );
        for s in [-1., 1.] {
            self.block(
                vec3((width - stripe) * 0.5 * s, paint, 0.),
                vec3(stripe, 0.02, length),
                WHITE,
                PLASTER,
                STREET,
            );
            for z in [length * 0.5, no_volley] {
                self.block(
                    vec3(0., paint, (z - stripe * 0.5) * s),
                    vec3(inside, 0.02, stripe),
                    WHITE,
                    PLASTER,
                    STREET,
                );
            }
            self.block(
                vec3(0., paint, (no_volley + service * 0.5) * s),
                vec3(stripe, 0.02, service),
                WHITE,
                PLASTER,
                STREET,
            );
            self.block(
                vec3(3.37 * s, WALK_HEIGHT, 0.),
                vec3(0.1, 0.99, 0.1),
                SLATE,
                METAL,
                STREET,
            );
        }
        self.block(
            vec3(0., 0.95, 0.),
            vec3(6.74, 0.062, 0.07),
            WHITE,
            METAL,
            STREET,
        );
        for y in [0.27, 0.51, 0.75] {
            self.block(
                vec3(0., y, 0.),
                vec3(6.74, 0.035, 0.025),
                CHARCOAL,
                METAL,
                CLOSE,
            );
        }
        for x in [-1.68, 0., 1.68] {
            self.block(
                vec3(x, 0.27, 0.),
                vec3(0.027, 0.68, 0.031),
                CHARCOAL,
                METAL,
                CLOSE,
            );
        }
    }

    fn pond_walk(&mut self) {
        // A low boardwalk crosses a shallow garden pond. Its deck and
        // both landings are level with the entrance all the way through.
        self.park_entry(0., -5.3);
        self.block(
            vec3(0., 0., 6.4),
            vec3(12.5, WALK_HEIGHT, 2.2),
            STONE,
            PAVEMENT,
            BLOCK,
        );
        self.block(
            vec3(0., 0., 10.),
            vec3(PATH, WALK_HEIGHT, 5.),
            STONE,
            PAVEMENT,
            BLOCK,
        );
        self.bench(vec3(-3.72, 0., 7.84), 2.18);
        self.piece(
            Shape::Tube,
            Vec3::ZERO,
            vec3(17.82, 0.025, 10.46),
            color(0x8c8a73),
            PLASTER,
            DISTRICT,
        );
        self.piece(
            Shape::Tube,
            Vec3::Y * 0.025,
            vec3(17.1, 0.022, 9.81),
            color(0x24594f),
            PARK_WATER,
            DISTRICT,
        );

        let (frame, tile) = match self.family {
            Family::Heritage => (color(0x9d4129), color(0x434c52)),
            Family::Contemporary => (SLATE, color(0x468888)),
            Family::Garden => (color(0x875833), color(0x436144)),
        };
        let roof = Vec3::Y * 3.23;
        self.block(
            Vec3::ZERO,
            vec3(3.21, WALK_HEIGHT, 10.6),
            color(0xc08a57),
            TIMBER,
            BLOCK,
        );
        for side in [-1., 1.] {
            let x = side * 1.41;
            for end in [-1., 1.] {
                self.block(
                    vec3(x, WALK_HEIGHT, end * 2.08),
                    vec3(0.26, roof.y - WALK_HEIGHT, 0.26),
                    frame,
                    METAL,
                    BLOCK,
                );
                self.block(
                    vec3(x, WALK_HEIGHT, end * 5.12),
                    vec3(0.2, 1.19, 0.2),
                    frame,
                    METAL,
                    STREET,
                );
            }
            for (y, range) in [(0.46, CLOSE), (1.07, STREET)] {
                self.block(vec3(x, y, 0.), vec3(0.16, 0.14, 10.36), frame, METAL, range);
            }
            self.block(
                vec3(0., 2.935, side * 1.94),
                vec3(0.47, 0.13, 0.47),
                WHITE,
                LIGHT,
                STREET,
            );
            let salt = if side < 0. { 4 } else { 15 };
            self.park_tree(7.74 * side, -8.36, salt);
            self.park_tree(7.63 * side, 8.22, salt + 1);
            self.park_tree(3.93 * side, 10.04, salt + 2);
        }
        self.block(
            roof - Vec3::Y * 0.165,
            vec3(5.36, 0.165, 5.21),
            frame,
            METAL,
            STREET,
        );
        match self.family {
            Family::Heritage => self.piece(
                Shape::Hip,
                roof,
                vec3(5.63, 1.83, 5.46),
                tile,
                SHINGLE,
                BLOCK,
            ),
            Family::Contemporary => self.piece(
                Shape::Tunnel,
                roof,
                vec3(5.61, 0.92, 5.48),
                tile,
                SEAM,
                BLOCK,
            ),
            Family::Garden => self.front_gable(roof, vec3(5.56, 1.52, 5.45), tile, SEAM, BLOCK),
        }

        // Two uneven outcrops straddle the waterline. Clusters sit out
        // of reach of both the guard rails and the paved landing.
        self.ornamental(vec3(4.89, 0., -5.16), 4.17, color(0xbc583d), 73);
        for (x, z, h) in [(-6.7, -2.75, 1.45), (6.2, 3.31, 1.17)] {
            let height = h * (0.89 + 0.22 * self.r(if x < 0. { 212 } else { 209 }));
            self.piece(
                Shape::Outcrop,
                vec3(x, 0., z),
                vec3(1.62, 1., 1.34) * height,
                color(0x888581),
                ROCK,
                STREET,
            );
        }
        for (x, z) in [(-7.83, -2.35), (7.42, 2.93)] {
            self.piece(
                Shape::Scrub,
                vec3(x, 0., z),
                vec3(2.35, 1.48, 1.68),
                color(0x769741),
                LEAVES,
                CLOSE,
            );
        }
    }
}
