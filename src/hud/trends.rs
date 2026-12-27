//! Monthly results only. The separate Budget page owns the live forecast.
use super::*;
use crate::{
    climate::{Calendar, MONTHS, month},
    simulation::monthly::Month,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Metric {
    Population,
    Jobs,
    #[default]
    Balance,
    Congestion,
}

impl Metric {
    fn value(self, m: &Month) -> i64 {
        match self {
            Self::Population => m.residents.into(),
            Self::Jobs => m.jobs.into(),
            Self::Balance => m.net(),
            Self::Congestion => m.congested.into(),
        }
    }

    fn format(self, v: i64) -> String {
        if self == Self::Balance {
            if v.unsigned_abs() >= 100_000_000 {
                return format!("{}M", money(v / 1_000_000));
            }
            money(v)
        } else {
            number(v.unsigned_abs() as u32)
        }
    }

    fn ink(self, v: i64) -> Color {
        match self {
            Self::Balance if v < 0 => RED,
            Self::Jobs => Color::from_rgb(127, 199, 255),
            Self::Congestion => AMBER,
            _ => MINT,
        }
    }
}

#[derive(Default)]
pub(crate) struct Chart {
    metric: Metric,
    // Calendar index, so the selected month stays put as new months close.
    pub(crate) selected: Option<u64>,
}

fn date(index: u64) -> String {
    let year = Calendar { index, phase: 0. }.year();
    format!("{}    Y{year}", &MONTHS[month(index)][..3])
}

impl Game {
    pub(super) fn trends(&mut self, ui: &mut Ui, x: f32, y: f32) {
        let p = ui.painter().clone();
        if button(ui, rect(x + 163., y + 10., 74., 30.), "Budget", false, MINT) {
            self.toggle_pane(Pane::Budget);
            return;
        }
        let months = &self.city.months;
        if months.is_empty() {
            let open = self.calendar();
            label(&p, x + 18., y + 77., "Awaiting month end", 18., PAPER);
            label(
                &p,
                x + 18.,
                y + 108.,
                "Closed months will appear here.",
                14.,
                SOFT,
            );
            label(
                &p,
                x + 18.,
                y + 130.,
                "Check Budget for live estimates.",
                14.,
                SOFT,
            );
            let progress = rect(x + 18., y + 173., 254., 6.);
            p.rect_filled(progress, 3, LINE);
            p.rect_filled(
                rect(
                    progress.left(),
                    progress.top(),
                    progress.width() * open.phase,
                    6.,
                ),
                3,
                MINT,
            );
            label(&p, x + 18., y + 203., date(open.index), 14., PAPER);
            text(
                &p,
                pos2(x + 270., y + 203.),
                Align2::RIGHT_CENTER,
                if self.speed == 0 {
                    "Paused".into()
                } else {
                    percent(open.phase)
                },
                14.,
                MINT,
            );
            return;
        }

        let first = self.calendar().index - months.len() as u64;
        let chart = &mut self.tools.chart;
        let last = months.len() - 1;
        chart.selected = chart
            .selected
            .filter(|id| (first..=first + last as u64).contains(id));
        let mut index = chart.selected.map_or(last, |id| (id - first) as usize);
        let left = x + 16.;
        for (i, (metric, name, hint)) in [
            (
                Metric::Population,
                "Residents",
                "People living in the city at month end.",
            ),
            (Metric::Jobs, "Jobs", "Filled jobs, including farm jobs."),
            (
                Metric::Balance,
                "Balance",
                "Monthly receipts minus operating costs. Construction is separate.",
            ),
            (
                Metric::Congestion,
                "Congestion",
                "Road segments above their peak capacity.",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(
                left + (i % 2) as f32 * 132.,
                y + 48. + (i / 2) as f32 * 34.,
                126.,
                29.,
            );
            if button_response(ui, r, name, chart.metric == metric, metric.ink(0))
                .on_hover_text(hint)
                .clicked()
            {
                chart.metric = metric;
            }
        }
        let metric = chart.metric;
        let plot = rect(left + 54., y + 164., 204., 100.);
        let hit = ui.interact(
            plot,
            ui.scope_id().with("month-plot"),
            Sense::click_and_drag(),
        );
        let pitch = plot.width() / months.len() as f32;
        let selected = if hit.dragged() || hit.clicked() {
            hit.interact_pointer_pos()
        } else {
            hit.hover_pos()
        }
        .map(|p| (((p.x - plot.left()) / pitch) as usize).min(last));
        if let Some(i) = selected {
            index = i;
            if hit.clicked() || hit.dragged() {
                chart.selected = Some(first + index as u64);
            }
        }
        hit.on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(format!(
                "{}   to   {}\nClick a month to keep it selected.",
                date(first),
                date(first + last as u64)
            ));

        let at = y + 274.;
        let arrow = |ui: &mut Ui, x: f32, title: &str, on: bool| {
            let r = rect(x, at, 32., 30.);
            if on {
                button(ui, r, title, false, MINT)
            } else {
                text(&p, r.center(), Align2::CENTER_CENTER, title, 17., LINE);
                false
            }
        };
        if arrow(ui, left, "‹", index > 0) {
            index -= 1;
            chart.selected = Some(first + index as u64);
        }
        if arrow(ui, left + 142., "›", index < last) {
            index += 1;
            chart.selected = Some(first + index as u64);
        }
        if button(
            ui,
            rect(left + 181., at, 77., 30.),
            "Latest",
            chart.selected.is_none() && index == last,
            MINT,
        ) {
            index = last;
            chart.selected = None;
        }
        text(
            &p,
            pos2(left + 87., at + 15.),
            Align2::CENTER_CENTER,
            date(first + index as u64),
            14.,
            PAPER,
        );

        let record = &months[index];
        let value = metric.value(record);
        label(
            &p,
            left,
            y + 135.,
            metric.format(value),
            20.,
            metric.ink(value),
        );
        let delta = if index > 0 {
            let diff = value - metric.value(&months[index - 1]);
            let sign = if diff < 0 { "−" } else { "+" };
            format!("{sign}{}  / mo", metric.format(diff.abs()))
        } else {
            "First record".into()
        };
        text(
            &p,
            pos2(plot.right(), y + 135.),
            Align2::RIGHT_CENTER,
            delta,
            13.,
            SOFT,
        );
        plot_series(&p, plot, months, metric, index);
        let row = |dy, title: &str, value: String, ink| {
            label(&p, left, y + dy, title, 13., SOFT);
            text(
                &p,
                pos2(plot.right(), y + dy),
                Align2::RIGHT_CENTER,
                value,
                13.5,
                ink,
            );
        };
        row(
            324.,
            "Revenue",
            Metric::Balance.format(record.revenue),
            MINT,
        );
        row(
            345.,
            "Operating costs",
            Metric::Balance.format(-record.costs),
            PAPER,
        );
        row(366., "Peak riders on lines", number(record.riders), PAPER);
        line(&p, pos2(left, y + 381.), pos2(plot.right(), y + 381.), LINE);
        label(&p, left, y + 402., "Tax", 13., SOFT);
        label(&p, left, y + 423., "Demand", 13., SOFT);
        for (i, zone) in ZONES[..3].iter().enumerate() {
            let at = left + 94. + i as f32 * 66.;
            let c = zone_color(*zone);
            text(
                &p,
                pos2(at, y + 402.),
                Align2::CENTER_CENTER,
                format!("{}  {}%", ["R", "C", "I"][i], record.rates[i]),
                13.,
                c,
            );
            text(
                &p,
                pos2(at, y + 423.),
                Align2::CENTER_CENTER,
                format!("{:+}%", record.demand[i]),
                13.,
                PAPER,
            );
        }
    }
}

fn plot_series(p: &Painter, r: Rect, months: &[Month], metric: Metric, index: usize) {
    let range = months.iter().map(|m| metric.value(m));
    let mut low = range.clone().min().unwrap();
    let mut high = range.max().unwrap();
    if metric == Metric::Balance {
        low = low.min(0);
        high = high.max(0);
    }
    if high == low {
        high += 1;
        low = (low - 1).max(0);
    }
    for (n, dy) in [(high, r.top() + 6.), (low, r.bottom() - 6.)] {
        let s = metric.format(n);
        let size = (81. / s.chars().count() as f32).clamp(9., 12.);
        text(
            p,
            pos2(r.left() - 5., dy),
            Align2::RIGHT_CENTER,
            s,
            size,
            SOFT,
        );
    }
    let y = |v: i64| {
        r.bottom() - 6. - ((v - low) as f64 / (high - low) as f64) as f32 * (r.height() - 12.)
    };
    let pitch = r.width() / months.len() as f32;
    let x = |i: usize| r.left() + (i as f32 + 0.5) * pitch;
    p.rect_filled(r, 6, BACK);
    for i in 1..4 {
        let v = r.top() + r.height() * (i as f32 / 4.);
        line(
            p,
            pos2(r.left(), v),
            pos2(r.right(), v),
            LINE.gamma_multiply(0.67),
        );
    }
    let axis = if metric == Metric::Balance {
        y(0)
    } else {
        r.bottom() - 4.
    };
    let mut prev = None;
    for (i, m) in months.iter().enumerate() {
        let v = metric.value(m);
        let col = metric.ink(v);
        let pos = pos2(x(i), y(v));
        if metric == Metric::Balance {
            let width = (pitch * 0.73).min(20.) * 0.5;
            p.rect_filled(
                Rect::from_min_max(
                    pos2(pos.x - width, axis.min(pos.y)),
                    pos2(pos.x + width, axis.max(pos.y) + 0.75),
                ),
                1,
                if i == index {
                    col
                } else {
                    col.gamma_multiply(0.65)
                },
            );
        } else {
            if let Some(point) = prev {
                p.line_segment([point, pos], Stroke::new(2., col));
            }
            p.circle_filled(pos, 1.9, col);
            prev = Some(pos);
        }
    }
    line(p, pos2(r.left(), axis), pos2(r.right(), axis), SOFT);
    let at = pos2(x(index), y(metric.value(&months[index])));
    line(
        p,
        pos2(at.x, r.top()),
        pos2(at.x, r.bottom()),
        PAPER.gamma_multiply(0.67),
    );
    p.circle_filled(at, 4.2, INK);
    p.circle_filled(at, 2.8, PAPER);
}
