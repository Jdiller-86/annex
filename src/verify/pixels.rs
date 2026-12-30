//! Compare the captured, HUD-composited PNG with the city, independently of
//! the texture layout, GPU tags and the values returned by Layer::pixels.
use super::{Layer, RES, SIZE, Session, Zone};
use crate::{
    overlay::scale,
    simulation::{ADEQUATE, fields},
};
use glam::{Vec2, Vec3};
use serde_json::json;
use std::{collections::BTreeMap, fs::File, io::BufReader};

// data_color mixes the tint with neutral shading. Daylight haze and the film
// curve leave about half the legend's channel contrast at this camera height.
// Remove brightness (sunlit roofs vs asphalt) but retain contrast so that grey
// or barely tinted pixels fail. Even the least saturated ramp colour is >23
// levels from grey here. Allow 16 for variations in lighting and temporal AA.
const TOLERANCE: f32 = 16.;

pub(crate) fn read_rgba(path: &std::path::Path, size: [u32; 2]) -> Vec<u8> {
    let file = File::open(path).unwrap();
    let mut reader = png::Decoder::new(BufReader::new(file)).read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut data).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    assert_eq!([info.width, info.height], size);
    data
}
fn chroma_error(observed: [u8; 3], legend: [u8; 3], contrast: f32) -> f32 {
    let chroma = |rgb: [u8; 3]| {
        let v = Vec3::from_array(rgb.map(f32::from));
        v - v.element_sum() / 3.
    };
    (chroma(observed) - chroma(legend) * contrast)
        .abs()
        .max_element()
}

// Read simulation channels directly so an incorrect layer-to-service mapping
// in the renderer cannot also change the expected answer.
fn field_level(layer: Layer, cell: fields::Cell) -> f32 {
    match layer {
        Layer::Pollution => 1. - cell.pollution * 1.58,
        Layer::Fire => cell.coverage[0],
        Layer::Police => cell.coverage[1],
        Layer::Health => cell.coverage[2],
        Layer::School => cell.coverage[3],
        Layer::Parks => cell.coverage[4],
        _ => unreachable!(),
    }
}

fn supply(ratio: f32) -> f32 {
    if ratio >= ADEQUATE {
        1.
    } else {
        if ratio > 0. { 0.5 } else { 0. }
    }
}

#[derive(Default, Debug, serde::Serialize)]
struct Score {
    matched: usize,
    sampled: usize,
}
impl Score {
    fn add(&mut self, matched: bool) {
        self.sampled += 1;
        self.matched += usize::from(matched);
    }
}

impl Session {
    fn pixels(&self, name: &str) -> Vec<u8> {
        Self::read_png(&self.folder.join(format!("{name}.png")))
    }
    pub(super) fn read_png(path: &std::path::Path) -> Vec<u8> {
        Self::read_size(path, SIZE)
    }
    pub(super) fn read_size(path: &std::path::Path, size: [u32; 2]) -> Vec<u8> {
        read_rgba(path, size)
    }

    pub(super) fn window_pixels(&self) -> serde_json::Value {
        let lit = self.pixels("07-lit");
        let dark = self.pixels("07-blackout");
        let restored = self.pixels("07-reconnected");
        let mut lost = 0;
        let mut recovered = 0;
        // Count a large brightness change in the red and green channels
        // together so lamp colour noise alone cannot pass.
        let light = |p: &[u8; 4]| i32::from(p[0]) + i32::from(p[1]);
        for ((a, b), c) in lit
            .as_chunks::<4>()
            .0
            .iter()
            .zip(dark.as_chunks::<4>().0)
            .zip(restored.as_chunks::<4>().0)
        {
            if light(a) - light(b) > 90 {
                lost += 1;
                if (light(c) - light(a)).abs() <= 25 {
                    recovered += 1;
                }
            }
        }
        println!(
            "Residential power cut darkened {lost} bright pixels, {recovered} restored by undo"
        );
        assert!(lost > 2000 && recovered * 100 >= lost * 90);
        json!({"darkened":lost,"restored":recovered})
    }

    fn sample(&self, image: &[u8], pos: Vec2) -> [u8; 3] {
        let screen = self.project(pos); // also rejects HUD-blocked positions
        assert!(
            screen.min_element() >= 0. && (screen - RES).max_element() < 0.,
            "offscreen {pos}"
        );
        let p = screen.as_uvec2();
        let i = ((p.y * SIZE[0] + p.x) * 4) as usize;
        [image[i], image[i + 1], image[i + 2]]
    }

    pub(super) fn water_pixels(&self, name: &str, restored: bool) -> usize {
        assert_eq!(self.game.overlay, Layer::Water);
        let image = self.pixels(name);
        let mut good = 0;
        for lot in &self.game.city.lots {
            let [r, g, _] = self.sample(&image, lot.parcel.pos);
            let delta = i32::from(g) - i32::from(r);
            good += usize::from(if restored { delta > 30 } else { delta < -30 });
        }
        let count = self.game.city.lots.len();
        println!("Water map {name} matched {good} of {count} rendered lot centres");
        assert!(count > 200 && good * 100 >= count * 98);
        good
    }

    // Untagged land takes a separate, filtered lookup in the shader. Sample
    // cell centres just outside the east and west streets, clear of the HUD.
    // Pollution and school reach have both extremes on this strip. Their
    // faintest tints have only 16–19% opacity, so use signed channel contrast
    // beyond the neutral map's slight blue cast and skip the transition band.
    fn field_pixels(&self, image: &[u8]) -> serde_json::Value {
        let layer = self.game.overlay;
        let mut red = Score::default();
        let mut green = Score::default();
        for (i, &cell) in self.game.simulation.fields.cells.iter().enumerate() {
            let pos = fields::center(i);
            let setback = (pos.x + 640.).abs() - 640.;
            if !(32.0..224.0).contains(&setback) || pos.y.abs() >= 576. {
                continue;
            }
            let level = field_level(layer, cell);
            let [r, g, _] = self.sample(image, pos);
            let delta = i16::from(g) - i16::from(r);
            if level <= 0.1 {
                red.add(delta < -10);
            } else if level >= 0.9 {
                green.add(delta > 15);
            }
        }
        println!("{layer:?} terrain: red {red:?}, green {green:?}");
        for score in [&red, &green] {
            assert!(
                score.sampled >= 10 && score.matched * 100 >= score.sampled * 95,
                "{layer:?} terrain: red {red:?}, green {green:?}"
            );
        }
        json!({"red":red,"green":green})
    }

    pub(super) fn map_pixels(&self, name: &str) -> serde_json::Value {
        self.verify_map(name, 0.5)
    }

    pub(super) fn verify_map(&self, name: &str, contrast: f32) -> serde_json::Value {
        let image = self.pixels(name);
        let layer = self.game.overlay;
        let city = &self.game.city;
        let sim = &self.game.simulation;
        let mut total = Score::default();
        let mut groups = BTreeMap::<_, Score>::new();
        let mut error_sum = 0.;
        let mut check = |pos, group, expected| {
            let observed = self.sample(&image, pos);
            let error = chroma_error(observed, expected, contrast);
            error_sum += error;
            total.add(error <= TOLERANCE);
            groups.entry(group).or_default().add(error <= TOLERANCE);
        };
        let mut ramp = |pos, level: Option<f32>| {
            let Some(level) = level else {
                check(pos, "no residents", [0; 3]);
                return;
            };
            let group = if level <= 0.2 {
                "red"
            } else if level >= 0.8 {
                "green"
            } else {
                "intermediate"
            };
            let [r, g, b, _] = scale(level);
            check(pos, group, [r, g, b]);
        };
        match layer {
            Layer::Work => {
                for (lot, c) in city.lots.iter().zip(&sim.conditions) {
                    let (group, tint) = if !c.access || c.work.separated > 0. {
                        if lot.zone == Zone::Housing {
                            ("homes", scale(0.))
                        } else {
                            ("jobs", crate::overlay::PROVIDER)
                        }
                    } else if c.work.limited() {
                        ("limited", scale(0.5))
                    } else {
                        ("connected", scale(1.))
                    };
                    check(lot.parcel.pos, group, [tint[0], tint[1], tint[2]]);
                }
            }
            Layer::Growth => {
                use crate::simulation::Potential;
                for (i, lot) in city.lots.iter().enumerate() {
                    let (group, tint) = match sim.development(city, i).0 {
                        Potential::Ready => ("ready", scale(1.)),
                        Potential::Building => ("recent", scale(0.5)),
                        Potential::Blocked => ("blocked", scale(0.)),
                        Potential::AtLimit => ("limit", crate::overlay::PROVIDER),
                    };
                    check(lot.parcel.pos, group, [tint[0], tint[1], tint[2]]);
                }
            }
            Layer::Traffic => {
                // Roads carry the full tint. Parcels only show a faint hint of
                // the adjacent road and junctions can belong to several edges.
                for (i, &edge) in city.roads.edges.iter().enumerate() {
                    let [a, b] = city.roads.ends(edge);
                    ramp((a + b) * 0.5, Some((1. - sim.network.load[i]) * 2.));
                }
            }
            Layer::Zoning => {
                for lot in &city.lots {
                    check(lot.parcel.pos, lot.zone.name(), lot.zone.color());
                }
            }
            _ => {
                for (i, lot) in city.lots.iter().enumerate() {
                    let pos = lot.parcel.pos;
                    let c = sim.conditions[i];
                    if matches!(layer, Layer::Skills | Layer::Approval | Layer::Wellbeing)
                        && (lot.zone != Zone::Housing || lot.occupied == 0)
                    {
                        ramp(pos, None);
                        continue;
                    }
                    let level = match layer {
                        Layer::Value => c.value,
                        Layer::Transit => c.transit * 2.25,
                        Layer::Power => supply(c.supply[0]),
                        Layer::Water => supply(c.supply[1]),
                        Layer::Waste => supply(c.supply[2]),
                        Layer::Pollution => 1. - c.pollution * 1.58,
                        Layer::Noise => 1. - c.noise * 1.4,
                        Layer::Crime => 1. - c.crime * 1.8,
                        Layer::Wellbeing => c.health,
                        Layer::Approval => c.approval,
                        Layer::Skills => lot.skill as f32 / 100.,
                        Layer::Fire => c.coverage[0],
                        Layer::Police => c.coverage[1],
                        Layer::Health => c.coverage[2],
                        Layer::School => c.coverage[3],
                        Layer::Parks => c.coverage[4],
                        Layer::HighSchool => c.coverage[5],
                        Layer::College => c.coverage[6],
                        Layer::Culture => c.coverage[7],
                        _ => unreachable!(),
                    };
                    ramp(pos, Some(level));
                }
            }
        }
        let mean = error_sum / total.sampled as f32;
        println!(
            "{name}: {}/{} matched, mean chroma error {mean:.2}/255, {groups:?}",
            total.matched, total.sampled
        );
        // Allow 3% for roof edges and subpixel jitter. Also check each colour
        // group with at least ten samples (up to one miss per ten), so e.g.
        // the busiest roads cannot disappear into the free-flowing majority.
        let required: &[&str] = match layer {
            Layer::Zoning => &[
                Zone::Housing.name(),
                Zone::Commerce.name(),
                Zone::Industry.name(),
            ],
            Layer::Traffic | Layer::Pollution | Layer::Parks | Layer::Transit => &["red", "green"],
            _ => &[],
        };
        for &key in required {
            assert!(
                groups.get(key).is_some_and(|v| v.sampled >= 10),
                "{name}: missing {key} samples"
            );
        }
        assert!(
            total.sampled > 200 && total.matched * 100 >= total.sampled * 97,
            "{name}: {total:?} {groups:?}"
        );
        for (key, score) in &groups {
            if score.sampled >= 10 {
                assert!(
                    score.matched * 100 >= score.sampled * 90,
                    "{name} {key}: {score:?}"
                );
            }
        }
        let mut result = json!({
            "state":name, "matched":total.matched, "sampled":total.sampled, "groups":groups,
            "locations":if layer == Layer::Traffic {"road_midpoints"} else {"lot_centres"},
            "contrast":contrast,"mean_chroma_error":mean, "tolerance":TOLERANCE
        });
        if matches!(layer, Layer::Pollution | Layer::School) {
            result["terrain"] = self.field_pixels(&image);
        }
        result
    }
}

#[test]
fn grey_pixels_and_swapped_colours_cannot_match_the_legend() {
    let ramp = |i| {
        let [r, g, b, _] = scale(i as f32 / 255.);
        [r, g, b]
    };
    for contrast in [0.5, 0.64] {
        for i in 0..=255 {
            assert!(chroma_error([128; 3], ramp(i), contrast) > TOLERANCE);
        }
        let shaded = |rgb: [u8; 3]| rgb.map(|x| (f32::from(x) * contrast).round() as u8 + 40);
        let zones = crate::city::ZONES.map(|z| z.color());
        for expected in zones {
            for actual in zones {
                assert_eq!(
                    chroma_error(shaded(actual), expected, contrast) <= TOLERANCE,
                    actual == expected
                );
            }
        }
        assert!(chroma_error(shaded(ramp(0)), ramp(255), contrast) > TOLERANCE);
        assert!(chroma_error(shaded(ramp(255)), ramp(0), contrast) > TOLERANCE);
    }
}
