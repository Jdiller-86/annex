use super::*;
use crate::road::interchange::Design;

pub(super) fn description(design: Design) -> &'static str {
    match design {
        Design::Diamond => {
            "A raised highway with four ramps. Click a straight road or an overpass, or drag to rotate on open land."
        }
        Design::Overpass => {
            "A raised highway crosses another road without a turn. Click a road or drag to rotate on open land."
        }
        Design::Ramps => {
            "Two ramps serve one side of a highway. Drag from the highway toward the side you want."
        }
    }
}

impl Game {
    pub(super) fn highway_junctions(
        &mut self,
        ui: &mut Ui,
        w: f32,
        y: f32,
        selected: Option<Design>,
    ) {
        let x = (w - 500.) * 0.5;
        self.card(ui, rect(x, y, 500., 48.));
        label(ui.painter(), x + 16., y + 24., "Junctions", 14., PAPER);
        let key = rect(x + 83., y + 13., 21., 22.);
        ui.painter()
            .rect_stroke(key, 0, Stroke::new(1., LINE), StrokeKind::Inside);
        text(
            ui.painter(),
            key.center(),
            Align2::CENTER_CENTER,
            "I",
            13.,
            SOFT,
        );
        well(ui.painter(), rect(x + 112., y + 5., 384., 38.));
        for (i, design) in [Design::Diamond, Design::Overpass, Design::Ramps]
            .into_iter()
            .enumerate()
        {
            let r = rect(x + 115. + i as f32 * 127., y + 7., 124., 34.);
            let response = ui.interact(r, ui.scope_id().with(("junction", i)), Sense::click());
            let active = selected == Some(design);
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::Role::Button,
                    ui.is_enabled(),
                    active,
                    design.name(),
                )
            });
            let (fill, fg) = if active {
                (GOLD, INK)
            } else if response.hovered() {
                (HOVER, PAPER)
            } else {
                (FACE, PAPER)
            };
            let p = ui.painter();
            plate(p, r, fill, active);
            show_focus(p, r, &response);
            let c = r.left_center() + vec2(23., 0.);
            let stroke = Stroke::new(1.45, fg);
            let start = c - vec2(13., 0.);
            let end = c + vec2(13., 0.);
            p.line_segment([start, end], stroke);
            for s in [-1., 1.] {
                if design == Design::Ramps && s < 0. {
                    continue;
                }
                let side = c + vec2(0., s * 7.);
                if design != Design::Overpass {
                    p.line_segment([start, side], stroke);
                    p.line_segment([side, end], stroke);
                }
                let near = if design == Design::Ramps { 7. } else { 3. };
                p.line_segment([c + vec2(0., s * near), c + vec2(0., s * 11.)], stroke);
            }
            label(p, r.left() + 45., r.center().y, design.name(), 14., fg);
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(description(design))
                .clicked()
            {
                self.tools.choose(Tool::Junction(design));
            }
        }
    }
}
