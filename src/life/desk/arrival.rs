//! Stage a household while the same 3D scene continues to render.
//! Prepared addresses enter immediately. A cold visit shows the actual
//! floor plan until both the people and their HUD portraits are present.
use super::*;
impl Life {
    pub(crate) fn stage_entry(&mut self) {
        self.arriving = self.playing() && !figure::waits();
    }
    pub(crate) fn prepare_entry(&mut self, ctx: &egui::Context) {
        if !self.arriving {
            return;
        }
        let Some((w, f)) = self.world.as_ref().and_then(|w| Some((w, w.live()?))) else {
            self.arriving = false;
            return;
        };
        let images = &mut self.desk.images;
        let mut ready = true;
        // Start every queued look, even when the first is still being made.
        // Guests can be standing in the same room on a restored save.
        for (i, p) in f.members.iter().enumerate() {
            let dress = p.outfit();
            images.move_portrait(i, p.id, &p.bio, dress);
            ready &= self.view.fit_resident(p);
            images.portrait(ctx, p.id, &p.bio, dress);
            ready &= images.portrait_ready(p.id);
        }
        for v in f
            .contacts
            .iter()
            .chain(&f.guests)
            .filter(|v| v.until > w.clock.now)
        {
            ready &= self.view.fit_resident(&v.person);
        }
        self.arriving = !ready;
        if !ready {
            ctx.request_repaint();
        }
    }
}
impl Game {
    pub(crate) fn arrival_screen(&mut self, ui: &mut Ui) {
        let Some(f) = self.life.family() else {
            return;
        };
        let screen = ui.max_rect();
        self.tools.blocks.clear();
        self.tools.blocks.push(screen);
        let address = f.address.title();
        let w = (screen.width() - 72.).clamp(280., 618.);
        let h = (screen.height() - 205.).clamp(150., 404.);
        let plan = Rect::from_center_size(screen.center() + v(0., 6.), v(w, h));
        let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("Coming home"));
        let go = ui
            .scope_builder(
                egui::UiBuilder::new().layer_id(layer).max_rect(screen),
                |ui| {
                    let p = ui.painter();
                    theme::shade(p, screen, CARD, DEEP);
                    mid(
                        p,
                        plan.translate(v(0., -h * 0.5 - 56.)),
                        address,
                        29.,
                        PAPER,
                    );
                    mid(
                        p,
                        plan.translate(v(0., -h * 0.5 - 23.)),
                        format!("Getting ready to play as {}", f.active().bio.name()),
                        16.,
                        FOAM,
                    );
                    directory::draw_plan(ui, plan, &f.house, self.life.floor());
                    let c = plan.center_bottom();
                    // Indeterminate by design. Work for people with different looks
                    // takes different amounts of time.
                    let cycle = ui.input(|i| i.time as f32 * 4.8);
                    for k in -1..=1 {
                        let glow = (cycle - k as f32 * 1.65).sin() * 0.5 + 0.5;
                        p.circle_filled(
                            c + v(k as f32 * 14., 23.),
                            3.5,
                            LINE.lerp_to_gamma(FOAM, glow),
                        );
                    }
                    button(
                        ui,
                        Rect::from_center_size(c + v(0., 59.), v(212., 38.)),
                        "Return to city   ·   Esc",
                        false,
                    )
                },
            )
            .inner;
        if go {
            self.switch_mode(false);
        }
    }
}
