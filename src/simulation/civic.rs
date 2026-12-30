//! A catchment is a set of addresses on the same connected road network.
//! Workload is split between nearby facilities in proportion to their reach
//! and size. Only occupancies change between edits, so no resident paths or
//! per-tick citywide spatial queries are needed.
use super::{Conditions, Network, Stats, fields};
use crate::{
    city::{CHANNELS, City, Lot, Service, Site, Zone},
    council::{self, Act},
};

#[derive(Clone, Copy, Default)]
pub struct Workload {
    pub people: f32,
    pub capacity: u32,
}

#[derive(Clone, Copy)]
struct Link {
    site: usize,
    channel: usize,
    reach: f32,
    share: f32,
}

#[derive(Default)]
pub struct Catchments {
    pub loads: Vec<Workload>,
    links: Vec<Link>,
    ends: Vec<usize>,
    performance: Vec<f32>,
}

impl Catchments {
    pub fn new(city: &City, net: &Network) -> Self {
        Self::layout(city, net, &city.sites, None, None)
    }

    pub(super) fn edit(&mut self, city: &City, net: &Network, old: &City, prev: &Network) {
        // Widening a road or building a new block needn't change any
        // catchments. Movement along an edge only changes which component
        // serves the address, not the distance from a school or clinic.
        let components_match =
            |a: &[Option<super::transport::Access>], b: &[Option<super::transport::Access>]| {
                a.len() == b.len()
                    && a.iter()
                        .zip(b)
                        .all(|(a, b)| a.map(|v| v.component) == b.map(|v| v.component))
            };
        if city.sites != old.sites || !components_match(&net.sites, &prev.sites) {
            *self = Self::new(city, net);
        } else if !components_match(&net.lots, &prev.lots)
            || city
                .lots
                .iter()
                .zip(&old.lots)
                .any(|(a, b)| a.parcel.pos != b.parcel.pos)
        {
            // All sources are identical. Only a moved address or a change
            // of connected component can change the links at that index.
            *self = Self::layout(city, net, &city.sites, None, Some((old, prev, self)));
        }
    }

    /// The same reach and workload calculation serves a real edit and the
    /// placement preview. The latter only needs homes and the service in hand.
    fn layout(
        city: &City,
        net: &Network,
        sites: &[Site],
        proposal: Option<(usize, usize)>,
        previous: Option<(&City, &Network, &Self)>,
    ) -> Self {
        let only = proposal.and_then(|(id, _)| sites[id].kind.channel());
        // Bin each service once. Walking the candidates at a parcel in
        // site order builds the final contiguous link array directly.
        // Use exactly the same cell centre and attenuation as fields::disc.
        #[derive(Clone, Copy)]
        struct Source {
            site: usize,
            channel: usize,
            component: usize,
            pos: glam::Vec2,
            inv: f32,
            capacity: f32,
        }
        const STRIDE: usize = 8;
        const SIDE: usize = fields::N.div_ceil(STRIDE);
        let bin = |i: usize| (i / fields::N / STRIDE) * SIDE + (i % fields::N) / STRIDE;
        let mut bins = vec![Vec::<Source>::new(); SIDE * SIDE];
        for (site, s) in sites.iter().enumerate() {
            let Some(channel) = s.kind.channel() else {
                continue;
            };
            if only.is_some_and(|k| k != channel) {
                continue;
            }
            let Some(component) = proposal
                .filter(|&(id, _)| id == site)
                .map(|(_, c)| c)
                .or_else(|| net.sites[site].map(|a| a.component))
            else {
                continue;
            };
            let capacity = s.kind.serves().unwrap_or(1) as f32;
            let radius = s.kind.radius();
            let pos = s.parcel.pos;
            let from = bin(fields::index(pos - radius));
            let to = bin(fields::index(pos + radius));
            let source = Source {
                site,
                channel,
                component,
                pos,
                capacity,
                inv: 1. / (radius * radius),
            };
            for y in from / SIDE..=to / SIDE {
                for x in from % SIDE..=to % SIDE {
                    bins[y * SIDE + x].push(source);
                }
            }
        }
        let mut out = Self {
            loads: vec![Workload::default(); sites.len()],
            performance: vec![0.; sites.len()],
            ends: Vec::with_capacity(city.lots.len() + 1),
            links: Vec::with_capacity(city.lots.len() * if only.is_some() { 1 } else { 5 }),
        };
        for (i, lot) in city.lots.iter().enumerate() {
            let start = out.links.len();
            out.ends.push(start);
            let Some(access) = net.lots[i] else { continue };
            if let Some((old, prev, prior)) = previous
                && old
                    .lots
                    .get(i)
                    .is_some_and(|p| p.parcel.pos == lot.parcel.pos)
                && prev.lots[i].is_some_and(|a| a.component == access.component)
            {
                out.links
                    .extend_from_slice(&prior.links[prior.ends[i]..prior.ends[i + 1]]);
                continue;
            }
            if only.is_some() && (lot.zone != Zone::Housing || lot.occupied == 0) {
                continue;
            }
            let cell = fields::index(lot.parcel.pos);
            let center = fields::center(cell);
            let mut total = [0.; CHANNELS];
            for source in &bins[bin(cell)] {
                if source.component != access.component {
                    continue;
                }
                let r2 = source.pos.distance_squared(center) * source.inv;
                if r2 >= 1. {
                    continue;
                }
                let reach = fields::strength(1. - r2);
                let share = reach * reach * source.capacity;
                total[source.channel] += share;
                out.links.push(Link {
                    site: source.site,
                    channel: source.channel,
                    reach,
                    share,
                });
            }
            for link in &mut out.links[start..] {
                link.share /= total[link.channel];
            }
        }
        out.ends.push(out.links.len());
        out
    }

    pub fn assign(&mut self, city: &City) {
        self.assign_sites(city, &city.sites);
    }

    fn assign_sites(&mut self, city: &City, sites: &[Site]) {
        self.loads.fill(Workload::default());
        for (i, lot) in city.lots.iter().enumerate() {
            if lot.zone != Zone::Housing || lot.occupied == 0 {
                continue;
            }
            for l in &self.links[self.ends[i]..self.ends[i + 1]] {
                self.loads[l.site].people += lot.occupied as f32 * l.share;
            }
        }
        for (i, s) in sites.iter().enumerate() {
            let load = &mut self.loads[i];
            let funding = council::output(city.council.funding_for(s.kind));
            let fill = if let Some(capacity) = city.council.seats(s.kind) {
                load.capacity = capacity;
                (capacity as f32 / load.people.max(1.)).min(1.)
            } else {
                1.
            };
            // Extra funding improves peripheral reach, never creates extra seats.
            self.performance[i] = funding * fill;
        }
    }
    pub fn coverage(&self, i: usize) -> [f32; CHANNELS] {
        let mut scores = [0f32; CHANNELS];
        for l in &self.links[self.ends[i]..self.ends[i + 1]] {
            let value = l.reach * self.performance[l.site];
            scores[l.channel] = scores[l.channel].max(value.min(1.));
        }
        scores
    }
}

/// Residents crossing the coverage threshold in each direction. A move
/// can trade service in one neighbourhood for the same number in another.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(super) struct Change {
    pub gain: u32,
    pub loss: u32,
    pub served: u32,
}

impl super::Simulation {
    pub(super) fn forecast(
        &mut self,
        city: &City,
        site: Site,
        moving: Option<usize>,
    ) -> Option<Change> {
        if let Some((previous, id, change)) = &self.forecast
            && *previous == site
            && *id == moving
        {
            return Some(*change);
        }
        let channel = site.kind.channel()?;
        let component = self.network.component_at(&city.roads, site.parcel.front)?;
        let mut sites = city.sites.clone();
        let index = moving.unwrap_or(sites.len());
        if moving.is_some() {
            sites[index] = site.clone();
        } else {
            sites.push(site.clone());
        }
        let mut plan =
            Catchments::layout(city, &self.network, &sites, Some((index, component)), None);
        plan.assign_sites(city, &sites);
        let mut change = Change {
            served: plan.loads[index].people.round() as u32,
            ..Default::default()
        };
        for (i, lot) in city.lots.iter().enumerate() {
            if lot.zone != Zone::Housing || lot.occupied == 0 {
                continue;
            }
            let before = self.conditions[i].coverage[channel];
            let after = plan.coverage(i)[channel];
            if before < 0.30 && after >= 0.30 {
                change.gain += lot.occupied;
            }
            if before >= 0.30 && after < 0.30 {
                change.loss += lot.occupied;
            }
        }
        self.forecast = Some((site, moving, change));
        Some(change)
    }
}

#[derive(Copy, Clone)]
pub(super) struct Quality {
    watch: f32,
    campaign: f32,
    alarms: f32,
    reading: f32,
    quiet: f32,
    unemployment: f32,
    tax: [u8; 3],
}
impl Quality {
    pub fn new(city: &City, s: &Stats) -> Self {
        let act = |a, value| if city.council.runs(a) { value } else { 0. };
        Self {
            watch: 1. - act(Act::NeighbourhoodWatch, 0.25),
            campaign: act(Act::HealthCampaign, 0.11),
            alarms: act(Act::SmokeAlarms, 0.36),
            reading: act(Act::ReadingProgramme, 0.14),
            quiet: 1. - act(Act::QuietHours, 0.3),
            unemployment: (s.market.jobs_gap as f32 / (s.population() as f32 * 0.52).max(1.))
                .clamp(0., 1.),
            tax: [0, 1, 2].map(|c| city.rate(0, c)),
        }
    }
    pub fn score(&self, lot: &Lot, c: &mut Conditions, ambient: f32) {
        let [fire, police, clinic, school, park, high, college, culture] = c.coverage;
        let service = c.supply[0].min(c.supply[1]);
        c.noise = ((ambient + c.traffic.min(2.) * 0.33 + 0.55 * c.pollution) * self.quiet).min(1.);
        c.safety = (fire + (1. - fire) * self.alarms).clamp(0., 1.);
        let risk = 0.13 + 0.27 * self.unemployment + 0.15 * (1. - c.value) + 0.09 * c.noise;
        c.crime = (risk * (1. - 0.78 * police) * self.watch).clamp(0., 1.);
        c.health = (0.72 + 0.21 * clinic + 0.055 * park + self.campaign
            - 0.45 * c.pollution
            - 0.17 * c.noise
            - 0.25 * (1. - service)
            - 0.12 * (1. - c.supply[2]))
            .clamp(0., 1.);
        // A campus can offer adult classes, but full attainment requires a
        // chain from primary through secondary and higher education.
        let secondary = high * (0.42 + 0.58 * school);
        let advanced = college * (0.32 + 0.68 * secondary);
        c.training = ((0.4 * school + 0.31 * secondary + 0.29 * advanced) * (1. + self.reading)
            + 0.09 * culture)
            .min(1.);
        #[cfg(feature = "households")]
        {
            c.health = (c.health + f32::from(lot.projects[0]) * 0.01).min(1.);
            c.training = (c.training + f32::from(lot.projects[1]) * 0.01).min(1.);
        }
        let tax = self.tax[lot.wealth as usize - 1] as f32;
        c.approval = (0.31
            + 0.24 * c.value
            + 0.18 * c.health
            + 0.09 * c.safety
            + 0.09 * c.training
            + 0.07 * park
            + 0.05 * culture
            - 0.24 * c.crime
            - 0.12 * c.noise
            - 0.11 * self.unemployment
            - 0.017 * (tax - 9.)
            - 0.26 * (1. - service))
            .clamp(0., 1.);
        #[cfg(feature = "households")]
        {
            c.approval = (c.approval + f32::from(lot.projects[2]) * 0.01).min(1.);
        }
        let burden = 0.104 * (c.noise - 0.27).max(0.)
            + 0.16 * (c.crime - 0.29).max(0.)
            + 0.14 * (0.58 - c.health).max(0.);
        c.value = (c.value - burden
            + 0.081 * culture
            + 0.028 * secondary
            + 0.036 * advanced
            + 0.024 * (c.safety - fire)
            + 0.045 * self.campaign)
            .clamp(0.02, 1.);
    }
}

impl Conditions {
    /// One actionable warning per home, in the same units as the map.
    /// Good services elsewhere must not mask a missing school or clinic.
    pub fn service_gap(self, city: &City) -> Option<Service> {
        if !self.access {
            return None;
        }
        [
            Service::School,
            Service::Health,
            Service::Fire,
            Service::Police,
        ]
        .into_iter()
        .filter(|&s| self.reach(s) < 0.30 && city.tool_lock(crate::tools::Tool::Place(s)).is_none())
        .min_by(|&a, &b| self.reach(a).total_cmp(&self.reach(b)))
    }

    pub fn reach(self, service: Service) -> f32 {
        service.channel().map_or(0., |k| self.coverage[k])
    }
}

impl Stats {
    pub(super) fn survey(&mut self, c: Conditions, people: u32) {
        let p = people as f32;
        self.crime += c.crime * p;
        self.noise += c.noise * p;
        self.health += c.health * p;
        self.approval += c.approval * p;
        self.value += c.value * p;
        self.transit_share += c.transit * p;
        if c.health < 0.5 {
            self.poor_health += people;
        }
        for (low, cover) in self.low_reach.iter_mut().zip(c.coverage) {
            if cover < 0.3 {
                *low += people;
            }
        }
        if c.safety < 0.25 {
            self.at_risk += people;
        }
    }

    pub(super) fn finish_survey(&mut self) {
        let p = self.population().max(1) as f32;
        self.crime /= p;
        self.health /= p;
        self.noise /= p;
        self.approval /= p;
        self.value /= p;
        self.transit_share /= p;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::{DEFAULT_SEED, Land};

    #[test]
    fn partial_catchments_follow_address_changes_disconnects_and_undo() {
        let land = Land::generate(DEFAULT_SEED);
        let original = crate::play::expansion(&land, false).unwrap();
        let mut city = original.clone();
        let mut network = Network::new(&city);
        let mut cached = Catchments::new(&city, &network);
        let lot = cached.ends.windows(2).position(|r| r[0] < r[1]).unwrap();
        for step in 0..6 {
            let old = city.clone();
            match step {
                0 => (),
                1 => {
                    city.lots.swap_remove(lot);
                }
                2 => {
                    city.lots[lot].parcel.pos += glam::Vec2::splat(120.);
                }
                3 => {
                    city.sites.swap_remove(0);
                }
                4 => city = original.clone(),
                _ => city.lots.truncate(lot),
            }
            let mut next = network.after_edit(&city, &old);
            if step == 0 {
                next.lots[lot] = None;
            }
            cached.edit(&city, &next, &old, &network);
            let mut fresh = Catchments::new(&city, &next);
            cached.assign(&city);
            fresh.assign(&city);
            assert_eq!(cached.ends, fresh.ends);
            for (a, b) in cached.links.iter().zip(&fresh.links) {
                assert_eq!(
                    (a.site, a.channel, a.reach, a.share),
                    (b.site, b.channel, b.reach, b.share)
                );
            }
            for (a, b) in cached.loads.iter().zip(&fresh.loads) {
                assert_eq!((a.people, a.capacity), (b.people, b.capacity));
            }
            network = next;
        }
    }

    #[test]
    fn binned_catchments_agree_with_the_full_map_at_every_address() {
        let land = Land::generate(DEFAULT_SEED);
        let city = crate::play::expansion(&land, false).unwrap();
        let net = Network::new(&city);
        let got = Catchments::new(&city, &net);
        let mut expected = vec![Vec::new(); city.lots.len()];
        let mut cells = vec![Vec::new(); fields::N * fields::N];
        for (id, lot) in city.lots.iter().enumerate() {
            cells[fields::index(lot.parcel.pos)].push(id);
        }
        for (id, site) in city.sites.iter().enumerate() {
            let (Some(ch), Some(served)) = (site.kind.channel(), net.sites[id]) else {
                continue;
            };
            fields::disc(site.parcel.pos, site.kind.radius(), |cell, f| {
                let r = fields::strength(f);
                let w = r * r * site.kind.serves().unwrap_or(1) as f32;
                for &i in &cells[cell] {
                    if net.lots[i].is_some_and(|a| a.component == served.component) {
                        expected[i].push((id, ch, r, w));
                    }
                }
            });
        }
        assert!(got.links.len() > city.lots.len());
        for (i, links) in expected.iter().enumerate() {
            let actual = &got.links[got.ends[i]..got.ends[i + 1]];
            assert_eq!(actual.len(), links.len(), "lot {i}");
            let mut sum = [0.; CHANNELS];
            for &(_, ch, _, w) in links {
                sum[ch] += w;
            }
            for (link, &(id, ch, r, w)) in actual.iter().zip(links) {
                assert_eq!(
                    (link.site, link.channel, link.reach, link.share),
                    (id, ch, r, w / sum[ch]),
                    "lot {i}"
                );
            }
        }
    }
}
