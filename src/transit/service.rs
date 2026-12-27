//! Aggregate peak-hour boarding. Work is proportional to nearby plots and
//! stop pairs. No passenger, per-frame search or saved assignment is needed.
use super::{Level, Line, MAX_LINES, Mode, Path};
use crate::{
    city::{City, Zone},
    simulation::{Access, Network, fields},
    spatial::Buckets,
};
use glam::Vec2;

#[derive(Default)]
pub struct Lines {
    pub runs: Vec<Run>,
    first_line: Vec<Option<u8>>,
    automatic: Vec<f32>,
    choices: Vec<f32>,
}

pub struct Run {
    pub path: Result<Path, &'static str>,
    pub cost: i64,
    pub residents: u32,
    pub jobs: u32,
    pub riders: f32,
    pub left: f32,
    pub calls: Vec<Call>,
    /// Outbound and inbound passengers between consecutive stops.
    pub loads: Vec<[f32; 2]>,
    // Fraction of each bus edge traversed by one departure. The street
    // geometry stays fixed across demand refreshes and timetable changes.
    road_use: Vec<f32>,
    walks: Vec<Walk>,
    pairs: Vec<Pair>,
}

#[derive(Default, Clone, Copy)]
pub struct Call {
    pub board: f32,
    pub alight: f32,
    jobs: f32,
    homes: f32,
    reach: f32,
    arrivals: f32,
}

struct Walk {
    lot: usize,
    stop: u8,
    weight: f32,
    odds: f32,
    employment: f32,
}

impl Line {
    fn odds(&self, weight: f32) -> f32 {
        let appeal = match self.level {
            Level::Limited => 0.42,
            Level::Regular => 0.61,
            Level::Frequent => 0.76,
            Level::Paused => return 0.,
        } + if self.mode == Mode::Metro { 0.11 } else { 0. };
        let share = weight * appeal;
        share / (1. - share)
    }
}

struct Pair {
    from: usize,
    to: usize,
    quality: f32,
    volume: f32,
}

#[derive(Clone, Copy)]
struct Stop {
    line: usize,
    ordinal: usize,
    component: usize,
    pos: Vec2,
    inv_radius2: f32,
}

impl Stop {
    fn weight(self, p: Vec2) -> f32 {
        1. - self.pos.distance_squared(p) * self.inv_radius2
    }
}

impl Lines {
    pub fn cost(&self) -> i64 {
        self.runs.iter().map(|r| r.cost).sum()
    }

    /// Keep the path error available to the editor on paused routes, but
    /// announce only interruptions that actually remove scheduled service.
    pub fn interrupted(&self, lines: &[Line]) -> usize {
        debug_assert_eq!(self.runs.len(), lines.len());
        self.runs
            .iter()
            .zip(lines)
            .filter(|(run, line)| line.level != Level::Paused && run.path.is_err())
            .count()
    }

    pub fn claimed(&self, site: usize) -> bool {
        self.first_line(site).is_some()
    }

    pub fn first_line(&self, site: usize) -> Option<usize> {
        self.first_line
            .get(site)
            .copied()
            .flatten()
            .map(usize::from)
    }

    pub fn new(city: &City, net: &Network, cache: Option<(&[Line], &Self)>) -> Self {
        let mut first_line = vec![None; city.sites.len()];
        let mut runs = Vec::with_capacity(city.transit_lines.len());
        for (id, line) in city.transit_lines.iter().enumerate() {
            for &i in &line.stops {
                if let Some(assigned) = first_line.get_mut(i) {
                    assigned.get_or_insert(id as u8);
                }
            }
            // A zoning edit, timetable or colour change needs no path search.
            let saved = cache.and_then(|(old, lines)| {
                old.iter().zip(&lines.runs).find_map(|(l, run)| {
                    (l.mode == line.mode && l.stops == line.stops).then_some(&run.path)
                })
            });
            let path = saved.cloned().unwrap_or_else(|| net.line_path(city, line));
            runs.push(Run::new(city, line, path));
        }
        Self {
            runs,
            first_line,
            ..Default::default()
        }
    }

    /// An active line changing frequency keeps its route, catchment, walk
    /// distances and the division of jobs with neighbouring services.
    pub fn retime(&mut self, old: &[Line], new: &[Line]) {
        for ((run, was), line) in self.runs.iter_mut().zip(old).zip(new) {
            if was.level != line.level
                && let Ok(path) = &run.path
            {
                run.cost = line.operating_cost(path);
                for walk in &mut run.walks {
                    walk.odds = line.odds(walk.weight);
                }
            }
        }
    }

    pub fn cover(
        &mut self,
        city: &City,
        lots: &[Option<Access>],
        sites: &[Option<Access>],
        active: &mut [bool],
        local: &mut [f32],
        automatic: &[f32],
    ) {
        self.automatic.extend_from_slice(automatic);
        self.choices.resize(lots.len(), 1.);
        let mut stops = Buckets::new();
        for (id, (line, run)) in city.transit_lines.iter().zip(&self.runs).enumerate() {
            if run.cost == 0 {
                continue;
            }
            let radius = line.mode.service().radius();
            for (ordinal, &i) in line.stops.iter().enumerate() {
                active[i] = true;
                let pos = city.sites[i].parcel.pos;
                stops.insert(
                    pos - radius,
                    pos + radius,
                    Stop {
                        line: id,
                        ordinal,
                        component: sites[i].unwrap().component,
                        pos,
                        inv_radius2: 1. / (radius * radius),
                    },
                );
            }
        }
        // A plot belongs to at most one stop per line. The small mask lets us
        // reset only touched lines, even on a mostly unserved regional map.
        const {
            assert!(MAX_LINES <= u32::BITS as usize);
            assert!(super::MAX_STOPS <= u8::MAX as usize);
        }
        let mut nearest = [(0_f32, 0); MAX_LINES];
        for (i, link) in lots.iter().enumerate() {
            let Some(link) = link else { continue };
            let p = city.lots[i].parcel.pos;
            if let Some(value) = local.get_mut(i) {
                let center = fields::center(fields::index(p));
                for stop in stops.at(center) {
                    if stop.component == link.component {
                        *value = value.max(fields::strength(stop.weight(center)));
                    }
                }
            }
            let mut touched = 0u32;
            let mut jobs = 0.;
            for stop in stops.at(p) {
                if stop.component != link.component {
                    continue;
                }
                let w = stop.weight(p);
                let best = &mut nearest[stop.line];
                if w > best.0 {
                    jobs += w - best.0;
                    *best = (w, stop.ordinal);
                    touched |= 1 << stop.line;
                }
            }
            while touched != 0 {
                let id = touched.trailing_zeros() as usize;
                touched &= touched - 1;
                let (w, stop) = std::mem::take(&mut nearest[id]);
                self.runs[id].walks.push(Walk {
                    lot: i,
                    stop: stop as u8,
                    weight: w,
                    odds: city.transit_lines[id].odds(w),
                    employment: w / jobs.max(1.),
                });
            }
        }
    }

    pub fn assign(
        &mut self,
        city: &City,
        lots: &[Option<Access>],
        transit: &mut [f32],
        loads: &mut [f32],
    ) {
        // Unassigned pairs keep their existing share. The remaining commuters
        // choose between a car (weight 1) and lines to reachable workplaces.
        transit.copy_from_slice(&self.automatic);
        self.choices.fill(1.);
        for run in &mut self.runs {
            if run.cost > 0 {
                run.demand(city, &mut self.choices);
            }
        }
        for (line, run) in city.transit_lines.iter().zip(&mut self.runs) {
            if run.cost == 0 {
                continue;
            }
            let share = |walk: &Walk, call: &Call| {
                let i = walk.lot;
                (1. - self.automatic[i]) * walk.odds * call.reach / self.choices[i]
            };
            for w in &run.walks {
                let lot = &city.lots[w.lot];
                if lot.zone == Zone::Housing {
                    let c = &mut run.calls[w.stop as usize];
                    c.homes += lot.occupied as f32 * 0.36 * share(w, c);
                }
            }
            run.board(line.capacity());
            for w in &run.walks {
                let i = w.lot;
                let lot = &city.lots[i];
                let c = &run.calls[w.stop as usize];
                if lot.zone == Zone::Housing {
                    if c.homes > 0. {
                        transit[i] += share(w, c) * (c.board / c.homes).min(1.);
                    }
                } else if c.jobs > 0. {
                    let arrived = w.employment * (c.alight / c.jobs).min(1.);
                    transit[i] += (1. - self.automatic[i]) * arrived;
                    // Drop only workplace access trips. Freight still travels.
                    loads[lots[i].unwrap().edge] -= lot.occupied as f32 * 0.12 * arrived;
                }
            }
            if line.mode == Mode::Bus {
                // Both directions occupy road space. Partial-link journeys
                // contribute in proportion to the length actually driven.
                let path = run.path.as_ref().unwrap();
                let volume = 3. * line.level.departures() as f32;
                for (&edge, &fraction) in path.edges.iter().zip(&run.road_use) {
                    loads[edge] += volume * fraction;
                }
            }
        }
    }
}

impl Run {
    fn new(city: &City, line: &Line, path: Result<Path, &'static str>) -> Self {
        let count = line.stops.len();
        let mut pairs = Vec::new();
        let mut road_use = Vec::new();
        let cost = path.as_ref().map_or(0, |p| line.operating_cost(p));
        if let Ok(path) = &path
            && cost > 0
        {
            road_use.extend(path.edges.iter().zip(path.points.windows(2)).map(
                |(&edge, points)| {
                    let [a, b] = city.roads.ends(city.roads.edges[edge]);
                    points[0].distance(points[1]) / a.distance(b)
                },
            ));
            let range = if line.mode == Mode::Bus {
                6000.
            } else {
                14000.
            };
            let pos = |i: usize| city.sites[line.stops[i]].parcel.front;
            for from in 0..count {
                for to in 0..count {
                    if from == to {
                        continue;
                    }
                    // Walking wins very short journeys. Long detours make a
                    // service less appealing even when both stops are close.
                    let direct = pos(from).distance(pos(to));
                    let d = (path.stop_distances[from] - path.stop_distances[to]).abs();
                    let quality = (direct / 160.).min(1.) * (direct / d.max(direct)).sqrt()
                        / (1. + d / range);
                    pairs.push(Pair {
                        from,
                        to,
                        quality,
                        volume: 0.,
                    });
                }
            }
        }
        Self {
            cost,
            path,
            pairs,
            road_use,
            residents: 0,
            jobs: 0,
            riders: 0.,
            left: 0.,
            calls: vec![Call::default(); count],
            loads: vec![[0.; 2]; count.saturating_sub(1)],
            walks: Vec::new(),
        }
    }

    fn demand(&mut self, city: &City, choices: &mut [f32]) {
        self.calls.fill(Call::default());
        self.residents = 0;
        self.jobs = 0;
        let mut total = 0.;
        for w in &self.walks {
            let lot = &city.lots[w.lot];
            if lot.zone == Zone::Housing {
                self.residents += lot.occupied;
            } else {
                self.jobs += lot.occupied;
                let jobs = lot.occupied as f32 * w.employment;
                self.calls[w.stop as usize].jobs += jobs;
                total += jobs;
            }
        }
        for pair in &mut self.pairs {
            pair.volume = self.calls[pair.to].jobs * pair.quality;
            self.calls[pair.from].reach += pair.volume;
        }
        for pair in &mut self.pairs {
            let reach = self.calls[pair.from].reach;
            if reach > 0. {
                pair.volume /= reach;
            }
        }
        for call in &mut self.calls {
            // A single token employer cannot attract a whole neighbourhood.
            call.reach /= (total - call.jobs).max(0.) + 24.;
        }
        for w in &self.walks {
            choices[w.lot] += w.odds * self.calls[w.stop as usize].reach;
        }
    }

    fn board(&mut self, capacity: f32) {
        self.riders = 0.;
        self.left = 0.;
        self.loads.fill([0.; 2]);
        for pair in &mut self.pairs {
            pair.volume *= self.calls[pair.from].homes;
            self.calls[pair.to].arrivals += pair.volume;
        }
        for pair in &mut self.pairs {
            let end = &self.calls[pair.to];
            if end.arrivals > end.jobs {
                pair.volume *= end.jobs / end.arrivals;
            }
            for leg in &mut self.loads[pair.legs()] {
                leg[pair.direction()] += pair.volume;
            }
        }
        // Ration only journeys crossing an overloaded section, in that
        // direction. A seat can be reused after an intermediate stop.
        for pair in &mut self.pairs {
            let peak = self.loads[pair.legs()]
                .iter()
                .map(|leg| leg[pair.direction()])
                .fold(capacity, f32::max);
            let boarded = pair.volume * (capacity / peak);
            self.left += pair.volume - boarded;
            self.riders += boarded;
            self.calls[pair.from].board += boarded;
            self.calls[pair.to].alight += boarded;
            pair.volume = boarded;
        }
        self.loads.fill([0.; 2]);
        for pair in &self.pairs {
            for leg in &mut self.loads[pair.legs()] {
                leg[pair.direction()] += pair.volume;
            }
        }
    }
}

impl Pair {
    fn legs(&self) -> std::ops::Range<usize> {
        self.from.min(self.to)..self.from.max(self.to)
    }
    fn direction(&self) -> usize {
        usize::from(self.to < self.from)
    }
}
