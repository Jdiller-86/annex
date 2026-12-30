//! A pocket street map, driven by the very same path and commute times
//! that the family uses. A map is rebuilt only for a changed itinerary,
//! network or screen rectangle. No traffic agents or camera switches.
use super::live::below;
use super::*;
use crate::{
    city::Zone,
    life::{action::Task, neighborhood::Journey},
};
use egui::{Mesh, Shape};
use std::sync::Arc;

#[derive(PartialEq)]
struct MapKey {
    bounds: Rect,
    from: Vec2,
    to: Vec2,
    revision: u64,
    seed: u32,
}
struct Chart {
    key: MapKey,
    mesh: Arc<Mesh>,
    path: Vec<Pos2>,
    lengths: Vec<f32>,
    journey: Journey,
    metres_per_point: f32,
}
#[derive(Default)]
pub(super) struct Trips {
    choice: usize,
    view: Option<Chart>,
}

fn block(m: &mut Mesh, corners: [Pos2; 4], color: Color) {
    let first = m.vertices.len() as u32;
    for p in corners {
        m.colored_vertex(p, color);
    }
    m.add_triangle(first, first + 1, first + 2);
    m.add_triangle(first, first + 2, first + 3);
}
fn segment(m: &mut Mesh, a: Pos2, b: Pos2, width: f32, color: Color) {
    if (a - b).length_sq() < 0.001 {
        return;
    }
    let dir = (b - a).normalized() * (0.5 * width);
    let v = dir.rot90();
    block(
        m,
        [a - dir + v, b + dir + v, b + dir - v, a - dir - v],
        color,
    );
}
impl Chart {
    fn build(g: &Game, f: &Household, key: MapKey) -> Option<Self> {
        let city = &g.city;
        let journey = Journey::plan(city, &g.simulation, f.address, key.to)?;
        let mut mesh = Mesh::default();
        let r = key.bounds;
        let (lo, hi) = journey
            .via
            .iter()
            .copied()
            .fold((key.from, key.from), |(lo, hi), p| (lo.min(p), hi.max(p)));
        let centre = (lo + hi) * 0.5;
        let px = ((r.width() - 85.) / (hi.x - lo.x).max(165.))
            .min((r.height() - 78.) / (hi.y - lo.y).max(115.));
        let screen = |world: Vec2| {
            let d = (world - centre) * px;
            r.center() + v(d.x, d.y)
        };
        // Gentle relief and real water contours under parcels and roads.
        let grid = 44;
        let scale = r.size() / (grid as f32);
        for j in 0..grid {
            for i in 0..grid {
                let pos = r.min + v(i as f32 * scale.x, j as f32 * scale.y);
                let dt = (pos + scale * 0.5 - r.center()) / px;
                let pos_w = centre + vec2(dt.x, dt.y);
                let h = g.land.height(pos_w);
                let shade = (h.clamp(0., 140.) * 0.11) as u8;
                let color = if !crate::land::inside(pos_w) {
                    DEEP
                } else if h < 0. {
                    Color::from_rgb(27, 64, 88)
                } else {
                    Color::from_rgb(34 + shade, 57 + shade, 54 + shade)
                };
                mesh.add_colored_rect(Rect::from_min_size(pos, scale + v(0.35, 0.35)), color);
            }
        }
        let in_frame = |p: Pos2, radius: f32| r.expand(radius * px).contains(p);
        for lot in &city.lots {
            if !in_frame(screen(lot.parcel.pos), lot.parcel.size.length()) {
                continue;
            }
            let c = match lot.zone {
                Zone::Housing => Color::from_rgb(69, 96, 82),
                Zone::Office | Zone::Commerce => Color::from_rgb(58, 83, 100),
                Zone::Industry => Color::from_rgb(106, 91, 68),
                Zone::Farm => Color::from_rgb(103, 106, 66),
            };
            block(
                &mut mesh,
                lot.parcel.corners().map(screen),
                if lot.stage == 0 {
                    Color::from_rgb(47, 67, 60)
                } else {
                    c
                },
            );
        }
        for lot in &city.sites {
            if !in_frame(screen(lot.parcel.pos), lot.parcel.size.length()) {
                continue;
            }
            block(
                &mut mesh,
                lot.parcel.corners().map(screen),
                Color::from_rgb(94, 93, 120),
            );
        }
        for &edge in &city.roads.edges {
            let a = screen(city.roads.nodes[edge.a]);
            let b = screen(city.roads.nodes[edge.b]);
            let width = (edge.kind.width() * px * 0.77).clamp(1., 14.);
            if !r.expand(width).intersects(Rect::from_two_pos(a, b)) {
                continue;
            }
            segment(&mut mesh, a, b, width, Color::from_rgb(129, 146, 150));
        }
        let path = journey.via.iter().copied().map(screen).collect::<Vec<_>>();
        let mut lengths = vec![0.];
        for pair in path.windows(2) {
            lengths.push(lengths.last().copied().unwrap() + pair[0].distance(pair[1]));
            segment(&mut mesh, pair[0], pair[1], 7., DEEP);
        }
        for pair in path.windows(2) {
            segment(&mut mesh, pair[0], pair[1], 4., FOAM);
        }
        Some(Self {
            key,
            mesh: Arc::new(mesh),
            path,
            lengths,
            journey,
            metres_per_point: px.recip(),
        })
    }
    fn position(&self, progress: f32) -> Pos2 {
        let at = progress.clamp(0., 1.) * self.lengths.last().copied().unwrap_or_default();
        let i = self
            .lengths
            .partition_point(|&d| d < at)
            .min(self.path.len() - 1);
        if i == 0 {
            return self.path[0];
        }
        let t = (at - self.lengths[i - 1]) / (self.lengths[i] - self.lengths[i - 1]).max(0.001);
        self.path[i - 1].lerp(self.path[i], t)
    }
    fn paint(&self, p: &Painter, progress: Option<f32>) {
        let r = self.key.bounds;
        let p = &p.with_clip_rect(r);
        p.add(Shape::mesh(self.mesh.clone()));
        let a = self.path[0];
        let b = *self.path.last().unwrap();
        let together = a.distance(b) < 36.;
        for (pos, symbol, c) in [(a, Icon::House, PAPER), (b, Icon::Pin, GOLD)] {
            let pos = if together {
                pos + v(if c == PAPER { -19. } else { 19. }, 0.)
            } else {
                pos
            };
            p.circle_filled(pos, 14., DEEP);
            p.circle_stroke(pos, 14., Stroke::new(1.75, c));
            glyph(p, symbol, pos, 17., c);
        }
        if let Some(t) = progress {
            let point = self.position(t);
            p.circle_filled(point, 7., DEEP);
            p.circle_filled(point, 5., FOAM);
            p.circle_filled(point, 2.5, PAPER);
        }
        let unit = [10., 20., 50., 100., 200., 500., 1000., 2000.]
            .into_iter()
            .rev()
            .find(|&m| m / self.metres_per_point < 70.)
            .unwrap_or(5.);
        let base = r.left_bottom() + v(9., -10.);
        let end = base + v(unit / self.metres_per_point, 0.);
        box_fill(
            p,
            rect(base.x - 5., base.y - 19., end.x - base.x + 67., 26.),
            1,
            DEEP,
        );
        p.line_segment([base, end], Stroke::new(2., PAPER));
        txt(
            p,
            end.x + 6.,
            base.y - 5.,
            format!("{unit:0.0} m"),
            13.,
            PAPER,
        );
        rim(p, r, 0, theme::LINE);
    }
}

fn distance(t: &Task, fraction: f32) -> (f32, &'static str, u16) {
    if !t.started {
        return (
            0.,
            "Getting to the door",
            t.remaining().saturating_sub(t.minutes).max(1),
        );
    }
    let time = (t.elapsed as f32 + fraction).min(t.minutes as f32);
    let travel = t.travel.max(1) as f32;
    if time < travel {
        return (time / travel, "On the way", (travel - time).ceil() as u16);
    }
    let left = t.minutes as f32 - time;
    if left <= travel {
        return (left / travel, "Heading home", left.ceil() as u16);
    }
    (1., "At the destination", (left - travel).ceil() as u16)
}

impl Desk {
    pub(super) fn routes(&mut self, ui: &Ui, r: Rect, g: &Game) {
        let w = g.life.world.as_ref().unwrap();
        let f = w.live().unwrap();
        let m = f.active();
        let p = ui.painter();
        let live = m.task.as_ref().filter(|t| t.place.is_some());
        let mut choices = Vec::new();
        if m.work.trade.shift().is_some() {
            choices.push(if m.work.trade == Trade::Student {
                Act::School
            } else {
                Act::Shift
            });
        }
        choices.extend_from_slice(action::OUTINGS);
        choices.retain(|a| a.place(m).is_some_and(|s| f.district.travel(s).is_some()));
        if live.is_none() && choices.is_empty() {
            wrap(
                p,
                r,
                "No destinations on this road network. Connect to a workplace, park, shop or another neighbourhood.",
                14.,
                PAPER,
            );
            return;
        }
        let width = r.width();
        let row = inset(r, 0., 0., width, 33.);
        let a = if let Some(t) = live {
            fit_text(
                p,
                row,
                format!("{}   ·   {}", m.bio.first, t.name()),
                16.,
                GOLD,
            );
            t.order.act
        } else {
            if icon(
                ui,
                inset(row, 0., 0., 35., 33.),
                Icon::Left,
                false,
                "Previous outing",
            ) {
                self.trips.choice = (self.trips.choice + choices.len() - 1) % choices.len();
            }
            if icon(
                ui,
                inset(row, width - 35., 0., 35., 33.),
                Icon::Right,
                false,
                "Next outing",
            ) {
                self.trips.choice = (self.trips.choice + 1) % choices.len();
            }
            let choice = choices[self.trips.choice % choices.len()];
            mid(
                p,
                inset(row, 36., 0., width - 72., 33.),
                choice.name(),
                15.,
                GOLD,
            );
            choice
        };
        let rect = below(r, 42.);
        let bounds = inset(rect, 0., 0., width, rect.height() - 164.);
        let place = live.and_then(|t| t.place).or_else(|| a.place(m));
        let destination = place.and_then(|kind| f.district.travel(kind));
        let host = live
            .and_then(|t| t.meeting)
            .and_then(|v| w.index(v.host))
            .map(|k| w.families[k].address);
        let Some(end) = host.map(|a| a.at).or_else(|| destination.map(|d| d.at)) else {
            wrap(
                p,
                bounds,
                "This destination is no longer reachable.",
                14.,
                GOLD,
            );
            return;
        };
        let key = MapKey {
            bounds,
            from: f.address.at,
            to: end,
            revision: g.simulation.revision,
            seed: g.land.seed,
        };
        if self.trips.view.as_ref().is_none_or(|c| c.key != key) {
            self.trips.view = Chart::build(g, f, key);
        }
        let Some(chart) = &self.trips.view else {
            wrap(
                p,
                bounds,
                "This route has been interrupted. Check the road connection.",
                14.,
                GOLD,
            );
            return;
        };
        let progress = live.map(|t| distance(t, w.clock.fraction as f32));
        chart.paint(p, progress.map(|(t, _, _)| t));
        let bottom = below(rect, bounds.height() + 7.);
        let name = host
            .map(|address| address.title())
            .unwrap_or_else(|| destination.unwrap().kind.name().to_string());
        let time = live.map_or(chart.journey.minutes, |t| t.travel);
        let by_bus = live
            .and_then(|t| t.meeting)
            .map_or(chart.journey.by_bus, |v| v.by_bus);
        let length = chart.lengths.last().copied().unwrap_or_default() * chart.metres_per_point;
        let km = if length >= 1000. {
            format!("{:0.1} km", length * 0.001)
        } else {
            format!("{length:0.0} m")
        };
        let how = if length < 0.05 {
            "Same building"
        } else if by_bus {
            "With transit"
        } else {
            "By road"
        };
        for (j, (what, label, col)) in [
            (Icon::House, f.address.title(), PAPER),
            (Icon::Pin, name, GOLD),
        ]
        .into_iter()
        .enumerate()
        {
            let y = bottom.top() + 15. + j as f32 * 27.;
            glyph(p, what, pt(bottom.left() + 13., y), 19., col);
            fit_text(
                p,
                super::rect(bottom.left() + 31., y - 11., width - 35., 22.),
                label,
                14.,
                col,
            );
        }
        divider(p, inset(bottom, 3., 57., width - 6., 1.));
        fit_text(
            p,
            inset(bottom, 4., 64., width - 8., 23.),
            format!("{how}    ·    {km}    ·    {time} min each way"),
            13.5,
            FOAM,
        );
        let action_button = inset(bottom, 0., 122., width, 32.);
        if let Some((v, phase, remaining)) = progress {
            let total = live.unwrap().remaining();
            txt(
                p,
                bottom.left() + 4.,
                bottom.top() + 103.,
                format!("{phase}   ·   {remaining} min"),
                13.,
                SOFT,
            );
            well(p, action_button);
            if v <= 0. || v >= 1. {
                mid(
                    p,
                    action_button,
                    format!("{total} min until home"),
                    13.5,
                    PAPER,
                );
            } else {
                let eta = hm(w.clock.now + u64::from(total));
                mid(
                    p,
                    action_button,
                    format!("Back home around {eta}"),
                    13.5,
                    PAPER,
                );
            }
        } else {
            let o = Order::new(a);
            let can = f.available(f.selected_index(), o, w.clock.now);
            let why = can.err().map(str::to_string).unwrap_or_else(|| {
                let sum = o.duration(m) + 2 * time;
                let cost = if a.price(m) > 0 {
                    money(a.price(m))
                } else {
                    "No fee".into()
                };
                format!("{cost}    ·    About {sum} min including travel")
            });
            fit_text(p, inset(bottom, 4., 91., width - 8., 22.), why, 13., SOFT);
            match can {
                Ok(()) => {
                    if action(ui, action_button, "Add to plan", FOAM) {
                        self.send(Command::Do(o));
                    }
                }
                Err(msg) => disabled(ui, action_button, "Add to plan", msg),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trip_marker_follows_the_routed_streets_both_ways() {
        let g = crate::life::tests::town();
        let f = g.life.family().unwrap();
        let to = action::OUTINGS
            .iter()
            .find_map(|a| f.district.travel(a.place(f.active())?))
            .unwrap()
            .at;
        let chart = Chart::build(
            &g,
            f,
            MapKey {
                bounds: rect(300., 160., 326., 280.),
                from: f.address.at,
                to,
                revision: g.simulation.revision,
                seed: g.land.seed,
            },
        )
        .unwrap();
        assert_eq!(chart.journey.via.len(), chart.path.len());
        // Every cached commute must use the same ETA as the on-screen map.
        for &kind in Place::ALL {
            if let Some(dest) = f.district.at(kind) {
                let plan = Journey::plan(&g.city, &g.simulation, f.address, dest.at).unwrap();
                assert_eq!(plan.minutes, dest.travel);
                assert_eq!(plan.by_bus, dest.by_bus);
            }
        }
        let lots = &g.simulation.network.lots;
        let source = f.address.find(&g.city).unwrap();
        let frontage = lots[source].unwrap();
        let (j, _) = lots
            .iter()
            .enumerate()
            .find(|(k, b)| *k != source && b.is_some_and(|b| b.edge == frontage.edge))
            .unwrap();
        let next_door =
            Journey::plan(&g.city, &g.simulation, f.address, g.city.lots[j].parcel.pos).unwrap();
        assert!(next_door.via.len() <= 4, "No detour to the intersection");
        let street = g.city.roads.edges[frontage.edge];
        let [a, b] = [street.a, street.b].map(|n| g.city.roads.nodes[n]);
        for p in &next_door.via[1..next_door.via.len() - 1] {
            assert!(crate::road::project(*p, a, b).distance(*p) < 0.001);
        }
        assert_eq!(chart.position(0.), chart.path[0]);
        assert!(chart.position(1.).distance(*chart.path.last().unwrap()) < 0.001);
        let length = *chart.lengths.last().unwrap();
        assert!(length > 0.);
        for (&s, &p) in chart.lengths.iter().zip(&chart.path) {
            assert!(chart.position(s / length).distance(p) < 0.001);
            assert!(chart.key.bounds.contains(p));
        }
        let mut t = Task {
            seat: None,
            meeting: None,
            scheduled: false,
            order: Order::new(action::OUTINGS[0]),
            path: Default::default(),
            stair_step: 0,
            started: false,
            minutes: 60,
            elapsed: 0,
            travel: 10,
            paid: 0,
            place: None,
            benefit: 0,
            slot: 0,
            began: 0,
            reason: String::new(),
        };
        assert_eq!(distance(&t, 0.), (0., "Getting to the door", 1));
        t.started = true;
        t.elapsed = 4;
        assert_eq!(distance(&t, 0.5), (0.45, "On the way", 6));
        t.elapsed = 10;
        assert_eq!(distance(&t, 0.), (1., "At the destination", 40));
        t.elapsed = 55;
        assert_eq!(distance(&t, 0.5), (0.45, "Heading home", 5));
        t.elapsed = 60;
        assert_eq!(distance(&t, 0.), (0., "Heading home", 0));
    }
}
