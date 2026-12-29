//! A seating group is one shadow-casting instance. Normal length carries
//! the finish, following the same convention as the pedestrian mesh.
use super::*;

const WOOD: f32 = 1.;
const FRAME: f32 = 2.;
const CLOTH: f32 = 3.;
const LINEN: f32 = 4.;
const POT: f32 = 5.;
const LEAF: f32 = 6.;
const GLAZE: f32 = 7.;

impl Geometry {
    fn board(&mut self, finish: f32, centre: Vec3, width: f32, height: f32, depth: f32) {
        let begin = self.vertices.len();
        self.block(None);
        let size = vec3(width, height, depth);
        for v in &mut self.vertices[begin..] {
            v.position = (centre + size * (Vec3::from(v.position) - Vec3::Y * 0.5)).to_array();
            v.normal = (Vec3::from(v.normal) * finish).to_array();
        }
    }

    fn earthenware(&mut self, p: Vec3, diameter: f32, height: f32, finish: f32) {
        let begin = self.vertices.len();
        let ring: [_; 8] = array::from_fn(|j| {
            let angle = TAU * j as f32 / 8.;
            vec3(angle.cos(), 0., angle.sin()) * diameter * 0.5
        });
        let top = ring.map(|v| v + Vec3::Y * height);
        self.face(&top, Vec3::Y);
        for j in 0..8 {
            let k = (j + 1) % 8;
            self.face(
                &[ring[j] * 0.71, top[j], top[k], ring[k] * 0.71],
                ring[j] + ring[k],
            );
        }
        let scale = vec3(1. / 1.89, 1. / 1.06, 1. / 0.77);
        for v in &mut self.vertices[begin..] {
            v.position = (p + Vec3::from(v.position) * scale).to_array();
            v.normal = ((Vec3::from(v.normal) / scale).normalize() * finish).to_array();
        }
    }

    pub(super) fn bistro(&mut self) {
        for sign in [-1., 1.] {
            let x = sign * 0.353;
            // Four feet and a slatted back leaning away from the table.
            for z in [-0.216, 0.216] {
                self.board(FRAME, vec3(x - sign * 0.092, 0.243, z), 0.02, 0.486, 0.051);
                self.board(FRAME, vec3(x + sign * 0.094, 0.46, z), 0.022, 0.92, 0.051);
            }
            self.board(WOOD, vec3(x, 0.491, 0.), 0.243, 0.055, 0.58);
            self.board(CLOTH, vec3(x, 0.541, 0.), 0.217, 0.05, 0.552);
            for j in 0..4 {
                let y = 0.691 + 0.071 * j as f32;
                self.board(
                    WOOD,
                    vec3(x + sign * (0.08 + 0.047 * (y - 0.68)), y, 0.),
                    0.023,
                    0.056,
                    0.56,
                );
            }
        }
        // Two rails support five planks with an open joint. Fit a pair
        // of enamel cups, far enough apart to read as two silhouettes.
        for x in [-0.112, 0.112] {
            for z in [-0.269, 0.269] {
                self.board(FRAME, vec3(x, 0.371, z), 0.024, 0.742, 0.058);
            }
            self.board(FRAME, vec3(x, 0.753, 0.), 0.034, 0.05, 0.774);
        }
        for j in -2..=2 {
            self.board(WOOD, vec3(j as f32 * 0.068, 0.793, 0.), 0.063, 0.043, 0.83);
        }
        self.earthenware(vec3(0.083, 0.812, -0.16), 0.095, 0.108, GLAZE);
        self.earthenware(vec3(-0.071, 0.812, 0.19), 0.087, 0.086, LINEN);
    }

    pub(super) fn garden_seat(&mut self) {
        // A two-seat timber bench with striped cushions and an herb pot.
        for x in [-0.421, 0.221] {
            self.board(WOOD, vec3(x, 0.443, -0.292), 0.039, 0.886, 0.079);
            self.board(WOOD, vec3(x, 0.338, 0.27), 0.039, 0.676, 0.079);
            self.board(WOOD, vec3(x, 0.67, 0.), 0.06, 0.056, 0.711);
        }
        self.board(FRAME, vec3(-0.1, 0.44, 0.), 0.676, 0.084, 0.63);
        for j in 0..3 {
            self.board(
                WOOD,
                vec3(-0.1, 0.73 + 0.083 * j as f32, -0.304),
                0.741,
                0.07,
                0.071,
            );
        }
        for x in [-0.253, 0.053] {
            self.board(CLOTH, vec3(x, 0.521, 0.019), 0.298, 0.091, 0.598);
            self.board(CLOTH, vec3(x, 0.708, -0.181), 0.298, 0.29, 0.202);
        }
        self.board(LINEN, vec3(-0.331, 0.673, -0.05), 0.125, 0.223, 0.141);
        self.earthenware(vec3(0.376, 0., 0.07), 0.398, 0.437, POT);
        for j in 0..7 {
            let a = j as f32 * TAU / 7.;
            let reach = vec3(
                0.081 * a.cos(),
                0.121 + 0.068 * (a * 2.).sin(),
                0.214 * a.sin(),
            );
            let root = vec3(0.376, 0.391, 0.07);
            let half = vec3(0.023 * a.sin(), 0., -0.058 * a.cos());
            let n = reach.cross(half).normalize() * LEAF;
            let points = [root - half, root + half, root + reach];
            self.tri(points, [n; 3]);
            self.tri(points, [-n; 3]);
        }
    }
}

#[test]
fn both_suites_fit_one_reserved_site_with_valid_finishes_and_caps() {
    let m = Meshes::make();
    for shape in [Shape::GardenSeat, Shape::Bistro] {
        let range = m.spans[shape as usize].clone();
        let tris = &m.indices[range.start as usize..range.end as usize];
        assert!(tris.len() / 3 < 512);
        for t in tris.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|id| {
                let v = m.vertices[id as usize];
                let p = Vec3::from(v.position);
                let code = Vec3::from(v.normal).length();
                assert!((code.round() - code).abs() < 0.001 && (1.0..7.001).contains(&code));
                assert!(
                    p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && (-0.001..=1.).contains(&p.y),
                    "{shape:?}, {p:?}"
                );
                p
            });
            assert!((b - a).cross(c - a).length() > 1e-6);
        }
    }
}
