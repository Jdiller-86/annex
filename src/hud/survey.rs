//! An in-game relief survey for picking sites and moving between districts.
use super::*;
use crate::land::{HALF, SIZE, Terrain, Watershed};
use egui::{TextureHandle, TextureOptions};
use glam::{Vec2, Vec3, vec3};

pub struct Survey {
    pub expanded: bool,
    map: Option<(u32, Terrain, TextureHandle)>,
}

impl Survey {
    pub fn new(expanded: bool) -> Self {
        Self {
            expanded,
            map: None,
        }
    }
    fn texture(&mut self, ui: &Ui, seed: u32, terrain: Terrain) -> egui::TextureId {
        if let Some((s, t, ref handle)) = self.map
            && (seed, terrain) == (s, t)
        {
            return handle.id();
        }
        let image = relief(seed, terrain);
        let next = ui
            .ctx()
            .load_texture("Watershed", image, TextureOptions::LINEAR);
        let id = next.id();
        self.map = Some((seed, terrain, next));
        id
    }
}
fn relief(seed: u32, terrain: Terrain) -> egui::ColorImage {
    const N: usize = 320;
    let source = Watershed::new(seed, terrain);
    let step = SIZE / (N as f32);
    let mut heights = vec![[0., 0.]; N * N];
    for (i, h) in heights.iter_mut().enumerate() {
        let p = (Vec2::new((i % N) as f32, (i / N) as f32) + 0.5) * step - HALF;
        let [y, _, _, moisture] = source.sample(p);
        *h = [y, moisture];
    }
    let mut pixels = Vec::with_capacity(N * N);
    for (i, &[h, wet]) in heights.iter().enumerate() {
        let west = heights[i - usize::from(!i.is_multiple_of(N))][0];
        let north = heights[i.saturating_sub(N)][0];
        let shade = (0.99 + 0.66 * (2. * h - west - north) / step).clamp(0.53, 1.40);
        let water = vec3(30., 67., 94.).lerp(vec3(75., 159., 177.), (1. + h / 13.).clamp(0., 1.));
        let meadow = vec3(194., 173., 113.).lerp(vec3(69., 126., 98.), wet);
        let rock =
            vec3(126., 113., 101.).lerp(vec3(238., 235., 218.), ((h - 235.) / 348.).clamp(0., 1.));
        let slope = meadow.lerp(rock, ((h - 41.) / 188.).clamp(0., 1.));
        let shore = vec3(223., 213., 165.).lerp(slope, (h / 3.8).clamp(0., 1.));
        let rgb = if h <= 0. { water } else { shore * shade };
        let [r, g, b] = rgb
            .clamp(Vec3::ZERO, Vec3::splat(255.))
            .to_array()
            .map(|x| x as u8);
        pixels.push(Color::from_rgb(r, g, b));
    }
    egui::ColorImage::new([N, N], pixels)
}

fn map_frame(p: &Painter, id: egui::TextureId, r: Rect) {
    p.image(id, r, rect(0., 0., 1., 1.), Color::WHITE);
    p.rect_stroke(r, 0, Stroke::new(1., LINE), StrokeKind::Outside);
}
fn compass(p: &Painter, center: Pos2, yaw: f32) {
    let n = vec2(yaw.sin(), -yaw.cos());
    let right = vec2(n.y, -n.x);
    for (scale, color) in [(1., MINT), (-0.79, SOFT)] {
        let vertices = vec![
            center + n * (scale * 13.),
            center + right * 4.1,
            center - right * 4.1,
        ];
        p.add(egui::Shape::convex_polygon(vertices, color, Stroke::NONE));
    }
}
impl Game {
    pub(super) fn mini_map(&mut self, ui: &mut Ui, h: f32) {
        let p = ui.painter().clone();
        let y = h - 56.;
        let active = self.survey.expanded;
        let height = if active { 219. } else { 40. };
        self.card(ui, rect(16., h - 16. - height, 192., height));
        let dial = rect(20., y + 4., 38., 32.);
        if ui
            .interact(dial, ui.scope_id().with("north"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Face north")
            .clicked()
        {
            self.goal.yaw = 0.;
        }
        compass(&p, dial.center(), self.camera.yaw);
        // Scale at the camera target, measured in egui points.
        let m_per_point = 2. * self.camera.distance * (24.5f32.to_radians()).tan() / h;
        let size = [
            0.25, 0.5, 1., 2., 5., 10., 20., 50., 100., 200., 500., 1000., 2000.,
        ]
        .into_iter()
        .rev()
        .find(|m| m / m_per_point < 64.)
        .unwrap_or(0.1);
        let metres = if size >= 1000. {
            format!("{} km", size / 1000.)
        } else if size < 1. {
            format!("{} cm", size * 100.)
        } else {
            format!("{size} m")
        };
        label(&p, 61., y + 14., metres, 12., PAPER);
        let x = 61. + size / m_per_point;
        line(&p, pos2(61., y + 27.), pos2(x, y + 27.), SOFT);
        for a in [61., x] {
            line(&p, pos2(a, y + 22.), pos2(a, y + 27.), SOFT);
        }
        if button(
            ui,
            rect(129., y + 5., 73., 30.),
            if active { "Hide   L" } else { "Map   L" },
            active,
            MINT,
        ) {
            self.survey.expanded = !active;
        }
        if !active {
            return;
        }
        let r = rect(26., y - 171., 172., 172.);
        let id = self.survey.texture(ui, self.land.seed, self.land.terrain);
        map_frame(&p, id, r);
        let pixels = r.width() / SIZE;
        let to_map = |v: Vec2| r.center() + vec2(v.x, v.y) * pixels;
        let crop = p.with_clip_rect(r);
        for &edge in &self.city.roads.edges {
            let [a, b] = self.city.roads.ends(edge);
            let (width, color) = match edge.kind {
                RoadKind::Street => (0.64, Color::from_white_alpha(149)),
                RoadKind::Avenue => (1.09, PAPER),
                RoadKind::Highway => (1.55, AMBER),
            };
            crop.line_segment([to_map(a), to_map(b)], Stroke::new(width, color));
        }
        let at = to_map(self.camera.focus);
        // Intersect the projected frame with a plane through the focus.
        // Near the horizon cap the frustum at the far end of the region.
        use glam::Vec3Swizzles;
        let screen = ui.max_rect().size();
        let view = self
            .camera
            .view(&self.land, [screen.x as u32, screen.y as u32]);
        let mut corners = Vec::with_capacity(4);
        for uv in [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y] {
            let ray = view.ray(uv);
            let t = ((view.eye.y - view.target.y) / (-ray.y).max(0.001)).min(24000.);
            corners.push(to_map((view.eye + ray * t).xz()));
        }
        crop.add(egui::Shape::convex_polygon(
            corners,
            Color::from_white_alpha(37),
            Stroke::new(1.25, PAPER),
        ));
        let heading = vec2(-self.camera.yaw.sin(), -self.camera.yaw.cos());
        crop.line_segment([at, at + heading * 10.], Stroke::new(2., MINT));
        crop.circle_filled(at, 4.6, INK);
        crop.circle_filled(at, 2.9, MINT);
        crop.rect_filled(
            rect(r.right() - 21., r.top() + 4., 17., 18.),
            4,
            Color::from_black_alpha(127),
        );
        label(&crop, r.right() - 17., r.top() + 13., "N", 12., PAPER);
        let response = ui
            .interact(r, ui.scope_id().with("minimap"), Sense::click_and_drag())
            .on_hover_cursor(egui::CursorIcon::Crosshair);
        if (response.clicked() || response.dragged())
            && let Some(point) = response.interact_pointer_pos()
        {
            let local = (point - r.center()) / pixels;
            self.goal.focus = Vec2::new(local.x, local.y);
            if response.double_clicked() {
                self.goal.distance = 850.;
                self.goal.pitch = 0.89;
            }
            self.goal.clamp();
        }
    }
    pub(super) fn map_setup(&mut self, ui: &mut Ui, screen: Rect) {
        self.tools.blocks.push(screen);
        let p = ui.painter().clone();
        p.rect_filled(screen, 0, Color::from_rgba_unmultiplied(4, 15, 27, 163));
        let card = Rect::from_center_size(screen.center(), vec2(708., 441.));
        panel(&p, card);
        let left = card.left() + 24.;
        let y = card.top() + 21.;
        let x = left + 337.;
        label(&p, left, y + 11., "New city", 22., PAPER);
        text(
            &p,
            pos2(card.right() - 23., y + 11.),
            Align2::RIGHT_CENTER,
            "10.24 × 10.24 km    /    Full access",
            14.,
            SOFT,
        );
        line(
            &p,
            pos2(left, y + 37.),
            pos2(card.right() - 24., y + 37.),
            LINE,
        );
        let draft = self.slots.draft.as_mut().unwrap();
        label(&p, x, y + 65., "LANDSCAPE", 12., SOFT);
        for (i, t) in Terrain::ALL.into_iter().enumerate() {
            let r = rect(
                x + 164. * (i % 2) as f32,
                y + 81. + (i / 2) as f32 * 41.,
                156.,
                35.,
            );
            if button(ui, r, t.name(), draft.terrain == t, MINT) {
                draft.terrain = t;
            }
        }
        let [a, b] = draft.terrain.description();
        label(&p, x, y + 187., a, 15., PAPER);
        label(&p, x, y + 208., b, 15., PAPER);
        label(&p, x, y + 249., "MAP SEED", 12., SOFT);
        let edit = egui::TextEdit::singleline(&mut draft.seed)
            .char_limit(10)
            .font(egui::FontId::monospace(16.))
            .text_color(PAPER)
            .hint_text("0 – 4294967295")
            .align(Align2::LEFT_CENTER);
        ui.put(rect(x, y + 263., 199., 35.), edit);
        if button(
            ui,
            rect(x + 211., y + 263., 109., 35.),
            "Randomize",
            false,
            MINT,
        ) {
            draft.randomize(self.land.seed);
        }
        let seed = draft.seed.parse::<u32>().ok();
        if let Some(s) = seed {
            let id = self.survey.texture(ui, s, draft.terrain);
            map_frame(&p, id, rect(left, y + 57., 311., 311.));
            let center = pos2(left + 155.5, y + 212.5);
            p.circle_stroke(center, 6., Stroke::new(1.6, PAPER));
            p.circle_filled(center, 2., INK);
            label(
                &p,
                x,
                y + 329.,
                "Starting over discards unsaved changes.",
                14.,
                AMBER,
            );
        } else {
            label(
                &p,
                left,
                y + 204.,
                "Enter a number from 0 to 4294967295.",
                14.,
                RED,
            );
        }
        label(&p, left, y + 389., "Preview    ·    North up", 13., SOFT);
        if button(ui, rect(x, y + 365., 122., 37.), "Cancel", false, MINT) {
            self.cancel_draft();
            return;
        }
        if button(
            ui,
            rect(x + 132., y + 365., 188., 37.),
            "Start new city",
            seed.is_some(),
            MINT,
        ) && seed.is_some()
        {
            self.new_map();
        }
    }
}
