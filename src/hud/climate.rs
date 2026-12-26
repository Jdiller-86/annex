//! The ruler shows the actual date, even when the player pins the landscape.
use super::*;
use crate::climate::{MONTHS, Season, Weather, calendar_season, month};

const ICE: Color = Color::from_rgb(159, 211, 243);
const FOLLOW_CALENDAR: &str = "Follow calendar";

fn tint(season: Season) -> Color {
    match season {
        Season::Spring => MINT,
        Season::Summer => AMBER,
        Season::Autumn => Color::from_rgb(245, 146, 93),
        Season::Winter => ICE,
    }
}

// Small, font-independent forecast symbols. Always accompanied by a name.
fn symbol(p: &Painter, center: Pos2, weather: Weather, night: bool) {
    let at = |x, y| center + vec2(x, y);
    let stroke = |a, b, color| {
        p.line_segment([a, b], Stroke::new(1.6, color));
    };
    if weather == Weather::Clear {
        if night {
            p.circle_filled(center, 10., ICE);
            p.circle_filled(at(4., -4.), 8.5, BACK);
        } else {
            p.circle_filled(center, 6.5, AMBER);
            for i in 0..8 {
                let d = egui::Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
                stroke(center + 9. * d, center + 12. * d, AMBER);
            }
        }
        return;
    }
    let color = if weather == Weather::Storm { SOFT } else { ICE };
    p.circle_filled(at(-7., -2.), 5., color);
    p.circle_filled(at(-1., -4.), 7., color);
    p.circle_filled(at(6., -2.), 5., color);
    p.rect_filled(rect(center.x - 7., center.y - 3., 13., 6.), 1, color);
    match weather {
        Weather::Fog => {
            stroke(at(-12., 6.), at(9., 6.), SOFT);
            stroke(at(-8., 10.), at(12., 10.), SOFT);
        }
        Weather::Rain => {
            for x in [-6., 0., 6.] {
                stroke(at(x, 5.), at(x - 2., 10.), ICE);
            }
        }
        Weather::Snow => {
            for (x, y) in [(-7., 7.), (0., 10.), (7., 7.)] {
                p.circle_filled(at(x, y), 1.6, PAPER);
            }
        }
        Weather::Storm => {
            stroke(at(2., 3.), at(-3., 8.), AMBER);
            stroke(at(-3., 8.), at(2., 8.), AMBER);
            stroke(at(2., 8.), at(-2., 13.), AMBER);
        }
        _ => {}
    }
}

fn choice(ui: &Ui, r: Rect, title: &str, selected: bool, color: Color) -> bool {
    let hit = ui.interact(r, ui.scope_id().with(("climate", title)), Sense::click());
    hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, selected, title));
    if title == FOLLOW_CALENDAR && ui.input(|input| input.key_pressed(egui::Key::K)) {
        hit.request_focus();
    }
    let p = ui.painter();
    let (bg, fg) = if selected {
        (color, INK)
    } else if hit.hovered() {
        (LINE, PAPER)
    } else {
        (BACK, PAPER)
    };
    p.rect_filled(r, 6, bg);
    text(p, r.center(), Align2::CENTER_CENTER, title, 13.5, fg);
    show_focus(p, r, &hit);
    hit.on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

impl Game {
    pub(super) fn climate_panel(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let date = self.calendar();
        let seed = self.land.seed;
        let mut settings = self.climate.settings;
        let (season, weather) = settings.forecast(seed, date.index);
        let current = month(date.index);
        let temperature = self.climate.conditions(seed, date).temperature(self.hour);
        let night = !(6.0..18.0).contains(&self.hour);
        // District overlays deliberately suppress the atmosphere. Give the
        // player a way back to the scene without dropping their selections.
        if self.overlay != Layer::None {
            if button(
                ui,
                rect(x + 116., y + 10., 120., 29.),
                "Hide data map",
                false,
                MINT,
            ) {
                self.overlay = Layer::None;
                self.tools.problem = None;
            }
        } else {
            let mode = match (settings.season, settings.weather) {
                (None, None) => "Automatic",
                (Some(_), None) => "Season pinned",
                (None, Some(_)) => "Weather pinned",
                (Some(_), Some(_)) => "Both pinned",
            };
            text(
                ui.painter(),
                pos2(x + 229., y + 25.),
                Align2::RIGHT_CENTER,
                mode,
                13.,
                SOFT,
            );
        }
        let p = ui.painter();
        let left = x + 15.;
        p.rect_filled(rect(left, y + 47., 260., 51.), 8, BACK);
        symbol(p, pos2(left + 25., y + 72.), weather, night);
        let stamp = format!(
            "{} {}  ·  Year {}",
            date.day(),
            MONTHS[current],
            date.year()
        );
        label(p, left + 47., y + 63., stamp, 13., SOFT);
        label(
            p,
            left + 47.,
            y + 82.,
            format!("{}  ·  {}", season.name(), weather.name()),
            15.,
            PAPER,
        );
        text(
            p,
            pos2(left + 249., y + 82.),
            Align2::RIGHT_CENTER,
            format!("{temperature} °C"),
            15.,
            tint(season),
        );

        let span = 262. / 12.;
        for (i, name) in MONTHS.iter().enumerate() {
            let start = left + i as f32 * span;
            let color = tint(calendar_season(i));
            let bar = rect(start, y + 122., span - 2., 4.);
            p.rect_filled(
                bar,
                2,
                color.gamma_multiply(if current == i { 1. } else { 0.51 }),
            );
            text(
                p,
                pos2(bar.center().x, y + 111.),
                Align2::CENTER_CENTER,
                &name[..1],
                12.,
                if current == i { color } else { SOFT },
            );
            if current == i {
                let now = pos2(start + (span - 2.) * date.phase, bar.center().y);
                p.circle_filled(now, 4., PAPER);
            }
        }
        label(p, left, y + 149., "Season", 15., PAPER);
        if choice(
            ui,
            rect(left + 121., y + 136., 139., 26.),
            FOLLOW_CALENDAR,
            settings.season.is_none(),
            MINT,
        ) {
            settings.season = None;
        }
        for (i, kind) in Season::ALL.into_iter().enumerate() {
            let bounds = rect(left + i as f32 * 66., y + 168., 62., 30.);
            if choice(
                ui,
                bounds,
                kind.name(),
                settings.season == Some(kind),
                tint(kind),
            ) {
                settings.season = Some(kind);
            }
        }
        label(p, left, y + 221., "Weather", 15., PAPER);
        if choice(
            ui,
            rect(left + 121., y + 208., 139., 26.),
            "Follow forecast",
            settings.weather.is_none(),
            MINT,
        ) {
            settings.weather = None;
        }
        for (i, kind) in Weather::ALL.into_iter().enumerate() {
            let bounds = rect(
                left + (i % 3) as f32 * 88.,
                y + 240. + (i / 3) as f32 * 34.,
                84.,
                30.,
            );
            if choice(
                ui,
                bounds,
                kind.name(),
                settings.weather == Some(kind),
                MINT,
            ) {
                settings.weather = Some(kind);
            }
        }
        self.climate.select(settings, seed, date);
        line(p, pos2(left, y + 316.), pos2(left + 260., y + 316.), LINE);
        for i in 0..3 {
            let future = date.index + i + 1;
            let (season, weather) = settings.forecast(seed, future);
            let x = left + 42. + i as f32 * 88.;
            text(
                p,
                pos2(x, y + 334.),
                Align2::CENTER_CENTER,
                &MONTHS[month(future)][..3],
                13.,
                tint(season),
            );
            text(
                p,
                pos2(x, y + 355.),
                Align2::CENTER_CENTER,
                weather.name(),
                14.,
                PAPER,
            );
        }
    }
}
