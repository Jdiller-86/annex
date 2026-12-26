//! A short shareable cut and the new chapters in the gameplay tour. Each
//! shot uses the normal camera, procedural city and weather transitions.
use super::*;
use crate::climate::{Climate, Season, Settings, Weather};

fn sky(season: Season, weather: Weather) -> Settings {
    Settings {
        season: Some(season),
        weather: Some(weather),
    }
}

impl Film<'_> {
    fn set_sky(&mut self, season: Season, weather: Weather) -> io::Result<()> {
        self.game.climate = Climate::new(sky(season, weather));
        self.warm()
    }

    pub(super) fn districts(&mut self) -> io::Result<()> {
        self.cut(Start::Alder, "bend", 15.25, true, "", "")?;
        self.game.set_speed(0);
        self.camera(Camera {
            focus: vec2(412., -67.),
            yaw: 0.02,
            pitch: 1.47,
            distance: 3740.,
        });
        self.warm()?;
        self.hold(0.8)?;
        self.click(pos2(416., 110.))?;
        assert!(self.game.district_map());
        self.hold(1.7)?;
        self.click(pos2(123., 267.))?;
        let id = self.game.tools.planner.selected.expect("Crescent");
        let before = self.game.city.districts.areas[id].as_ref().unwrap().style;
        self.move_to(
            1.65,
            Camera {
                focus: vec2(907., -596.),
                yaw: 1.32,
                pitch: 0.43,
                distance: 561.,
            },
        )?;
        self.click(pos2(self.ctx.content_rect().right() - 45., 304.))?;
        assert!(!self.game.district_map());
        assert_ne!(
            self.game.city.districts.areas[id].as_ref().unwrap().style,
            before
        );
        self.hold(1.75)?;
        self.game.key(KeyCode::Escape);
        self.game.key(KeyCode::F2);
        self.caption.heading = "Alder Bend";
        self.caption.note = "Local plans shape the riverfront";
        self.game.set_speed(1);
        self.move_to(
            2.45,
            Camera {
                yaw: 1.52,
                distance: 656.,
                pitch: 0.30,
                ..self.game.camera
            },
        )
    }

    pub(super) fn snowfall(&mut self) -> io::Result<()> {
        self.cut(Start::Alder, "arc", 15.35, false, "", "")?;
        self.set_sky(Season::Autumn, Weather::Clear)?;
        self.hold(0.65)?;
        self.game.climate.select(
            sky(Season::Winter, Weather::Snow),
            self.game.city.seed,
            self.game.calendar(),
        );
        self.move_to(
            4.3,
            Camera {
                yaw: 1.32,
                pitch: 0.29,
                distance: 805.,
                ..self.game.camera
            },
        )
    }

    fn rain(&mut self) -> io::Result<()> {
        self.cut(Start::City, "street", 19.15, false, "", "")?;
        self.set_sky(Season::Autumn, Weather::Rain)?;
        self.move_to(
            4.,
            Camera {
                focus: vec2(-702., -288.),
                pitch: 0.089,
                ..Camera::street()
            },
        )
    }

    pub(super) fn postcard(&mut self) -> io::Result<()> {
        self.cut(
            Start::City,
            "river",
            16.98,
            false,
            "ANNEX",
            "A city through four seasons",
        )?;
        self.set_sky(Season::Spring, Weather::Clear)?;
        self.shot(3.9, |f, t| {
            f.camera(Camera {
                focus: vec2(744. - 40. * t, -8.),
                distance: 309. - 74. * t,
                yaw: 0.322 + 0.34 * t,
                pitch: 0.161 - 0.036 * t,
            });
            f.caption.fade = (1. - t * 9.).max(0.);
        })?;
        self.cut(Start::Alder, "start", 15.65, false, "", "")?;
        self.camera(Camera {
            focus: vec2(-485., -374.),
            distance: 42.,
            pitch: 0.29,
            yaw: -0.476,
        });
        self.set_sky(Season::Spring, Weather::Clear)?;
        self.move_to(
            2.95,
            Camera {
                yaw: -0.24,
                distance: 36.,
                pitch: 0.246,
                ..self.game.camera
            },
        )?;
        self.cut(Start::Alder, "start", 16.24, false, "", "")?;
        self.camera(Camera {
            focus: vec2(1565., -665.),
            distance: 14.,
            pitch: 0.317,
            yaw: 0.68,
        });
        self.set_sky(Season::Summer, Weather::Clear)?;
        self.move_to(
            2.8,
            Camera {
                yaw: 0.32,
                distance: 11.6,
                pitch: 0.25,
                ..self.game.camera
            },
        )?;
        self.cut(Start::Empty, "farmyard", 15.45, false, "", "")?;
        self.set_sky(Season::Autumn, Weather::Clear)?;
        self.move_to(
            3.,
            Camera {
                yaw: 2.17,
                distance: 99.,
                pitch: 0.218,
                ..self.game.camera
            },
        )?;
        self.cut(Start::Alder, "terrace", 17.5, false, "", "")?;
        self.set_sky(Season::Autumn, Weather::Clear)?;
        self.move_to(
            3.45,
            Camera {
                yaw: 1.81,
                distance: 572.,
                pitch: 0.163,
                ..self.game.camera
            },
        )?;
        self.snowfall()?;
        self.rain()?;
        self.cut(
            Start::Metropolis,
            "skyline",
            18.38,
            false,
            "ANNEX",
            "Metropolis    /    340,000+ residents",
        )?;
        self.shot(4.45, |f, t| {
            f.game.hour = 18.38 + 1.48 * f64::from(ease(t));
            f.camera(Camera {
                focus: vec2(-802. - 102. * t, -210. + t * 64.),
                yaw: 1.18 - 0.36 * t,
                distance: 1030. + 368. * t,
                pitch: 0.34 + t * 0.095,
            });
            f.caption.fade = ((t - 0.82) / 0.18).clamp(0., 1.);
        })
    }
}
