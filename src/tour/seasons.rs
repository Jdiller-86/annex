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
        let dock = dock::Dock::new(self.ctx.content_rect().size());
        self.click(dock.find("City").unwrap())?;
        self.click(dock::office(self.game.tools.desk, 0).center())?;
        assert!(self.game.district_map());
        self.hold(1.7)?;
        self.click(self.game.tools.list + egui::vec2(107., 126.))?;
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
        self.click(self.game.tools.pane_point(1321., 304.))?;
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

    pub(super) fn market_line(&mut self) -> io::Result<()> {
        self.cut(
            Start::Crossroads,
            "flyover",
            16.7,
            false,
            "Crossroads",
            "Two export routes and four transit lines",
        )?;
        self.move_to(
            3.6,
            Camera {
                focus: vec2(-1772., -640.),
                distance: 232.,
                pitch: 0.26,
                yaw: -0.69,
            },
        )?;
        self.cut(Start::Crossroads, "start", 16.8, true, "", "")?;
        self.game.set_speed(0);
        self.hold(1.55)?;
        self.click(dock::advice(1).center())?;
        assert_eq!(self.game.tools.pane, Pane::Transit);
        self.hold(1.65)?;
        self.click(self.game.tools.pane_point(1164., 479.))?;
        self.hold(0.75)?;
        self.click(self.game.tools.pane_point(1352., 292.))?;
        self.hold(0.94)?;
        let waiting = self.game.simulation.network.lines.runs[1].left;
        self.click(self.game.tools.pane_point(1288., 479.))?;
        let after = self.game.simulation.network.lines.runs[1].left;
        assert!(waiting > 100. && after < 1.);
        println!("Market Line: {waiting:.0} to {after:.0} waiting");
        self.hold(2.1)?;
        self.cut(Start::Crossroads, "causeway", 17.4, false, "", "")?;
        self.move_to(
            3.3,
            Camera {
                yaw: -1.2,
                distance: 490.,
                pitch: 0.107,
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

    /// Fly through the detail transitions with the live renderer. The
    /// endpoints also work verbatim with --view for matching stills.
    pub(super) fn rooftops(&mut self) -> io::Result<()> {
        let view = |s| Camera::framing(s, &[None; 3]).expect("valid tour camera");
        for (city, season, hour, seconds, start, end) in [
            (
                Start::City,
                Season::Summer,
                14.,
                7.,
                "-270,-184,1080,54,29",
                "-260,-180,345,36,42",
            ),
            (
                Start::Alder,
                Season::Summer,
                14.4,
                7.,
                "500,-134,2112,57,17",
                "663,-386,695,37,52",
            ),
            (
                Start::Valley,
                Season::Summer,
                14.7,
                5.,
                "-909,2400,855,51,110",
                "-881,2380,368,36,133",
            ),
            (
                Start::Town,
                Season::Autumn,
                15.9,
                6.,
                "-335,-333,227,39,157",
                "-326,-313,600,53,131",
            ),
            (
                Start::Metropolis,
                Season::Summer,
                16.4,
                7.,
                "-260,-180,2440,51,35",
                "-451,-205,890,34,59",
            ),
        ] {
            self.cut(city, "start", hour, false, "", "")?;
            self.camera(view(start));
            self.set_sky(season, Weather::Clear)?;
            self.move_to(seconds, view(end))?;
        }
        // Track the same blocks through sunset so the changing window
        // lights and shadow edges can be inspected without a cut.
        self.cut(Start::City, "start", 17., false, "", "")?;
        let start = view("-260,-180,735,40,28");
        self.camera(start);
        self.set_sky(Season::Summer, Weather::Clear)?;
        self.shot(9., |f, t| {
            f.game.hour = 17. + 3.75 * f64::from(ease(t));
            f.camera(Camera {
                yaw: start.yaw + 0.28 * t,
                distance: start.distance + 210. * t,
                pitch: start.pitch + 0.10 * t,
                ..start
            });
        })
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
