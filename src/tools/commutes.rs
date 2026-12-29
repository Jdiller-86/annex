//! Follow the selected stretch as demand changes. A query is an inspection
//! mode, never a saved city edit and never an alternative source of traffic.
use super::*;
use crate::{overlay::Layer, simulation::Commutes};

pub struct Trace {
    point: Vec2,
    revision: u64,
    pub peak: usize,
    pub trips: Commutes,
}

impl Game {
    pub(crate) fn busiest_segment(&self, road: usize) -> usize {
        let load = &self.simulation.network.load;
        self.city
            .roads
            .section(road)
            .max_by(|&a, &b| load[a].total_cmp(&load[b]))
            .unwrap_or(road)
    }

    pub(crate) fn trace_trips(&mut self, point: Vec2, peak: usize) {
        self.overlay = Layer::Traffic;
        self.tools.guide = None;
        self.tools.problem = None;
        self.uploaded = None;
        let trade = self.simulation.region.load.get(peak).copied().unwrap_or(0.);
        self.tools.trace = Some(Trace {
            point,
            peak,
            revision: self.simulation.revision,
            trips: self.simulation.network.trace(&self.city, peak, trade),
        });
    }

    pub(crate) fn frame_trips(&mut self) {
        let Some(trace) = &self.tools.trace else {
            return;
        };
        let mut lo = trace.point;
        let mut hi = trace.point;
        let mut include = |p: Vec2| {
            lo = lo.min(p);
            hi = hi.max(p);
        };
        for (lot, &trips) in self.city.lots.iter().zip(&trace.trips.lots) {
            if trips >= 0.005 {
                include(lot.parcel.pos);
            }
        }
        for (&edge, &trips) in self.city.roads.edges.iter().zip(&trace.trips.roads) {
            if trips >= 0.005 {
                for p in self.city.roads.ends(edge) {
                    include(p);
                }
            }
        }
        self.goal.focus = (lo + hi) * 0.5;
        self.goal.pitch = 1.48;
        self.goal.distance = lo.distance(hi).mul_add(1.62, 94.).max(300.);
        self.goal.clamp();
    }

    pub(crate) fn sync_trace(&mut self) {
        let Some(q) = &self.tools.trace else {
            return;
        };
        if self.tools.current != Tool::Inspect
            || self.tools.selected != Some(q.point)
            || self.overlay != Layer::Traffic
            || !matches!(self.tools.pane, Pane::None | Pane::Data)
            || q.peak >= self.city.roads.edges.len()
        {
            self.tools.trace = None;
            self.uploaded = None;
        } else if q.revision != self.simulation.revision {
            self.trace_trips(q.point, self.busiest_segment(q.peak));
        }
    }
}
