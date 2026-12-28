//! Alder Bend is a playable example of local planning. Its streets follow
//! the west bank's two bends. The town pays for each expansion out of the
//! previous neighbourhood's operating surplus.
use super::*;
use crate::district::{Area, Bounds, Policies};

pub fn view() -> crate::camera::Camera {
    crate::camera::Camera {
        focus: vec2(710., -550.),
        yaw: 0.73,
        pitch: 0.36,
        distance: 1360.,
    }
}

struct Plan<'a> {
    city: City,
    land: &'a Land,
}
type Step = Result<(), String>;
impl Plan<'_> {
    fn crossing(arc: &[[Vec2; 2]], z: f32) -> Vec2 {
        // Reuse a nearby curve vertex rather than leaving a metre-long
        // stub between a crossing and the next curve segment.
        for &[a, b] in arc {
            if (a.y.min(b.y)..=a.y.max(b.y)).contains(&z) {
                let p = a.lerp(b, (z - a.y) / (b.y - a.y));
                if p.distance(a) < 11. {
                    return a;
                }
                if p.distance(b) < 11. {
                    return b;
                }
                return p;
            }
        }
        unreachable!("cross street at {z} misses arc")
    }
    fn grow(&mut self, months: u64, budget: i64) -> Step {
        let mut sim = Simulation::new(&self.city, self.land);
        for n in 0..(months + 100) {
            if n >= months && self.city.cash >= budget {
                return Ok(());
            }
            for _ in 0..MONTH {
                sim.step(&mut self.city);
            }
        }
        Err(format!(
            "Alder Bend cannot raise {budget} at month {} (balance {}, net {}, {} residents)",
            self.city.tick / MONTH,
            self.city.cash,
            sim.stats.ledger.net(),
            sim.stats.population()
        ))
    }

    fn roads(&mut self, lines: &[[Vec2; 2]], kind: RoadKind) -> Step {
        self.city
            .road(self.land, lines, kind)
            .map(drop)
            .map_err(|e| format!("Alder Bend {} at {:?}: {e}", kind.name(), lines[0]))
    }
    fn road(&mut self, a: Vec2, b: Vec2, kind: RoadKind) -> Step {
        self.roads(&[[a, b]], kind)
    }
    fn place(&mut self, service: Service, p: Vec2) -> Step {
        self.city
            .place(self.land, p, service)
            .map_err(|e| format!("Alder Bend {} at {p:?}: {e}", service.name()))
    }
    fn zone(&mut self, a: Vec2, b: Vec2, zone: Zone, density: u8) -> Step {
        self.city
            .zone(self.land, Brush { a, b }, zone, density)
            .map(drop)
            .map_err(|e| format!("Alder Bend {} at {a:?} to {b:?}: {e}", zone.name()))
    }
    fn mark(&mut self, name: &str, a: Vec2, b: Vec2, rules: Policies) -> Step {
        let d = &mut self.city.districts;
        let id = d.create(Bounds::drag(a, b - 1.))?;
        d.areas[id] = Some(Area {
            name: name.into(),
            rules,
            style: match name {
                "Civic Square" | "Five Points" | "Anchor Mills" => {
                    crate::architecture::Style::Heritage
                }
                "The Crescent" | "West Works" => crate::architecture::Style::Contemporary,
                "Linden Quay" | "Willow Park" | "Orchard Vale" => {
                    crate::architecture::Style::Garden
                }
                _ => crate::architecture::Style::Auto,
            },
        });
        Ok(())
    }
    // Mirror the introductory town so the industrial frontage is inland.
    fn old_town(&mut self) -> Step {
        let at = |p: Vec2| vec2(640. - p.x, p.y - 928.);
        for action in draft(Vec2::ZERO, 0) {
            match action {
                Action::Road(a, b, kind, mode) => {
                    self.roads(&paths(at(a), at(b), mode, None), kind)?
                }
                Action::Place(p, kind) => self.place(kind, at(p))?,
                Action::Zone(a, b, z, density) => self.zone(at(a), at(b), z, density)?,
            }
        }
        self.mark(
            "Civic Square",
            vec2(128., -928.),
            vec2(640., -352.),
            Policies::default(),
        )?;
        self.grow(5, 172_000)
    }

    fn west_works(&mut self) -> Step {
        use RoadKind::*;
        use Service::*;
        self.road(vec2(0., -640.), vec2(-1248., -640.), Avenue)?;
        let mut streets = vec![];
        for x in [-1088., -896., -704., -512., -320., -128.] {
            streets.push([vec2(x, -960.), vec2(x, -352.)]);
        }
        for y in [-960., -800., -496., -352.] {
            streets.push([vec2(-1088., y), vec2(-128., y)]);
        }
        self.roads(&streets, Street)?;
        for (i, x) in [-992., -800., -608., -416.].into_iter().enumerate() {
            self.place(Power, vec2(x, -935.))?;
            self.place(Water, vec2(x - 56., -935.))?;
            if i < 3 {
                self.place(Waste, vec2(x + 50., -935.))?;
            }
        }
        for (k, x, y) in [
            (Fire, -588., -473.),
            (Police, -736., -517.),
            (School, -348., -476.),
            (Health, -374., -515.),
            (Park, -485., -374.),
            (Park, -182., -478.),
            (Bus, -976., -630.),
            (Bus, -571., -650.),
            (Metro, -251., -650.),
            (Metro, 478., -650.),
        ] {
            self.place(k, vec2(x, y))?;
        }
        self.zone(vec2(-1160., -1030.), vec2(-76., -688.), Zone::Industry, 2)?;
        self.zone(vec2(-1160., -688.), vec2(-76., -580.), Zone::Commerce, 2)?;
        self.zone(vec2(-1112., -580.), vec2(-676., -307.), Zone::Industry, 1)?;
        self.zone(vec2(-676., -580.), vec2(-68., -307.), Zone::Housing, 2)?;
        self.mark(
            "West Works",
            vec2(-1152., -1024.),
            vec2(128., -288.),
            Policies {
                clean_air: true,
                ..Default::default()
            },
        )?;
        self.grow(6, 240_000)
    }
    // Concentric boulevards echo the contour of the river. Join the same
    // cross streets through all three arcs so there is no overlaid grid.
    fn crescent(&mut self) -> Step {
        use RoadKind::*;
        use Service::*;
        let mut streets = Vec::new();
        let mut rings = Vec::new();
        for i in 0..3 {
            let dx = i as f32 * 116.;
            let a = vec2(842. - 0.61 * dx, -1152. + 0.20 * dx);
            let b = vec2(1168. - dx, -640.);
            let c = vec2(914. - dx, -192. - 0.29 * dx);
            let d = vec2(384. - 0.81 * dx, 352. - 0.5 * dx);
            let mut ring = paths(a, b, Stroke::Curve, Some(vec2(b.x, -927.)));
            ring.extend(paths(b, c, Stroke::Curve, Some(vec2(b.x, -368.))));
            ring.extend(paths(
                c,
                d,
                Stroke::Curve,
                Some(vec2(588. - dx, 85. - 0.25 * dx)),
            ));
            streets.extend_from_slice(&ring);
            rings.push(ring);
        }
        let at = |r: usize, z: f32| Self::crossing(&rings[r], z);
        for y in [-1088., -928., -784., -496., -352., -210., -88., 58., 212.] {
            let taper = if y > -300. { 0.15 } else { 0. };
            let a = at(2, y);
            let middle = at(1, y + taper * 117.);
            let b = at(0, y + taper * 234.);
            streets.extend([[a, middle], [middle, b]]);
        }
        streets.push([vec2(640., -928.), at(2, -928.)]);
        streets.push([vec2(640., -352.), at(2, -352.)]);
        streets.push([vec2(640., -832.), at(2, -784.)]);
        streets.push([vec2(640., -448.), at(2, -496.)]);
        streets.push([vec2(768., -928.), vec2(768., -513.)]);
        streets.push([vec2(512., -352.), at(2, -88.)]);
        streets.push([vec2(384., -352.), at(2, 58.)]);
        streets.push([vec2(256., -352.), at(2, 212.)]);
        self.roads(&streets, Street)?;
        self.road(vec2(640., -640.), vec2(1168., -640.), Avenue)?;
        for (k, x, z) in [
            (Bus, 731., -646.),
            (Bus, 1006., -634.),
            (Metro, 867., -648.),
            (Health, 710., -665.),
            (School, 684., -618.),
            (Police, 803., -663.),
            (Fire, 815., -613.),
            (Park, 768., -855.),
            (Park, 532., -256.),
            (Park, 1100., -668.),
        ] {
            self.place(k, vec2(x, z))?;
        }
        self.zone(vec2(681., -1216.), vec2(1250., -288.), Zone::Housing, 3)?;
        self.zone(vec2(674., -770.), vec2(1092., -584.), Zone::Commerce, 3)?;
        self.zone(vec2(1012., -560.), vec2(1216., -330.), Zone::Housing, 2)?;
        self.zone(vec2(194., -305.), vec2(1092., 318.), Zone::Housing, 2)?;
        self.zone(vec2(332., -142.), vec2(578., 82.), Zone::Commerce, 2)?;
        self.mark(
            "The Crescent",
            vec2(672., -1184.),
            vec2(1216., -288.),
            Policies::default(),
        )?;
        self.mark(
            "Linden Quay",
            vec2(192., -288.),
            vec2(1024., 384.),
            Policies {
                grants: true,
                ..Default::default()
            },
        )?;
        self.grow(6, 237_000)
    }
    // Put the new substations and recycling plants up against the northern
    // freight yards. A green buffer separates their emissions from housing.
    fn relief(&mut self) -> Step {
        use RoadKind::*;
        use Service::*;
        let mut streets = vec![];
        for x in [-1088., -704., -320.] {
            streets.push([vec2(x, -960.), vec2(x, -1376.)]);
        }
        for y in [-1168., -1376.] {
            streets.push([vec2(-1088., y), vec2(-320., y)]);
        }
        self.roads(&streets, Street)?;
        for x in [-1088., -704.] {
            for dx in [56., 133., 224., 313.] {
                self.place(Power, vec2(x + dx, -1142.))?;
                if dx < 300. {
                    self.place(Water, vec2(x + dx, -1185.))?;
                    self.place(Waste, vec2(x + dx, -1350.))?;
                }
            }
        }
        self.zone(vec2(-1090., -1440.), vec2(-278., -1028.), Zone::Industry, 1)?;
        self.mark(
            "North Yards",
            vec2(-1152., -1472.),
            vec2(-256., -1024.),
            Policies {
                clean_air: true,
                ..Default::default()
            },
        )?;
        self.grow(4, 245_000)
    }
    fn east_bank(&mut self) -> Step {
        use RoadKind::*;
        use Service::*;
        self.road(vec2(1168., -640.), vec2(2304., -640.), Avenue)?;
        // The two old farm tracks fan away from the bridge. This leaves a
        // long triangular neighbourhood between the ridge and the water.
        let mut streets = vec![];
        for x in [1504., 1632., 1760., 1888., 2016., 2144.] {
            let north = vec2(x - 116., -1112.);
            let south = vec2(x - 240., -96.);
            streets.push([north, vec2(x, -640.)]);
            streets.push([vec2(x, -640.), south]);
        }
        for z in [-1112., -956., -800., -496., -352., -224., -96.] {
            let drift = if z < -640. {
                116. * (z + 640.) / 472.
            } else {
                -240. * (z + 640.) / 544.
            };
            streets.push([vec2(1504. + drift, z), vec2(2144. + drift, z)]);
        }
        self.roads(&streets, Street)?;
        self.road(vec2(1760., -640.), vec2(1520., -96.), Avenue)?;
        for (k, x, z) in [
            (Park, 1565., -665.),
            (Health, 1684., -664.),
            (School, 1811., -610.),
            (Police, 1962., -665.),
            (Fire, 1812., -662.),
            (Park, 1520., -815.),
            (Park, 1472., -327.),
            (Bus, 1594., -647.),
            (Bus, 2070., -633.),
            (Metro, 1862., -634.),
        ] {
            self.place(k, vec2(x, z))?;
        }
        // Hold the final frontage open for the second bridge approach.
        self.zone(vec2(1212., -1152.), vec2(2232., -104.), Zone::Housing, 2)?;
        self.zone(vec2(1440., -695.), vec2(2240., -582.), Zone::Commerce, 2)?;
        self.zone(vec2(1460., -1132.), vec2(1988., -820.), Zone::Housing, 1)?;
        self.zone(vec2(1720., -514.), vec2(2020., -126.), Zone::Housing, 1)?;
        self.mark(
            "Five Points",
            vec2(1216., -1184.),
            vec2(2240., -32.),
            Policies {
                reuse: true,
                ..Default::default()
            },
        )?;
        self.grow(6, 373_000)
    }
    fn south_bridge(&mut self) -> Step {
        use RoadKind::*;
        use Service::*;
        self.road(vec2(0., -352.), vec2(0., 1088.), Avenue)?;
        self.road(vec2(-576., 832.), vec2(1216., 832.), Avenue)?;
        let mill_road = paths(
            vec2(1216., 832.),
            vec2(1520., -96.),
            Stroke::Curve,
            Some(vec2(1224., 200.)),
        );
        self.roads(&mill_road, Avenue)?;
        let mut streets = Vec::new();
        // Roads and short residential crescents by the riverside park.
        for (x, z, end) in [
            (384., 352., 330.),
            (290.04, 294., 224.),
            (196.08, 236., 102.),
        ] {
            streets.extend(paths(
                vec2(x, z),
                vec2(end, 832.),
                Stroke::Curve,
                Some(vec2(end - 31., 558.)),
            ));
        }
        for y in [472., 658.] {
            streets.push([vec2(0., y), vec2(342., y)]);
        }
        let mut terraces = Vec::new();
        for j in 0..4 {
            let x = -126. - j as f32 * 134.;
            let a = vec2(x, -118. + j as f32 * 62.);
            let b = vec2(x, 832.);
            let path = paths(a, b, Stroke::Curve, Some(vec2(x - 180., 492.)));
            streets.extend_from_slice(&path);
            terraces.push(path);
        }
        for y in [225., 528.] {
            let mut prev = vec2(0., y);
            for terrace in &terraces {
                let next = Self::crossing(terrace, y);
                streets.push([prev, next]);
                prev = next;
            }
        }
        // The lane to the terraces leaves the old corner at an angle.
        self.city.demolish(vec2(-298., -331.))?;
        streets.push([vec2(-320., -352.), terraces[1][0][0]]);
        let mut shore = Vec::new();
        for j in 0..2 {
            let a = vec2(1264. + j as f32 * 128., -96.);
            let b = vec2(764. + j as f32 * 128., 832.);
            let path = paths(a, b, Stroke::Curve, Some(vec2(b.x, 96.)));
            streets.extend_from_slice(&path);
            shore.push(path);
        }
        for y in [248., 496., 668.] {
            let a = Self::crossing(&shore[0], y);
            let b = Self::crossing(&shore[1], y);
            let c = Self::crossing(&mill_road, y);
            streets.extend([[a, b], [b, c], [c, vec2(1744., y)]]);
        }
        self.roads(&streets, Street)?;
        self.roads(
            &[
                [vec2(1744., 248.), vec2(1744., 832.)],
                [vec2(1936., 248.), vec2(1936., 832.)],
                [vec2(2128., 248.), vec2(2128., 832.)],
                [vec2(1744., 248.), vec2(2128., 248.)],
                [vec2(1744., 496.), vec2(2128., 496.)],
                [vec2(1744., 668.), vec2(2128., 668.)],
                [vec2(1216., 832.), vec2(2128., 832.)],
            ],
            Street,
        )?;
        for x in [1792., 1876., 1988., 2071.] {
            self.place(Power, vec2(x, 472.))?;
            self.place(Water, vec2(x, 650.))?;
            if x < 2000. {
                self.place(Waste, vec2(x, 808.))?;
            }
        }
        for (k, x, z) in [
            (Fire, 24., 176.),
            (Police, -22., 385.),
            (Health, 24., 558.),
            (School, -24., 604.),
            (Park, 26., 763.),
            (Metro, 7., 350.),
            (Bus, 71., 820.),
            (Bus, -342., 844.),
            (Metro, 942., 840.),
            (Bus, 1024., 841.),
            (Bus, 1428., 661.),
            (Park, 944., 475.),
            (Health, 1010., 521.),
            (Fire, 1136., 474.),
            (School, 1056., 640.),
            (Police, 1138., 690.),
        ] {
            self.place(k, vec2(x, z))?;
        }
        self.zone(vec2(-730., -214.), vec2(141., 964.), Zone::Housing, 1)?;
        self.zone(vec2(140., 377.), vec2(428., 976.), Zone::Housing, 1)?;
        self.zone(vec2(-383., 734.), vec2(116., 908.), Zone::Commerce, 1)?;
        self.zone(vec2(654., -16.), vec2(1386., 994.), Zone::Housing, 2)?;
        self.zone(vec2(705., 427.), vec2(1144., 562.), Zone::Commerce, 2)?;
        self.zone(vec2(1416., 144.), vec2(2208., 924.), Zone::Industry, 2)?;
        self.mark(
            "Willow Park",
            vec2(-744., -240.),
            vec2(160., 960.),
            Policies {
                low_rise: true,
                ..Default::default()
            },
        )?;
        self.mark(
            "The Meadows",
            vec2(160., 384.),
            vec2(426., 960.),
            Policies {
                low_rise: true,
                ..Default::default()
            },
        )?;
        self.mark(
            "Southbank",
            vec2(672., 0.),
            vec2(1408., 960.),
            Policies {
                grants: true,
                ..Default::default()
            },
        )?;
        self.mark(
            "Anchor Mills",
            vec2(1408., 96.),
            vec2(2208., 928.),
            Policies {
                clean_air: true,
                ..Default::default()
            },
        )?;
        self.grow(6, 317_000)
    }
    fn orchards(&mut self) -> Step {
        use RoadKind::*;
        use Service::*;
        self.road(vec2(0., 1088.), vec2(0., 2160.), Street)?;
        for (j, y) in [1104., 1280., 1456., 1632., 1808., 1984.]
            .into_iter()
            .enumerate()
        {
            self.road(vec2(0., y), vec2(-864. - (j % 3) as f32 * 176., y), Street)?;
        }
        self.zone(vec2(-1296., 1026.), vec2(42., 2070.), Zone::Farm, 1)?;
        self.zone(vec2(-1096., 1470.), vec2(-452., 1710.), Zone::Farm, 3)?;
        self.zone(vec2(-1280., 1710.), vec2(-260., 2060.), Zone::Farm, 2)?;
        self.mark(
            "Orchard Vale",
            vec2(-1312., 1024.),
            vec2(128., 2176.),
            Policies {
                reuse: true,
                ..Default::default()
            },
        )?;
        self.road(vec2(2128., 496.), vec2(2336., 496.), Street)?;
        self.road(vec2(2336., 218.), vec2(2336., 848.), Street)?;
        for z in [278., 358., 435., 570., 673., 780.] {
            self.place(Power, vec2(2316., z))?;
            if z < 590. {
                self.place(Water, vec2(2356., z))?;
            }
        }
        self.road(vec2(128., -832.), vec2(128., -448.), Avenue)?;
        self.road(vec2(128., -712.), vec2(256., -712.), Avenue)?;
        self.road(vec2(-128., -960.), vec2(-128., -496.), Avenue)?;
        self.grow(7, 130_000)
    }
}

pub fn build(land: &Land) -> Result<City, String> {
    let mut plan = Plan {
        city: City::empty(land.seed),
        land,
    };
    plan.old_town()?;
    plan.west_works()?;
    plan.crescent()?;
    plan.relief()?;
    plan.east_bank()?;
    plan.south_bridge()?;
    plan.orchards()?;
    Ok(plan.city)
}

#[cfg(test)]
#[test]
fn alder_bend_grows_on_connected_streets() {
    let land = Land::generate(DEFAULT_SEED);
    let city = build(&land).unwrap();
    let sim = Simulation::new(&city, &land);
    let mut degree = vec![0; city.roads.nodes.len()];
    for &edge in &city.roads.edges {
        degree[edge.a] += 1;
        degree[edge.b] += 1;
        let [a, b] = city.roads.ends(edge);
        assert!(a.distance(b) > 10., "Short connection {a:?} to {b:?}");
    }
    for (&n, &point) in degree.iter().zip(&city.roads.nodes) {
        if n == 1 {
            assert!(land.height(point) > 2., "Road ends in water at {point:?}");
        }
    }
    assert!(city.districts.valid());
    assert_eq!(sim.network.components, 1);
    assert_eq!(sim.stats.disconnected, 0);
    assert!(sim.stats.population() >= 60_000 && sim.stats.developed >= 2_500);
    assert!(sim.stats.ledger.net() > 0);
    assert!(sim.stats.supply.ratios().into_iter().all(|n| n >= 0.97));
    assert!(sim.stats.peak_traffic > 1.2);
    assert!(
        city.lots
            .iter()
            .any(|l| l.zone == Zone::Farm && l.stage > 0)
    );
}
