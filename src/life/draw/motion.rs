use super::*;
use crate::life::action::{Task, slots};

fn locus(spot: Spot, r: &Room) -> Vec3 {
    let mut at = r.house.frame.position(spot.point(), spot.level);
    if spot.level == 0 && r.house.tile(0, spot.tile()) == 0 {
        at.y = r.land.height(at.xz()) + 0.024;
    }
    at
}

fn walk(p: &Person, r: &Room, t: &Task, time: f32) -> (Vec3, f32) {
    let mut spot = p.at;
    let mut at = locus(spot, r);
    let mut amount = time * 2.;
    let mut head = p.facing as f32 * QUARTER;
    for (i, &next) in t.path.iter().take(2).enumerate() {
        let target = locus(next, r);
        let dir = next.point() - spot.point();
        head = (-dir.x).atan2(dir.y);
        if next.level != spot.level {
            let advance = if i == 0 { time } else { amount.max(0.) * 0.5 };
            let u = (t.stair_step as f32 + advance) / 5.;
            let mut loc = at.lerp(target, u);
            loc.y = at.y + (target.y - at.y) * ((u - 0.047) / 0.906).clamp(0., 1.);
            return (loc, head);
        }
        if amount < 1. {
            return (at.lerp(target, amount), head);
        }
        amount -= 1.;
        at = target;
        spot = next;
    }
    (at, head)
}

/// Shut in a moment and open a little slower. Now and then twice in a row.
fn blink(t: f32) -> f32 {
    let u = t.rem_euclid(23.);
    let once = |u: f32| match u {
        0.0..0.25 => u / 0.25,
        0.25..0.8 => (0.8 - u) / 0.55,
        _ => 0.,
    };
    let again = if (t / 23.).floor().rem_euclid(3.) == 1. {
        once(u - 1.2)
    } else {
        0.
    };
    once(u).max(once(u - 11.5)).max(again)
}

fn pose_at(p: &Person, f: &Household, r: &Room, time: (u64, f32)) -> Option<(Vec3, f32, Pose)> {
    let (now, fraction) = time;
    let anim = ((now % 4320) as f32 + fraction) * 4.78 + (p.id % 167) as f32 * 0.761;
    let mut pose = Pose {
        energy: p.mood(now) as f32 * 0.01,
        beat: anim,
        manner: (p.id % 997) as u32,
        // The room lens stands about four times further back.
        detail: r.eye.distance(p.at.point()) < 60.,
        blink: blink(anim),
        emotion: p.emotion(now),
        ..Default::default()
    };
    let mut point = locus(p.at, r);
    let mut turn = p.facing as f32 * QUARTER;
    if let Some(t) = &p.task {
        if t.away() {
            return None;
        }
        if t.walking() {
            let (pos, angle) = walk(p, r, t, fraction);
            pose.walk = 1.;
            pose.beat = anim * 1.17;
            return Some((pos, angle, pose));
        }
        if t.started {
            let a = t.order.act;
            pose.act = Some(a);
            let target = t.order.on().and_then(|id| r.house.item(id)).copied();
            pose.item = target.map(Item::form);
            if let Some(i) = t.seat.and_then(|s| r.house.item(s.id)).copied().or(target) {
                let obj = i.form();
                let use_angle = i.turn as f32 * QUARTER;
                let base = object_origin(r.house, &i, r.land);
                let facing = yaw(use_angle + r.house.frame.yaw);
                let width = i.product.spec().size[0] as f32 * 0.5;
                let n = slots(i) as f32;
                let slot = t.seat.map_or(t.slot, |s| s.slot);
                let seat = width * ((slot as f32 + 0.5) / n - 0.5);
                if obj.seat()
                    && (t.seat.is_some()
                        || matches!(a, Act::Rest | Act::Nap | Act::Read | Act::Think))
                {
                    turn = use_angle;
                    pose.support = Support::Chair;
                    point = base
                        + facing
                            * vec3(
                                seat,
                                match obj {
                                    Form::Stool => 0.684,
                                    Form::Deckchair => 0.337,
                                    _ => 0.46,
                                },
                                if t.seat.is_some() && obj == Form::Chair {
                                    -0.045
                                } else {
                                    0.022
                                },
                            );
                    if obj == Form::Chair
                        && let Some(table) = target
                        && t.seat.is_some()
                    {
                        // A table leg stands just outside each corner of the seat.
                        // Slide in towards the middle to leave both knees clear.
                        let delta =
                            facing.conjugate() * (object_origin(r.house, &table, r.land) - point);
                        let [w, d] = table.size();
                        let wide = if i.turn.is_multiple_of(2) { w } else { d };
                        let side = (delta.x.abs() - wide as f32 * 0.25 + 0.39).clamp(0., 0.142)
                            * delta.x.signum();
                        point += facing * Vec3::X * side;
                        if a == Act::Eat {
                            let edge = if i.turn.is_multiple_of(2) { d } else { w };
                            let depth = (delta.z - edge as f32 * 0.25 + 0.186).max(0.434);
                            let y = table.form().surface().unwrap_or(0.76) + delta.y;
                            pose.service = Some(vec3(0., y, depth));
                        }
                    }
                } else if obj == Form::Cooker && matches!(a, Act::Meal | Act::Serve | Act::Bake) {
                    turn = use_angle + PI;
                    let scale = if i.turn.is_multiple_of(2) {
                        r.house.frame.scale
                    } else {
                        r.house.frame.scale.yx()
                    };
                    let x = if width > 1.29 {
                        0.
                    } else {
                        let side = (facing.conjugate() * (point - base)).x;
                        (width - 0.09) * 0.25 * scale.x * if side < 0. { -1. } else { 1. }
                    };
                    let pan = base + facing * vec3(x, 0.976, 0.202 * scale.y);
                    let reach = 0.54 * scale.y.clamp(0.95, 1.1);
                    point = pan + facing * vec3(0., -0.976, reach);
                    pose.service = Some(vec3(0., 0.976, reach));
                } else if obj.bed() && matches!(a, Act::Sleep | Act::Nap | Act::Rest | Act::Read) {
                    let bunk = obj == Form::Bunk;
                    turn = use_angle - if obj == Form::Daybed { QUARTER } else { 0. };
                    pose.support = if matches!(a, Act::Sleep | Act::Nap) {
                        Support::Bed
                    } else {
                        Support::Chair
                    };
                    let cot = obj == Form::Daybed;
                    let scale = if i.turn.is_multiple_of(2) {
                        r.house.frame.scale
                    } else {
                        r.house.frame.scale.yx()
                    };
                    let length = if cot {
                        (width - 0.09) * scale.x
                    } else {
                        (i.product.spec().size[1] as f32 * 0.5 - 0.09) * scale.y
                    };
                    pose.mattress = (length - 0.18).max(1.48);
                    let over = if bunk || cot { 0. } else { seat * scale.x };
                    let pillow = 0.33 - length * 0.5;
                    let along = if matches!(pose.support, Support::Chair) {
                        (length * 0.5 - 0.226).min(0.81)
                    } else {
                        let size = stature(&p.bio).min(pose.mattress / 1.76);
                        (pillow + 0.70 * size).min(length * 0.5 - 0.112 - 0.912 * size)
                    };
                    point = base
                        + yaw(turn + r.house.frame.yaw)
                            * vec3(
                                over,
                                0.579 + if bunk { 1.13 * t.slot as f32 } else { 0. },
                                along,
                            );
                } else if a == Act::Toilet {
                    turn = use_angle;
                    pose.support = Support::Chair;
                    point = base + facing * vec3(0., 0.452, 0.104);
                } else if a == Act::Shower || a == Act::Bath {
                    // Privacy. The shower enclosure or bath screen hides the resident.
                    turn = use_angle;
                    point = base + Vec3::Y * 0.096;
                    if a == Act::Bath {
                        turn += QUARTER;
                        pose.support = Support::Chair;
                    }
                } else if a == Act::Workout && matches!(obj, Form::Bike | Form::Treadmill) {
                    turn = use_angle + PI;
                    point = base + facing * vec3(0., 0.253, 0.041);
                    if obj == Form::Bike {
                        point += Vec3::Y * 0.592;
                        pose.support = Support::Chair;
                    } else {
                        pose.walk = 1.;
                    }
                } else if a == Act::Stretch && obj == Form::Yoga {
                    point = base + Vec3::Y * 0.022;
                    turn = use_angle;
                } else {
                    let dir = base - point;
                    if dir.xz().length() > 0.03 {
                        turn = (-dir.x).atan2(dir.z) - r.house.frame.yaw;
                    }
                }
            }
        }
    } else if let Some(other) = f.companion(p.id) {
        let delta = locus(other.at, r) - point;
        turn = (-delta.x).atan2(delta.z) - r.house.frame.yaw;
        pose.act = Some(Act::Chat);
    }
    Some((point, turn, pose))
}

impl Sight {
    /// A new outfit takes a moment to make. The old one stays on until then.
    fn dress(&mut self, p: &Person) -> Option<(Outfit, Arc<Sculpture>)> {
        let look = p.bio.look.closet[p.outfit() as usize];
        if let Some(s) = figure::ready(&p.bio, &look) {
            if self.worn.len() > 60 {
                self.worn.clear();
            }
            self.worn.insert(p.id, (look, s));
        }
        self.worn.get(&p.id).cloned()
    }
    pub(super) fn resident(
        &mut self,
        p: &Person,
        f: &Household,
        r: &mut Room,
        time: (u64, f32),
        clean: bool,
    ) {
        let Some((at, turn, pose)) = pose_at(p, f, r, time) else {
            return;
        };
        let frame = r.house.frame;
        let d = at.y - frame.height(r.l);
        if p.at.level != r.l && (d < -0.889 || d >= frame.rise - 0.267) {
            return;
        }
        let rot = yaw(frame.yaw + turn);
        let aim = Target::Person(p.id);
        let accent = (self.hover == Some(aim)).then(|| vec3(0.418, 0.943, 0.851));
        let mut m = if matches!(pose.act, Some(Act::Shower | Act::Bath)) {
            let mut m = Model::default();
            let n = if pose.act == Some(Act::Bath) {
                1.421
            } else {
                0.745
            };
            m.round([0., 1.036, 0.314], [n, 1.95, 0.018], Paint(0xadcbd0, 16));
            m.rod(
                [-n * 0.5, 2.01, 0.317],
                [n * 0.5, 2.01, 0.317],
                0.034,
                CHROME,
            );
            for j in 0..9 {
                let t = pose.beat * 0.42 + j as f32 * 0.742;
                let y = t.rem_euclid(1.);
                m.orb(
                    [0.319 * t.sin(), 1.634 + y * 0.652, 0.276 * t.cos()],
                    [0.114, 0.107, 0.118],
                    Paint(0xdee9ec, 5),
                );
            }
            m
        } else {
            let Some((look, sculpture)) = self.dress(p) else {
                return;
            };
            dressed(&p.bio, &look, pose, sculpture)
        };
        if f.selected == p.id
            && let Some(fig) = &m.figure
        {
            let crown = fig.joints[figure::rig::HEAD].at(Vec3::from_slice(&fig.tone.head));
            self.subject = Some(Subject {
                id: p.id,
                root: at,
                head: at + rot * (crown * fig.scale),
                front: -frame.yaw - turn,
                lying: matches!(pose.support, Support::Bed),
                support: p
                    .task
                    .as_ref()
                    .filter(|t| t.started)
                    .and_then(|t| t.seat.map(|s| s.id).or_else(|| t.order.on())),
                partner_head: p
                    .task
                    .as_ref()
                    .filter(|t| t.started)
                    .and_then(|t| t.order.together())
                    .and_then(|id| f.person(id))
                    .or_else(|| f.companion(p.id))
                    .map(|other| locus(other.at, r) + Vec3::Y * (1.52 * stature(&other.bio))),
            });
        }
        let height = m.height();
        let width = stature(&p.bio).clamp(0.649, 1.084);
        self.handles.push((p.id, at + Vec3::Y * (height + 0.185)));
        let half = if matches!(pose.support, Support::Bed) {
            vec3(0.267, 0.194, 0.886) * width
        } else {
            vec3(0.251 * width, height * 0.5, 0.169 * width)
        };
        self.hits.push(Hit {
            at: at + Vec3::Y * half.y,
            inv: rot.conjugate(),
            half,
            target: aim,
        });
        if !clean && f.selected == p.id && matches!(pose.support, Support::Feet) {
            m.part(
                Solid::Loop,
                [0., 0.036, 0.],
                [0.745, 0.028, 0.745],
                Paint(0x75eac6, 18),
            );
        }
        m.emit(r.out, rot, at, Vec3::ONE, accent);
    }
}
