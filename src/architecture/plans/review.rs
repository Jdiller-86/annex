//! Offscreen workshop for scripts/design.py. Each draft has a fresh test
//! process. The normal game never accepts alternate plans or forced addresses.
use super::*;
use crate::{
    camera::Camera,
    city::City,
    district::Bounds,
    game::{Game, Options},
    render::Renderer,
    road::RoadKind,
};
use glam::Vec2;
use serde_json::json;
use std::{fs, path::Path};

struct Selection {
    seed: u32,
    sheet: u8,
}

static PREVIEW: OnceLock<Selection> = OnceLock::new();

pub(in crate::architecture) fn house(seed: u32) -> Option<&'static Design<Cottage>> {
    let selection = PREVIEW.get().filter(|p| p.seed == seed)?;
    book().houses.iter().find(|d| d.sheet == selection.sheet)
}

pub(in crate::architecture) fn block(seed: u32) -> Option<&'static Design<Block>> {
    let selection = PREVIEW.get().filter(|p| p.seed == seed)?;
    book().blocks.iter().find(|d| d.sheet == selection.sheet)
}

#[derive(Deserialize, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum SiteKind {
    Standard,
    Narrow,
    Wide,
    Corner,
    Hill,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Study {
    name: String,
    size: [u32; 2],
    style: Style,
    site: SiteKind,
    views: Vec<String>,
    variant: u32,
}

impl Study {
    fn lot(&self, land: &Land, city: &mut City) -> Result<u8, String> {
        let (sheet, zone, width, stage) =
            if let Some(p) = book().houses.iter().find(|p| p.name == self.name) {
                (
                    p.sheet,
                    Zone::Housing,
                    (p.build.width * 2.0).clamp(17., 33.),
                    1,
                )
            } else if let Some(p) = book().blocks.iter().find(|p| p.name == self.name) {
                let zone = match p.build.program {
                    Use::Apartments => Zone::Housing,
                    Use::Office => Zone::Office,
                    Use::Shop => Zone::Commerce,
                };
                (p.sheet, zone, (p.build.width / 0.73).clamp(19., 39.), 2)
            } else {
                return Err(format!("Unknown plan {}", self.name));
            };
        let dwelling = stage == 1;
        let width = match self.site {
            SiteKind::Narrow if dwelling => 13.625,
            SiteKind::Wide if dwelling => 31.65,
            SiteKind::Narrow => 18.,
            SiteKind::Wide => 38.,
            _ => width,
        };
        let depth = if dwelling { 28. } else { 33. };
        let distance = 6.65 + depth * 0.5;
        let site = |front| Parcel {
            front,
            pos: front + vec2(0., distance),
            size: vec2(width, depth),
            yaw: 0.,
        };
        let mut front = vec2(-138., 16.);
        if self.site == SiteKind::Hill {
            // Find real dry sloping ground on this region, including the
            // approaches to both adjacent lots. Don't move any vertices.
            // The central valley alone has no suitable crossfall at
            // some house widths. Sample it first, then use the uplands.
            let candidates = |radius: i32, step: f32| {
                (-radius..radius).flat_map(move |z| {
                    (-radius..radius).map(move |x| vec2(x as f32, z as f32) * step)
                })
            };
            front = candidates(32, 48.)
                .chain(candidates(128, 12.))
                .chain(candidates(192, 24.))
                .find(|&at| {
                    let g = Site::survey(land, site(at), [false; 2]);
                    let rise = g.left.abs().max(g.right.abs());
                    (1.8..3.4).contains(&rise)
                        && (g.left - g.right).abs() > 0.72
                        && [-1., 0., 1.]
                            .into_iter()
                            .all(|side| site(at + vec2(side * (width + 0.21), 0.)).buildable(land))
                        // Keep the inspection cameras out of a forest, and
                        // avoid unusually steep roads below the hill.
                        && [-24.,0.,24.].into_iter().all(|x| {
                            let street=at+vec2(x,0.);
                            (land.height(street)-land.height(at)).abs()<1.86
                            && [-24.,55.].into_iter().all(|z|{
                                let p=street+vec2(0.,z);
                                land.woodland(p,land.sample(p)[3])<0.09
                            })
                        })
                        && [-64., 0., 64.].into_iter().all(|x| {
                            [0., 42.]
                                .into_iter()
                                .all(|z| land.height(at + vec2(x, z)) > 4.)
                        })
                })
                .ok_or("No sloping site")?;
        }
        city.roads.build(
            &[[front - vec2(200., 0.), front + vec2(136., 0.)]],
            RoadKind::Street,
        );
        if self.site == SiteKind::Corner {
            let cross = front + vec2(width * 0.5 + 6.5, 0.);
            city.roads
                .build(&[[cross, cross + vec2(0., 110.)]], RoadKind::Street);
        }
        // Keep the substation well outside the composition, on the same
        // network. Even an isolated study needs electricity at dusk.
        let kind = crate::city::Service::Power;
        let power = front - vec2(158., 0.);
        let size = kind.footprint();
        city.sites.push(crate::city::Site {
            kind,
            parcel: Parcel {
                front: power,
                pos: power + vec2(0., size.y * 0.5 + 6.65),
                size,
                yaw: 0.,
            },
        });
        let bounds = Bounds::drag(front - Vec2::splat(150.), front + Vec2::splat(150.));
        let district = city.districts.create(bounds)?;
        city.districts.areas[district].as_mut().unwrap().style = self.style;
        let make = |parcel: Parcel, seed: u32| {
            let mut lot = Lot::new(parcel, zone, stage, seed);
            lot.wealth = 2;
            lot.stage = stage;
            lot.age = 1800;
            lot.occupied = lot.capacity();
            lot
        };
        // Keep the heights comparable as the plot changes. Vary finishes
        // with the variant control and leave neighbours on normal selection.
        let mut middle = make(site(front), 175);
        middle.seed = (0..1000)
            .map(|i| hash(self.variant.wrapping_mul(1000).wrapping_add(i)))
            .find(|&s| {
                middle.seed = s;
                let floors = middle.plan().floors;
                if dwelling { floors == 2 } else { floors <= 6 }
            })
            .ok_or("No matching height")?;
        middle.occupied = middle.capacity();
        city.lots.push(middle);
        for side in [-1., 1.] {
            if side > 0. && self.site == SiteKind::Corner {
                continue;
            }
            city.lots.push(make(
                site(front + vec2(side * (width + 0.21), 0.)),
                city.seed,
            ));
        }
        Ok(sheet)
    }
}

#[test]
fn every_drawing_fits_a_street_on_a_real_hill() {
    let land = Land::generate(crate::land::DEFAULT_SEED);
    let pages = book();
    for label in pages
        .houses
        .iter()
        .map(|p| &p.name)
        .chain(pages.blocks.iter().map(|p| &p.name))
    {
        let mut city = City::empty(land.seed);
        let study = Study {
            name: label.clone(),
            site: SiteKind::Hill,
            style: Style::Auto,
            size: [1280, 720],
            views: vec![],
            variant: 0,
        };
        study
            .lot(&land, &mut city)
            .unwrap_or_else(|e| panic!("{label}: {e}"));
        assert!(city.lots.iter().all(|lot| lot.parcel.buildable(&land)));
        let site = Site::survey(&land, city.lots[0].parcel, [false; 2]);
        assert!((site.left - site.right).abs() > 0.72);
    }
}

fn draw(study: Study, folder: &Path) -> Result<serde_json::Value, String> {
    if !study.size.iter().all(|v| (240..=4096).contains(v)) {
        return Err("Use a preview between 240 and 4096 pixels per side".into());
    }
    let mut game = Game::new(&Options {
        clean: true,
        size: study.size,
        save_path: Some(folder.join("preview.annex")),
        ..Options::parse()
    });
    game.speed = 0;
    let sheet = study.lot(&game.land, &mut game.city)?;
    let seed = game.city.lots[0].seed;
    assert!(PREVIEW.set(Selection { seed, sheet }).is_ok());
    game.rebuild();
    assert!(game.simulation.conditions[0].supply[0] > 0.97);
    let lot = &game.city.lots[0];
    let parcel = lot.parcel;
    let streets = crate::scene::fabric::survey(&game.city, &game.land)[0].side_streets;
    assert_eq!(streets[1], study.site == SiteKind::Corner);
    let site = Site::survey(&game.land, parcel, streets);
    let mut model = Vec::new();
    super::super::fit(&game.land, lot, &mut model, study.style, streets);
    assert!(
        model
            .iter()
            .any(|p| matches!(p.mount, Mount::Drawing(id) if id & 63 == sheet))
    );
    let plan = lot.plan();
    let floors = plan.floors;
    let height = plan.floor_height * floors as f32;
    let breadth = if lot.stage == 1 {
        plan.width + 4.7
    } else {
        plan.width
    };
    let aspect = study.size[0] as f32 / study.size[1] as f32;
    let span = (breadth * 1.48)
        .max((height + 5.) * 1.61)
        .max((breadth + 9.) / aspect * 1.27);
    let center = parcel.pos - vec2(0., if lot.stage == 1 { 3. } else { 2. });
    // Walk up to the fitted threshold. Looking from the opposite kerb
    // can put parked cars and trees between the reviewer and the door.
    let wall = model
        .iter()
        .find(|p| p.near_wall().is_some())
        .ok_or("No ground-floor opening")?;
    let [x, _, z, _] = wall.data.origin;
    let [width, _, depth, _] = wall.data.scale;
    let door = vec2(x + entrance_x(wall, false), z - depth * 0.5);
    let rear = if wall.shape == Shape::Shell {
        entrance_x(wall, true)
    } else {
        service_x(&model, width).ok_or("No rear service bay")?
    };
    let rear = vec2(x + rear, z + depth * 0.5);
    let mut gpu = pollster::block_on(Renderer::new(None, study.size, &game.land, false));
    let ctx = egui::Context::default();
    for view in &study.views {
        let (yaw, pitch, range, hour): (f32, f32, f32, f64) = match view.as_str() {
            "front" => (157., 24., 1., 15.2),
            "entry" => (179., 6., 1., 13.4),
            "evening" => (166., 6., 1., 19.57),
            "rear" => (-7., 8., 1., 11.1),
            "garden" => (-12., 28., 1.16, 10.5),
            "roof" => (202.5, 55., 1.28, 14.1),
            "dusk" => (157., 24., 1., 19.57),
            "street" => (210., 38., 2.92, 14.5),
            _ => return Err(format!("Unknown view {view}")),
        };
        let yaw = yaw.to_radians();
        let camera = if view == "rear" {
            Camera {
                focus: rear,
                distance: if wall.shape == Shape::Shell {
                    5.25
                } else {
                    5.81
                },
                yaw,
                pitch: pitch.to_radians(),
            }
        } else if matches!(view.as_str(), "entry" | "evening") {
            Camera {
                focus: door,
                distance: (door.y - parcel.front.y - 2.42).clamp(
                    6.3,
                    if wall.shape == Shape::Shell {
                        8.35
                    } else {
                        10.5
                    },
                ),
                yaw,
                pitch: pitch.to_radians(),
            }
        } else {
            let distance = (span * range).max(27.);
            let shift =
                ((height * 0.5 - 1.6) / pitch.to_radians().tan()).clamp(0., distance * 0.37);
            Camera {
                focus: center - vec2(yaw.sin(), yaw.cos()) * shift,
                distance: distance + shift,
                pitch: pitch.to_radians(),
                yaw,
            }
        };
        game.hour = hour;
        game.camera = camera;
        game.goal = camera;
        gpu.reset_view();
        for _ in 0..16 {
            game.draw(&mut gpu, &ctx, egui::RawInput::default(), None);
            assert!(game.rendered);
        }
        let frame = gpu.rgba();
        gpu.save_png(&folder.join(format!("{view}.png")), &frame);
    }
    Ok(
        json!({ "name": study.name, "seed": seed, "parcel": parcel.size.to_array(), "floors": floors,
        "grade": [site.left,site.right], "corner": streets, "address": parcel.front.to_array(),
        "parts": model.len(), "views": study.views }),
    )
}

fn process(folder: &Path) -> Result<serde_json::Value, String> {
    let read = |name| fs::read_to_string(folder.join(name)).map_err(|e| format!("{name}: {e}"));
    let catalogue = Book::parse(&read("houses.json")?, &read("buildings.json")?)?;
    let count = catalogue.houses.len() + catalogue.blocks.len();
    assert!(CATALOGUE.set(catalogue).is_ok());
    let study =
        serde_json::from_str::<Option<Study>>(&read("study.json")?).map_err(|e| e.to_string())?;
    match study {
        Some(options) => draw(options, folder),
        None => Ok(json!({"checked": count})),
    }
}

#[test]
#[ignore = "used by scripts/design.py in an isolated test process"]
fn render_design() {
    let Some(dir) = std::env::var_os("ANNEX_STUDIO") else {
        return;
    };
    let folder = Path::new(&dir);
    let result = process(folder).unwrap_or_else(|error| json!({"error":error}));
    fs::write(folder.join("result.json"), result.to_string()).unwrap();
}
