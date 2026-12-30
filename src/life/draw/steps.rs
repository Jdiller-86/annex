//! A planted shoe stays on its tread while the other leg swings. Compute
//! support in world metres first, even for a short child on a tall flight.
use super::*;
use crate::{land::smooth, life::house::RISERS};

/// Local y,z of a shoe measured from the departure landing. On the way
/// down, the first tread is level with the upper floor.
fn contact(n: usize, rise: f32, run: f32) -> Vec3 {
    if n == 0 {
        return Vec3::ZERO;
    }
    if n > RISERS {
        return vec3(0., rise, run);
    }
    let count = RISERS as f32;
    let y = (n - usize::from(rise < 0.)) as f32 * rise / count;
    // The ankle sits behind the ball of the foot.
    let z = run * (0.25 + (n as f32 - 0.5) * 3. / count) / 3.5 - 0.048;
    vec3(0., y, z)
}

fn flight(u: f32, rise: f32, run: f32) -> (Vec3, [Vec3; 2], f32) {
    // Finish with both feet on the landing. Ease laterally away from the
    // navigation cell towards the centre of the staircase between rails.
    let phase = u.clamp(0., 1.) * (RISERS + 2) as f32;
    let j = phase.floor() as usize;
    let swing = phase.fract();
    let stand = contact(j, rise, run);
    let take = contact(j.saturating_sub(1), rise, run);
    let land = contact(j + 1, rise, run);
    let mut moving = take.lerp(land, smooth(0.10, 0.91, swing));
    let lift = if rise > 0. {
        smooth(0., 0.69, swing)
    } else {
        smooth(0.31, 1., swing)
    };
    moving.y = take.y + (land.y - take.y) * lift + 0.085 * (PI * swing).sin().powi(2);
    let mut feet = [stand; 2];
    feet[(j + 1) % 2] = moving;
    let root = (stand + take.lerp(land, swing)) * 0.5;
    (root, feet.map(|p| p - root), (phase - 0.5) * PI)
}

pub(super) fn stairs(pose: &mut Pose, u: f32, from: Vec3, to: Vec3, center: Vec3) -> Vec3 {
    let run = from.xz().distance(to.xz());
    let (root, feet, beat) = flight(u, to.y - from.y, run);
    pose.soles = Some(feet);
    pose.beat = beat;
    let middle = smooth(0., 0.155, u) * smooth(0., 0.155, 1. - u);
    let fwd = (to - from).with_y(0.).normalize_or_zero();
    from + fwd * root.z + Vec3::Y * root.y + center * middle
}

pub(super) fn flat(pose: &mut Pose, fraction: f32, speed: f32, k: f32) {
    // Two paces per second for an adult. Half a metre is too far for
    // little legs, so children take more steps over the same route.
    let cycles = if k < 0.72 { 2. } else { 1. };
    let phase = fraction * cycles * 2.;
    let swing = phase.fract();
    let travel = speed * 0.5 / cycles;
    let mut feet = [Vec3::Z * (travel * (0.5 - swing)); 2];
    feet[(phase as usize + 1) % 2] = vec3(
        0.,
        0.088 * k * (PI * swing).sin().powi(2),
        travel * (2. * smooth(0., 1., swing) - swing - 0.5),
    );
    pose.soles = Some(feet);
    pose.beat = (phase - 0.5) * PI;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_ways_plant_a_foot_on_every_tread() {
        for rise in [2.85, -3.6] {
            for run in [3.1, 3.5, 3.65] {
                let mut last = Vec3::ZERO;
                for i in 0..=(RISERS + 2) * 100 {
                    let t = i as f32 / 100.;
                    let (root, feet, _) = flight(t / (RISERS + 2) as f32, rise, run);
                    let landed = (t + 0.00001) as usize;
                    let contact = contact(landed, rise, run);
                    assert!((root + feet[landed % 2]).distance(contact) < 0.0001);
                    assert!(
                        root.distance(last) < 0.004,
                        "jump at {t}: {root} from {last}"
                    );
                    if landed > 0 && landed <= RISERS {
                        let level = (landed - usize::from(rise < 0.)) as f32;
                        assert!((contact.y - level * rise / RISERS as f32).abs() < 0.0001);
                    }
                    last = root;
                }
                assert!(last.distance(vec3(0., rise, run)) < 0.00001);
            }
        }
    }
    #[test]
    fn planted_shoes_do_not_skate_along_the_route() {
        let mut pose = Pose::default();
        for k in [0.52, 1.] {
            for tick in 0..100 {
                let t = tick as f32 / 100.;
                flat(&mut pose, t, 1.13, k);
                let step = if k < 0.72 { 0.25 } else { 0.5 };
                let i = (t / step) as usize;
                let foot = pose.soles.unwrap()[i % 2];
                assert_eq!(foot.y, 0.);
                assert!((foot.z + 1.13 * t - 1.13 * step * (i as f32 + 0.5)).abs() < 0.0001);
            }
        }
    }
}
