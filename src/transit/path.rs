//! Bus paths reuse the commuter graph's centisecond weights. Each stop is
//! partway down a link, so both ends are valid ways in and out. A metro runs
//! directly between entrances, independent of the street geometry above it.
use super::{Line, Mode};
use crate::{city::City, road::Roads, simulation::Access};
use glam::Vec2;
use std::{cmp::Reverse, collections::BinaryHeap};

type Graph = [Vec<(usize, usize, u32)>];
const CUT: &str = "Reconnect stops on the same road network";
// Bound derived storage even for a long zigzag through an imported graph.
const MAX_SPANS: usize = 8192;
const TOO_LONG: &str = "Line too long. Split it into shorter lines";

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Path {
    pub points: Vec<Vec2>,
    pub edges: Vec<usize>,
    pub stop_distances: Vec<f32>,
    distance: Vec<f32>,
}

impl Path {
    pub fn length(&self) -> f32 {
        self.distance.last().copied().unwrap_or_default()
    }

    /// Sample a shuttle by distance along its one-way itinerary.
    pub fn at(&self, metres: f32) -> Vec2 {
        let d = metres.clamp(0., self.length());
        let n = self.distance.partition_point(|&s| s < d);
        if n == 0 {
            return self.points[0];
        }
        let t = (d - self.distance[n - 1]) / (self.distance[n] - self.distance[n - 1]);
        self.points[n - 1].lerp(self.points[n], t)
    }

    fn push(&mut self, p: Vec2, edge: Option<usize>) -> Result<(), &'static str> {
        let length = self.length();
        let end = self.points.last().map_or(0., |q| length + p.distance(*q));
        if end > length || self.points.is_empty() {
            if self.points.len() > MAX_SPANS {
                return Err(TOO_LONG);
            }
            self.points.push(p);
            self.distance.push(end);
            if let Some(id) = edge {
                self.edges.push(id);
            }
        }
        Ok(())
    }

    pub(crate) fn plan(
        line: &Line,
        city: &City,
        sites: &[Option<Access>],
        graph: &Graph,
    ) -> Result<Self, &'static str> {
        line.check_stops(city)?;
        let access = |i: usize| {
            sites
                .get(i)
                .copied()
                .flatten()
                .ok_or("Restore road access at each stop")
        };
        let mut path = Self::default();
        let mut search = Search::default();
        for (n, &i) in line.stops.iter().enumerate() {
            let link = access(i)?;
            let front = city.sites[i].parcel.front;
            if n == 0 {
                path.push(front, None)?;
            } else {
                let prev = access(line.stops[n - 1])?;
                if link.component != prev.component {
                    return Err(CUT);
                }
                if line.mode == Mode::Bus {
                    search.connect(&city.roads, graph, &mut path, prev.edge, link.edge, front)?;
                    path.push(front, Some(link.edge))?;
                } else {
                    path.push(front, None)?;
                }
            }
            path.stop_distances.push(path.length());
        }
        Ok(path)
    }
}

#[derive(Default)]
struct Search {
    time: Vec<u64>,
    from: Vec<(usize, usize)>,
    visited: Vec<usize>,
    heap: BinaryHeap<Reverse<(u64, usize)>>,
    reverse: Vec<(usize, usize)>,
}

impl Search {
    fn offer(&mut self, node: usize, time: u64, from: usize, edge: usize) {
        if time < self.time[node] {
            if self.time[node] == u64::MAX {
                self.visited.push(node);
            }
            self.time[node] = time;
            self.from[node] = (from, edge);
            self.heap.push(Reverse((time, node)));
        }
    }

    fn connect(
        &mut self,
        roads: &Roads,
        graph: &Graph,
        path: &mut Path,
        start: usize,
        end: usize,
        dest: Vec2,
    ) -> Result<(), &'static str> {
        let approaches = |edge: usize, front: Vec2| {
            let e = roads.edges[edge];
            let [a, b] = roads.ends(e);
            let (_, _, duration) = graph[e.a].iter().find(|&&(_, id, _)| id == edge)?;
            let partial = |point: Vec2| {
                (*duration as f32 * (point.distance(front) / a.distance(b))).round() as u64
            };
            Some([(e.a, partial(a)), (e.b, partial(b))])
        };
        let entries = approaches(start, *path.points.last().unwrap()).ok_or(CUT)?;
        let exits = approaches(end, dest).ok_or(CUT)?;
        // A direct hop on the same street is normally best, but a parallel
        // avenue can still win. Keep the direct hop on a tie.
        let mut best = if start == end {
            let direct = entries[0].1.abs_diff(exits[0].1);
            let access = entries[0].1.min(entries[1].1) + exits[0].1.min(exits[1].1);
            if direct <= access {
                return Ok(());
            }
            direct
        } else {
            u64::MAX
        };
        self.time.resize(graph.len(), u64::MAX);
        self.from.resize(graph.len(), (0, 0));
        for i in self.visited.drain(..) {
            self.time[i] = u64::MAX;
        }
        self.heap.clear();
        for (node, time) in entries {
            self.offer(node, time, usize::MAX, start);
        }
        let mut last = usize::MAX;
        while let Some(Reverse((time, node))) = self.heap.pop() {
            if time >= best {
                break;
            }
            if time != self.time[node] {
                continue;
            }
            for (exit, extra) in exits {
                if exit == node && time + extra < best {
                    best = time + extra;
                    last = node;
                }
            }
            for &(next, edge, cost) in &graph[node] {
                self.offer(next, time + u64::from(cost), node, edge);
            }
        }
        if last == usize::MAX {
            return if start == end { Ok(()) } else { Err(CUT) };
        }
        self.reverse.clear();
        while last != usize::MAX {
            if self.reverse.len() > MAX_SPANS {
                return Err(TOO_LONG);
            }
            let (prev, edge) = self.from[last];
            self.reverse.push((last, edge));
            last = prev;
        }
        for &(node, edge) in self.reverse.iter().rev() {
            path.push(roads.nodes[node], Some(edge))?;
        }
        Ok(())
    }
}
