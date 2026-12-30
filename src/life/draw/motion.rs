use super::*;
use crate::life::action::{Task, slots};

fn locus(spot: Spot, r: &Room) -> Vec3 {
    let mut at = r.house.frame.position(spot.point(), spot.level);
    if spot.level == 0 && r.house.tile(0, spot.tile()) == 0 {
        at.y = r.land.height(at.xz()) + 0.024;
    }
    at
}

fn walk(p: &Person, r: &Room, t: &Task, time: f32, pose: &mut Pose) -> (Vec3, f32) {
    let mut spot = p.at;
    let mut at = locus(spot, r);
    let mut amount = time * 2.;
    let mut head = p.facing as f32 * QUARTER;
    for (i, &next) in t.path.iter().take(2).enumerate() {
        let target = locus(next, r);
        let dir = next.point() - spot.point();
        head = (-dir.x).atan2(dir.y);
        if next.level != spot.level {
            let advance = if i == 0 { time } else { 0. };
            let u = (t.stair_step as f32 + advance) / crate::life::house::CLIMB_MINUTES as f32;
            let shift = if dir.x == 0. {
                vec2(-0.25, 0.)
            } else {
                vec2(0., -0.25)
            };
            let centre = r.house.frame.position(spot.point() + shift, spot.level) - at;
            return (steps::stairs(pose, u, at, target, centre), head);
        }
        if amount < 1. {
            steps::flat(
                pose,
                time,
                2. * at.xz().distance(target.xz()),
                stature(&p.bio),
            );
            return (at.lerp(target, amount), head);
        }
        amount -= 1.;
        at = target;
        spot = next;
    }
    pose.walk = 0.;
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

fn animation_phase(now: u64, fraction: f32, id: Id) -> f32 {
    ((now % 4320) as f32 + fraction) * 4.78 + (id % 167) as f32 * 0.761
}

/// A blink can obscure a frozen portrait. Wait half a minute of game
/// time for it to pass, including any second blink in the same sequence.
pub(in crate::life) fn portrait_delay(now: u64, id: Id) -> f64 {
    if blink(animation_phase(now, 0., id)) > 0. {
        0.5
    } else {
        0.
    }
}

fn pose_at(p: &Person, f: &Household, r: &Room, time: (u64, f32)) -> Option<(Vec3, f32, Pose)> {
    let (now, fraction) = time;
    let anim = animation_phase(now, fraction, p.id);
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
            pose.walk = 1.;
            let (pos, angle) = walk(p, r, t, fraction, &mut pose);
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
                } else if let Some(project) = pose.project()
                    && let Some(surface) = project.station()
                {
                    turn = use_angle + PI;
                    let dimensions = if i.turn.is_multiple_of(2) {
                        r.house.frame.scale
                    } else {
                        r.house.frame.scale.yx()
                    };
                    let aim = project.focus(stature(&p.bio));
                    point = base
                        + facing
                            * vec3(
                                surface.x * dimensions.x + aim.x,
                                0.,
                                surface.z * dimensions.y + aim.z,
                            );
                    if obj == Form::Machine {
                        pose.support = Support::Chair;
                        point.y += surface.y - aim.y;
                        pose.sewing = Some((i.id, point));
                    }
                } else if a == Act::Paint && matches!(obj, Form::Easel | Form::Drawing) {
                    turn = use_angle + PI;
                    let dimensions = if i.turn.is_multiple_of(2) {
                        r.house.frame.scale
                    } else {
                        r.house.frame.scale.yx()
                    };
                    let size = vec3(dimensions.x, 1., dimensions.y);
                    let table = obj == Form::Drawing;
                    let progress = (t.elapsed as f32 + fraction) / f32::from(t.minutes.max(1));
                    let canvas = Canvas::posture(table, size, stature(&p.bio), progress);
                    let surface = Canvas::surface(table, size);
                    point = base
                        + facing
                            * vec3(surface.x + canvas.center.x, 0., surface.z + canvas.center.z);
                    pose.canvas = Some(canvas);
                } else if a == Act::Practice && matches!(obj, Form::Guitar | Form::Violin) {
                    use crate::life::catalogue::Style;
                    let electric = matches!(i.product.spec().style, Style::Loft | Style::Studio);
                    let to_stand = base - point;
                    pose.instrument = Some(Instrument {
                        id: i.id,
                        electric,
                        base,
                        turn: facing,
                        approach: base - to_stand.normalize_or_zero() * (0.375 * stature(&p.bio)),
                        facing: (-to_stand.x).atan2(to_stand.z) - r.house.frame.yaw + 0.19,
                        held: 1.,
                    });
                    // A standing player needs space on both sides. Take one
                    // half-step away from the rack if it gives the bow or
                    // neck clearance from a wall. Use only connected floor
                    // cells so a corner cannot put the player in another room.
                    let away = (point - base).xz().normalize_or_zero();
                    let open = f.nav.adjacent(p.at);
                    let mut best = (f32::NEG_INFINITY, point, away);
                    for spot in std::iter::once(p.at).chain(open.iter().copied()) {
                        let origin = locus(spot, r);
                        let shift = origin - point;
                        if shift.y.abs() > 0.08 || shift.xz().dot(away) < -0.05 {
                            continue;
                        }
                        let space = f.nav.adjacent(spot);
                        for ahead in &space {
                            let step = (ahead.x - spot.x, ahead.z - spot.z);
                            let dir = (locus(*ahead, r) - origin).xz().normalize_or_zero();
                            let shoulder = [-1, 1].map(|side| {
                                space.contains(&spot.plus(side * step.1, -side * step.0))
                            });
                            let score = 1.35 * f32::from(shoulder[0])
                                + 1.35 * f32::from(shoulder[1])
                                + dir.dot(away)
                                - 1.25 * shift.length();
                            if score > best.0 {
                                best = (score, point + shift * 0.85, dir);
                            }
                        }
                    }
                    point = best.1;
                    turn = (-best.2.x).atan2(best.2.y) - r.house.frame.yaw;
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
                    let mut dir = base - point;
                    if matches!(a, Act::Fix | Act::Upgrade)
                        || (obj == Form::Fridge
                            && matches!(a, Act::Snack | Act::Eat)
                            && (t.elapsed > 0 || fraction > 0.24))
                    {
                        // Turn into the room with the food or removable part.
                        // Turning into a clear route keeps the hand out
                        // of the door even in a narrow galley.
                        let into_room = -dir.xz().normalize_or_zero();
                        dir = f
                            .nav
                            .adjacent(p.at)
                            .into_iter()
                            .map(|cell| locus(cell, r) - point)
                            .max_by(|a, b| a.xz().dot(into_room).total_cmp(&b.xz().dot(into_room)))
                            .unwrap_or(-dir);
                    }
                    if dir.xz().length() > 0.03 {
                        turn = (-dir.x).atan2(dir.z) - r.house.frame.yaw;
                    }
                }
            }
        }
    }
    let leader = p
        .task
        .as_ref()
        .filter(|t| t.started)
        .and_then(|t| Some((f.person(t.order.together()?)?, t, true)));
    let listener = || {
        let other = f.companion(p.id)?;
        Some((other, other.task.as_ref()?, false))
    };
    if let Some((other, task, speaking)) = leader.or_else(listener) {
        let delta = locus(other.at, r) - point;
        let d = delta.xz().length();
        if d > 0.001 {
            turn = (-delta.x).atan2(delta.z) - r.house.frame.yaw;
        }
        let taller = 1.59 * (stature(&p.bio) - stature(&other.bio)) - delta.y;
        let gaze = taller.atan2(d.max(0.4)).clamp(-0.69, 0.73);
        let moment = (now.saturating_sub(task.began) as f32 + fraction) * 1.11;
        pose.exchange = Some((moment + if speaking { 0. } else { PI }, gaze));
        if !speaking {
            pose.act = Some(match task.order.act {
                Act::Hug | Act::Duet | Act::Marry => task.order.act,
                _ => Act::Chat,
            });
        }
        let action = task.order.act;
        if matches!(action, Act::Gift | Act::Propose | Act::Hug) && d > 0.18 {
            let height = stature(&p.bio);
            let other = stature(&other.bio);
            let gap = Pair::spacing(action, d, height, other);
            let phase = (task.elapsed as f32 + fraction) / f32::from(task.minutes.max(1));
            point += delta * ((d - gap) * 0.5 / d);
            pose.pair = Some(Pair {
                action,
                initiating: speaking,
                phase,
                height,
                other,
                gap,
            });
            pose.act = Some(action);
        }
    }
    Some((point, turn, pose))
}

pub(super) struct Wardrobe {
    profile: Profile,
    look: Outfit,
    mesh: Arc<Sculpture>,
}
impl Sight {
    pub(in crate::life) fn fit_resident(&mut self, p: &Person) -> bool {
        self.dress(p).is_some()
    }
    /// While a new model is being cut, animate the old mesh with the old
    /// rig. A changed head or arm shape must not stretch the previous skin.
    fn dress(&mut self, p: &Person) -> Option<&Wardrobe> {
        if self.worn.len() > 60 {
            self.worn.clear();
        }
        let look = p.bio.look.closet[p.outfit() as usize];
        let same = self.worn.get(&p.id).is_some_and(|old| {
            old.look == look && old.profile.age == p.bio.age && old.profile.look == p.bio.look
        });
        if !same && let Some(mesh) = figure::ready(&p.bio, &look) {
            self.worn.insert(
                p.id,
                Wardrobe {
                    profile: p.bio.clone(),
                    look,
                    mesh,
                },
            );
        }
        self.worn.get(&p.id)
    }
    pub(super) fn resident(
        &mut self,
        p: &Person,
        f: &Household,
        r: &mut Room,
        time: (u64, f32),
        clean: bool,
    ) {
        let Some((goal, angle, mut pose)) = pose_at(p, f, r, time) else {
            self.motion.remove(&p.id);
            return;
        };
        let now = time.0 as f64 + time.1 as f64;
        let track = self
            .motion
            .entry(p.id)
            .or_insert(Track::at(now, goal, angle, pose));
        let (at, turn, mut blend) = track.follow(now, goal, angle, pose);
        if let Some((id, at)) = pose.sewing {
            r.sewing
                .push((id, at, pose.beat, blend.map_or(1., |(_, u)| u)));
        } else if let Some((old, u)) = blend
            && let Some((id, at)) = old.sewing
        {
            r.sewing.push((id, at, old.beat, 1. - u));
        }
        if let Some(paper) = pose.canvas
            && let Some(task) = p.task.as_ref()
            && let Some(id) = task.order.on()
        {
            r.artwork.push((id, task.painting(p.id), paper.progress));
        }
        let frame = r.house.frame;
        let d = at.y - frame.height(r.l);
        if p.at.level != r.l && (d < -0.889 || d >= frame.rise - 0.267) {
            return;
        }
        let rot = yaw(frame.yaw + turn);
        if let Some((from, u)) = &mut blend {
            if let Some(instrument) = &mut pose.instrument {
                instrument.relative(at, rot, *u);
            }
            if let Some(instrument) = &mut from.instrument {
                instrument.relative(at, rot, 1. - *u);
            }
        }
        if pose.support == Support::Bed
            && let Some(task) = p.task.as_ref()
            && let Some(bed) = task.order.on().and_then(|id| r.house.item(id))
        {
            // Reserve the pillow as the person sits down. Pull the covers
            // up during the last part of the motion into bed. The cloth's
            // dimensions are local to this particular scaled mattress.
            let cot = bed.form() == Form::Daybed;
            let axis = if bed.turn.is_multiple_of(2) == cot {
                frame.scale.x
            } else {
                frame.scale.y
            };
            let base = object_origin(r.house, bed, r.land);
            let center = (yaw(frame.yaw + angle).conjugate() * (goal - base)).z;
            let stature = stature(&p.bio);
            let size = stature.min(pose.mattress / 1.76);
            let cm = |v: f32| (v * 100. / axis).round() as i16;
            let pull = blend.map_or(1., |(_, w)| ((w - 0.79) / 0.21).clamp(0., 1.));
            let data = Sleeper {
                pillow: cm(center - 0.692 * size),
                chest: cm(center - 0.43 * size),
                foot: cm(center + 1.01 * size),
                height: (42. * (0.21 + 0.79 * stature) * pull).round() as u8,
            };
            r.resting.push((bed.id, task.slot as usize, data));
        }
        let aim = Target::Person(p.id);
        let accent = (!clean && self.hover == Some(aim)).then(|| vec3(0.418, 0.943, 0.851));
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
            let Some(fit) = self.dress(p) else {
                self.missing += 1;
                return;
            };
            dressed(&fit.profile, &fit.look, pose, fit.mesh.clone(), blend)
        };
        if let Some(fig) = &m.figure {
            let crown = fig.joints[figure::rig::HEAD].at(Vec3::from_slice(&fig.tone.head));
            let head = at + rot * (crown * fig.scale);
            self.heads.push((p.id, head));
            let player = Performance::placed(pose, fig, at, rot)
                .or_else(|| blend.and_then(|(from, _)| Performance::placed(from, fig, at, rot)));
            if let Some(player) = player
                && !self.building
            {
                r.playing.push(player);
            }
            if f.selected == p.id {
                let work = pose
                    .service
                    .map(|v| {
                        v + Vec3::Y
                            * if pose.act == Some(Act::Eat) {
                                0.03
                            } else {
                                0.079
                            }
                    })
                    .or_else(|| {
                        if !matches!(pose.act, Some(Act::Read | Act::Homework | Act::Learn))
                            || pose.walk > 0.
                        {
                            return None;
                        }
                        Some(pose.binding(fig.joints[figure::rig::CHEST]) * fig.scale)
                    })
                    .or_else(|| pose.canvas.map(|paper| paper.aim(fig.scale.y)))
                    .or_else(|| pose.project().map(|p| p.detail(fig.scale.y)))
                    .or_else(|| pose.pair.and_then(Pair::focus))
                    .or_else(|| pose.held_focus(fig));
                let task = p.task.as_ref().filter(|t| t.started);
                let target = task.and_then(|t| t.order.on());
                let seat = task.and_then(|t| t.seat).map(|s| s.id);
                let surface = target
                    .and_then(|id| r.house.item(id))
                    .and_then(|item| r.house.top(item))
                    .map(|i| i.id);
                self.subject = Some(Subject {
                    id: p.id,
                    root: at,
                    head,
                    partner_head: None,
                    carrying: player.is_some() || pose.held_focus(fig).is_some(),
                    work: work
                        .map(|v| at + rot * v)
                        .or_else(|| player.map(Performance::focus)),
                    reach: (work.is_some()
                        && pose.service.is_none()
                        && matches!(
                            pose.act,
                            Some(Act::Drink | Act::Snack | Act::Eat | Act::Takeaway | Act::Share)
                        ))
                    .then(|| {
                        at + rot
                            * (fig.joints[figure::rig::CHEST].at(vec3(0.055, 1.29, 0.26))
                                * fig.scale)
                    }),
                    engaged: blend.map_or(
                        1.,
                        |(old, u)| if old.instrument.is_some() { 1. - u } else { u },
                    ),
                    front: -frame.yaw - turn,
                    lying: matches!(pose.support, Support::Bed),
                    support: [target, seat, surface],
                    partner: task
                        .and_then(|t| t.order.together())
                        .and_then(|id| f.person(id))
                        .or_else(|| f.companion(p.id))
                        .map(|other| other.id),
                });
            }
        }
        let height = m.height();
        let width = stature(&p.bio).clamp(0.649, 1.084);
        self.handles.push((p.id, at + Vec3::Y * (height + 0.185)));
        let half = if blend.is_none() && matches!(pose.support, Support::Bed) {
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

/// A render-time transition lives only while the resident is on screen.
/// Nothing feeds back into navigation or gets written into a save.
#[derive(Clone, Copy)]
struct Transfer {
    from: Vec3,
    pose: Pose,
    start: f64,
    duration: f32,
}
pub(super) struct Track {
    last: f64,
    position: Vec3,
    angle: f32,
    pose: Pose,
    transition: Option<Transfer>,
}
impl Track {
    fn at(last: f64, position: Vec3, angle: f32, pose: Pose) -> Self {
        Self {
            last,
            position,
            angle,
            pose,
            transition: None,
        }
    }
    fn follow(
        &mut self,
        now: f64,
        goal: Vec3,
        angle: f32,
        pose: Pose,
    ) -> (Vec3, f32, Option<(Pose, f32)>) {
        let dt = (now - self.last) as f32;
        let changed = self.pose.act != pose.act
            || self.pose.pair.map(|p| p.initiating) != pose.pair.map(|p| p.initiating)
            || self.pose.instrument.map(|i| i.id) != pose.instrument.map(|i| i.id)
            || self.pose.support != pose.support
            || (self.pose.walk > 0.) != (pose.walk > 0.);
        // Time jumps, loading a game, remodelling and changing homes are cuts.
        if !(0.0..=0.27).contains(&dt) || self.position.distance(goal) > 2.85 {
            *self = Self::at(now, goal, angle, pose);
            return (goal, angle, None);
        }
        if changed {
            let distance = self.position.distance(goal);
            let duration = if [self.pose.support, pose.support].contains(&Support::Bed) {
                1.08
            } else if self.pose.instrument.is_some() || pose.instrument.is_some() {
                1.56
            } else if self.pose.support != pose.support {
                0.76 + distance * 0.32
            } else if let Some(pair) = pose.pair.or(self.pose.pair) {
                match pair.action {
                    Act::Propose => 0.94,
                    Act::Hug => 0.62,
                    _ => 0.46,
                }
            } else if distance > 0.22 {
                0.28 + 0.38 * distance
            } else {
                0.227
            };
            self.transition = Some(Transfer {
                from: self.position,
                pose: self.pose,
                start: self.last,
                duration,
            });
        }
        self.last = now;
        self.pose = pose;
        let last = self.position;
        self.position = goal;
        let blend = self.transition.and_then(|transfer| {
            let t = ((now - transfer.start) as f32 / transfer.duration).clamp(0., 1.);
            if t >= 1. {
                self.transition = None;
                return None;
            }
            let u = t * t * (3. - 2. * t);
            // Come up off the seat before stepping away from it.
            self.position = transfer.from.lerp(goal, u);
            Some((transfer.pose, u))
        });
        // Turn to the stand and keep the chest still while gripping the
        // neck. Reverse those beats when setting the instrument down.
        let mut angle = angle;
        if let Some((old, u)) = blend
            && let Some(instrument) = old.instrument.or(pose.instrument)
        {
            let held = if pose.instrument.is_some() { u } else { 1. - u };
            if (pose.instrument.is_some() && held < 0.57)
                || (old.instrument.is_some() && held > 0.072)
            {
                angle = instrument.facing;
            }
            // Step back while lifting the neck, before swinging the
            // instrument sideways. The playing mark clears nearby walls.
            let near = crate::land::smooth(0., 0.19, held);
            let raised = crate::land::smooth(0.31, 0.61, held);
            let mark = if pose.instrument.is_some() {
                goal
            } else {
                self.transition.unwrap().from
            };
            self.position = self
                .position
                .lerp(instrument.approach.lerp(mark, raised), near);
        }
        // When someone is lying down, turning the hips also moves the head
        // along a long arc. Hold the bearing near the pillow and turn as
        // they sit up. Set the bearing early on the way into bed.
        let turn_rate = match blend {
            Some((from, u)) if from.support == Support::Bed => 1.48 + 5.97 * u * u,
            Some((_, u)) if pose.support == Support::Bed => 1.48 + 5.97 * (1. - u).powi(2),
            Some((from, u))
                if pose.instrument.is_some() && u > 0.57 && from.instrument.is_none() =>
            {
                5.17
            }
            Some((from, u)) if from.instrument.is_some() && u < 0.928 => 4.92,
            _ => 7.45,
        };
        let limit = dt * turn_rate;
        let delta = (angle - self.angle + PI).rem_euclid(2. * PI) - PI;
        self.angle = (self.angle + delta.clamp(-limit, limit)).rem_euclid(2. * PI);
        // A person leaving a seat may already have a new walking target.
        // Do not allow the moving endpoint to fling them across the floor.
        let advance = self.position - last;
        if advance.length_squared() > 0.00000001 {
            self.position = last + advance.clamp_length_max(2.23 * dt);
        }
        (self.position, self.angle, blend)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rise_from_the_pillow_before_turning_to_leave() {
        let bed = Pose {
            support: Support::Bed,
            ..Default::default()
        };
        let walk = Pose {
            walk: 1.,
            ..Default::default()
        };
        for side in [-1., 1.] {
            let mut track = Track::at(0., Vec3::ZERO, 0., bed);
            let mut last = 0f32;
            let mut previous = 0.;
            for t in 1..=38 {
                let (_, angle, blend) =
                    track.follow(f64::from(t) / 32., Vec3::X, side * 3.13, walk);
                let rise = blend.map_or(1., |(_, u)| u);
                let change = (angle - last).sin().atan2((angle - last).cos()).abs();
                assert!(rise >= previous && change <= 0.24);
                if rise < 0.32 {
                    assert!(change < 0.071);
                }
                previous = rise;
                last = angle;
            }
            assert!((last - side * 3.13).cos() > 0.9999);
        }
    }

    #[test]
    fn standing_up_takes_time_and_pause_stops_it() {
        let seated = Pose {
            support: Support::Chair,
            ..Pose::default()
        };
        let seat = vec3(0., 0.46, 0.);
        let walk = Pose {
            walk: 1.,
            ..Pose::default()
        };
        let mut track = Track::at(41., seat, -0.4, seated);
        let (p, f, blend) = track.follow(41.02, Vec3::X, PI, walk);
        assert!(p.distance(seat) < 0.01 && blend.unwrap().1 < 0.01);
        assert!((f - (2. * PI - 0.4)).abs() < 0.18);
        let (paused, angle, same) = track.follow(41.02, Vec3::X, PI, walk);
        assert_eq!((p, f, blend.unwrap().1), (paused, angle, same.unwrap().1));
        let mut last = p;
        for i in 2..=60 {
            let (point, _, _) = track.follow(41. + i as f64 / 50., Vec3::X, PI, walk);
            assert!(point.distance(last) < 0.048);
            last = point;
        }
        assert!(last.distance(Vec3::X) < 0.0001 && track.transition.is_none());
        let (reloaded, _, blend) = track.follow(123., seat, 2., seated);
        assert!(blend.is_none() && reloaded == seat);
    }
}
