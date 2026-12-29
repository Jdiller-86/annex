//! Each pole carries its fittings in the same instance as its shaft.
//! Near and far assemblies have identical light centres and orientations.
//! Model in metres, then fit the mesh back to the instancing convention.
use super::*;

pub const SIGNAL_SIZE: Vec3 = vec3(1., 5.09, 0.72);
pub const LAMP_SIZE: Vec3 = vec3(0.50, 7.95, 2.10);
pub const LIGHT: f32 = 12.4;
const POST: f32 = 0.773;
const LENS_Y: f32 = 7.429;
const LENS_Z: f32 = -0.608;

const FRAME: f32 = 1.;
const BANDING: f32 = 2.;
const BODY: f32 = 3.;
const GLASS: f32 = 4.;
const BUTTON: f32 = 5.;

pub fn fixture(at: Vec2, along: Vec2, side: f32) -> (Vec2, f32) {
    let dir = along * side;
    (at - dir.perp() * POST, dir.to_angle())
}

pub fn bulb(inst: &Instance) -> Vec3 {
    let [x, y, z, turn] = inst.origin;
    vec3(x - turn.sin() * LENS_Z, y + LENS_Y, z + turn.cos() * LENS_Z)
}

impl Geometry {
    fn unit_fixture(&mut self, begin: usize, size: Vec3) {
        for v in &mut self.vertices[begin..] {
            let n = Vec3::from(v.normal);
            v.position = (Vec3::from(v.position) / size).to_array();
            v.normal = ((n * size).normalize() * n.length()).to_array();
        }
    }

    fn shaft(&mut self, x: f32, z: f32, height: f32, width: f32) {
        let mut profile = |lo: f32, hi: f32, bottom: f32, top: f32, part: f32| {
            for k in 0..8 {
                let point = |k: usize| {
                    let turn = (k % 8) as f32 * TAU / 8.;
                    vec3(turn.cos(), 0., turn.sin())
                };
                let a = point(k);
                let b = point(k + 1);
                let centre = vec3(x, lo, z);
                let cap = vec3(x, hi, z);
                let n = ((a + b) * 0.5 + Vec3::Y * ((bottom - top) / (hi - lo))).normalize() * part;
                let [u, v, w, r] = [
                    centre + a * bottom,
                    cap + a * top,
                    cap + b * top,
                    centre + b * bottom,
                ];
                self.tri([u, v, w], [n; 3]);
                self.tri([u, w, r], [n; 3]);
                if hi == height {
                    self.tri([cap, v, w], [Vec3::Y * part; 3]);
                }
            }
        };
        profile(0., 0.83, width * 1.23, width * 1.17, FRAME);
        profile(0.83, 0.89, width * 1.17, width, BANDING);
        profile(0.89, height, width, width * 0.649, FRAME);
    }

    pub(super) fn lamppost(&mut self, near: bool) {
        let begin = self.vertices.len();
        if near {
            self.shaft(0., POST, 7.57, 0.081);
            self.board(BANDING, vec3(0., 0.31, POST), 0.259, 0.20, 0.259);
            self.board(BANDING, vec3(0., 7.47, POST), 0.143, 0.22, 0.142);
            // The gooseneck rises from a ferrule to the back of the head.
            let arm = self.vertices.len();
            self.board(FRAME, vec3(0., 7.489, 0.205), 0.096, 0.101, 1.17);
            for v in &mut self.vertices[arm..] {
                v.position[1] += 0.107 * (0.68 - v.position[2]);
                let n = Vec3::from(v.normal);
                v.normal = (n + Vec3::Z * (0.107 * n.y)).normalize().to_array();
            }
            self.board(BANDING, vec3(0., 7.56, -0.344), 0.217, 0.138, 0.29);
            self.board(FRAME, vec3(0., 7.633, LENS_Z), 0.287, 0.093, 0.531);
            for k in -3..=3 {
                self.board(
                    BANDING,
                    vec3(0., 7.687, LENS_Z + k as f32 * 0.055),
                    0.22,
                    0.026,
                    0.019,
                );
            }
            self.board(FRAME, vec3(0., 7.734, LENS_Z + 0.203), 0.061, 0.131, 0.068);
        } else {
            self.board(FRAME, vec3(0., 3.786, POST), 0.147, 7.572, 0.147);
            self.board(FRAME, vec3(0., 7.509, 0.209), 0.111, 0.123, 1.188);
        }
        self.board(BODY, vec3(0., 7.539, LENS_Z), 0.388, 0.145, 0.778);
        self.board(GLASS, vec3(0., LENS_Y, LENS_Z), 0.321, 0.093, 0.662);
        self.unit_fixture(begin, LAMP_SIZE);
    }

    pub(super) fn traffic_signal(&mut self, near: bool) {
        let begin = self.vertices.len();
        const BACK: f32 = -0.146;
        if near {
            self.shaft(BACK, 0., 4.944, 0.078);
            self.board(BANDING, vec3(BACK, 0.781, 0.), 0.215, 0.217, 0.222);
            // Push button on the pavement side, brackets behind the case.
            self.board(BUTTON, vec3(BACK, 1.786, -0.078), 0.171, 0.242, 0.162);
            for y in [3.817, 4.829] {
                self.board(BANDING, vec3(-0.115, y, 0.), 0.191, 0.071, 0.443);
            }
            // Half-round hoods keep the active lens legible against the sun.
            for row in 0..3 {
                let height = 3.72 + (row as f32 + 0.5) / 2.4;
                let rim = |j: usize, x: f32| {
                    let theta = PI * j as f32 / 8.;
                    vec3(x, height + 0.178 * theta.sin(), 0.178 * theta.cos())
                };
                let length = |j: usize| 0.293 + 0.143 * (PI * j as f32 / 8.).sin();
                for j in 0..8 {
                    let points = [
                        rim(j, 0.192),
                        rim(j, length(j)),
                        rim(j + 1, length(j + 1)),
                        rim(j + 1, 0.192),
                    ];
                    let n = vec3(0., points[0].y - height, points[0].z);
                    self.face(&points, n);
                    self.face(&points, -n);
                }
            }
        } else {
            self.board(FRAME, vec3(BACK, 2.44, 0.), 0.158, 4.88, 0.14);
        }
        self.board(BODY, vec3(0.066, 4.345, 0.), 0.274, 1.25, 0.519);
        self.board(BANDING, vec3(0.025, 4.99, 0.), 0.377, 0.049, 0.581);
        self.unit_fixture(begin, SIGNAL_SIZE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;

    #[test]
    fn street_furniture_stays_grounded_and_keeps_every_lens_as_the_camera_moves() {
        let m = Meshes::make();
        for (near, far, size) in [
            (Shape::StreetLamp, Shape::FarStreetLamp, LAMP_SIZE),
            (Shape::Signal, Shape::FarSignal, SIGNAL_SIZE),
        ] {
            let mut fronts = vec![];
            for shape in [near, far] {
                let span = m.spans[shape as usize].clone();
                let mut low = f32::MAX;
                let mut top = f32::MIN;
                let mut lens = Vec::new();
                for &i in &m.indices[span.start as usize..span.end as usize] {
                    let v = m.vertices[i as usize];
                    let p = Vec3::from(v.position);
                    let n = Vec3::from(v.normal);
                    assert!(p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && (0.0..=1.).contains(&p.y));
                    assert!(n.is_finite() && (n.length() - n.length().round()).abs() < 0.001);
                    low = low.min(p.y);
                    top = top.max(p.y);
                    if (n.length() - if near == Shape::Signal { BODY } else { GLASS }).abs() < 0.01
                    {
                        lens.push(p * size);
                    }
                }
                assert!(low < 0.001 && top > 0.942);
                assert!(!lens.is_empty());
                fronts.push(lens);
            }
            assert_eq!(near.at_distance(400. * 400.), far);
            assert!(m.spans[far as usize].len() <= 48 * 3);
            assert_eq!(fronts[0], fronts[1]);
        }
    }

    #[test]
    fn beams_cast_from_the_fitting_on_the_carriageway_side_of_the_kerb() {
        for angle in [0., 0.1, 1.47, 3.31, 5.2] {
            let along = Vec2::from_angle(angle);
            for side in [-1., 1.] {
                let point = vec2(-256., -280.);
                let (p, turn) = fixture(point, along, side);
                let lamp = Instance::new(world(p, 32.), LAMP_SIZE, turn, LIGHT, Vec3::ONE, 0.);
                let aim = world(point - along.perp() * side * (POST - LENS_Z), 32. + LENS_Y);
                assert!(aim.distance(bulb(&lamp)) < 0.001);
            }
        }
    }
}
