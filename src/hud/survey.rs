//! An in-game relief survey for picking sites and moving between districts.
use super::*;
use crate::land::{GRID, HALF, Land, SIZE, Terrain, Watershed};
use crate::play::Start;
use egui::{TextureHandle, TextureOptions};
use glam::{Vec2, Vec3, vec3};

pub struct Survey {
    pub expanded: bool,
    site_map: bool,
    cards: Option<TextureHandle>,
    photo: Option<(Start, TextureHandle)>,
    map: Option<(u32, Terrain, TextureHandle)>,
}

fn still(ui: &Ui, name: &str, data: &[u8]) -> TextureHandle {
    let mut reader = png::Decoder::new(std::io::Cursor::new(data))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut pixels).unwrap();
    let size = [frame.width as usize, frame.height as usize];
    let image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
    ui.ctx().load_texture(name, image, TextureOptions::LINEAR)
}

impl Survey {
    pub fn new(expanded: bool) -> Self {
        Self {
            expanded,
            site_map: false,
            cards: None,
            photo: None,
            map: None,
        }
    }
    /// Decode on the first rendered frame. A mayor's first road or map click
    /// shouldn't pay for decoding the entire catalogue or building relief.
    pub(crate) fn prepare(&mut self, ui: &Ui, land: &Land) {
        if self.cards.is_none() {
            self.cards(ui);
        }
        if self.map.is_none() {
            self.texture(ui, land, land.seed, land.terrain);
        }
    }

    /// Pictures for the build menus, taken in the game itself.
    pub(super) fn cards(&mut self, ui: &Ui) -> egui::TextureId {
        self.cards
            .get_or_insert_with(|| still(ui, "Build cards", include_bytes!("samples/cards.png")))
            .id()
    }
    // These small stills come directly from Annex's --clean --capture.
    // Decode at selection time, never build a whole city just to preview it.
    fn city_view(&mut self, ui: &Ui, start: Start) -> egui::TextureId {
        if let Some((s, ref image)) = self.photo
            && s == start
        {
            return image.id();
        }
        let data: &[u8] = match start {
            Start::Empty => unreachable!(),
            Start::Town => include_bytes!("samples/town.png"),
            Start::City => include_bytes!("samples/city.png"),
            Start::Alder => include_bytes!("samples/alder.png"),
            Start::Valley => include_bytes!("samples/valley.png"),
            Start::Metropolis => include_bytes!("samples/metropolis.png"),
            Start::Crossroads => include_bytes!("samples/crossroads.png"),
        };
        let handle = still(ui, "City view", data);
        let id = handle.id();
        self.photo = Some((start, handle));
        id
    }

    fn texture(&mut self, ui: &Ui, land: &Land, seed: u32, terrain: Terrain) -> egui::TextureId {
        if let Some((s, t, ref handle)) = self.map
            && (seed, terrain) == (s, t)
        {
            return handle.id();
        }
        let image = relief(land, seed, terrain);
        let next = ui
            .ctx()
            .load_texture("Watershed", image, TextureOptions::LINEAR);
        let id = next.id();
        self.map = Some((seed, terrain, next));
        id
    }
}
fn relief(land: &Land, seed: u32, terrain: Terrain) -> egui::ColorImage {
    const N: usize = 320;
    // An active map has every relief texel available in its height lattice.
    // Only an unbuilt draft needs to evaluate the watershed.
    const STRIDE: usize = (GRID - 1) / N;
    const {
        assert!((GRID - 1) == N * STRIDE && STRIDE.is_multiple_of(2));
    }
    let source =
        (seed != land.seed || terrain != land.terrain).then(|| Watershed::new(seed, terrain));
    let step = SIZE / (N as f32);
    let mut heights = vec![[0., 0.]; N * N];
    for (i, h) in heights.iter_mut().enumerate() {
        let (x, z) = (i % N, i / N);
        let [y, _, _, moisture] = if let Some(other) = &source {
            let p = (Vec2::new(x as f32, z as f32) + 0.5) * step - HALF;
            other.sample(p)
        } else {
            land.samples[(z * STRIDE + STRIDE / 2) * GRID + x * STRIDE + STRIDE / 2]
        };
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
    well(p, r.expand(3.));
    p.image(id, r, rect(0., 0., 1., 1.), Color::WHITE);
}
fn compass(p: &Painter, center: Pos2, yaw: f32) {
    let n = vec2(yaw.sin(), -yaw.cos());
    let right = vec2(n.y, -n.x);
    for (scale, color) in [(1., GOLD), (-0.79, SOFT)] {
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
        if !self.survey.expanded {
            return;
        }
        let p = ui.painter().clone();
        let frame = Rect::from_min_size(pos2(0., h - dock::DOCK - dock::MAP.y), dock::MAP);
        self.card(ui, frame);
        let y = frame.top() + 5.;
        well(&p, rect(6., y, dock::MAP.x - 12., 31.));
        let dial = rect(8., y, 34., 31.);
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
        label(&p, 49., y + 10., metres, 12., PAPER);
        let x = 49. + size / m_per_point;
        line(&p, pos2(49., y + 24.), pos2(x, y + 24.), SOFT);
        for a in [49., x] {
            line(&p, pos2(a, y + 19.), pos2(a, y + 24.), SOFT);
        }
        if button(ui, rect(157., y + 2., 29., 27.), "×", false, GOLD) {
            self.survey.expanded = false;
        }
        let r = rect(12., y + 38., 172., 172.);
        let id = self
            .survey
            .texture(ui, &self.land, self.land.seed, self.land.terrain);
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
        let view = self.view([screen.x as u32, screen.y as u32]);
        let mut corners = Vec::with_capacity(4);
        for uv in [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y] {
            let ray = view.ray(uv);
            let t = ((view.eye.y - view.target.y) / (-ray.y).max(0.001)).min(view.far * 0.66);
            corners.push(to_map((view.eye + ray * t).xz()));
        }
        crop.add(egui::Shape::convex_polygon(
            corners,
            Color::from_white_alpha(37),
            Stroke::new(1.25, PAPER),
        ));
        let heading = vec2(-self.camera.yaw.sin(), -self.camera.yaw.cos());
        crop.line_segment([at, at + heading * 10.], Stroke::new(2., GOOD));
        crop.circle_filled(at, 4.6, INK);
        crop.circle_filled(at, 2.9, GOOD);
        self.trade_minimap(&p, r, to_map);
        crop.rect_filled(
            rect(r.right() - 21., r.top() + 4., 17., 18.),
            0,
            Color::from_black_alpha(150),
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
        veil(&p, screen);
        let card = Rect::from_center_size(screen.center(), vec2(708., 441.));
        panel(&p, card);
        let left = card.left() + 24.;
        let y = card.top() + 21.;
        let x = left + 337.;
        title_bar(&p, card, y + 35.);
        label(&p, left, y + 9., "New city", 22., PAPER);
        let draft = self.slots.draft.as_mut().unwrap();
        if draft.start == Start::Empty {
            for (dx, name, career, hint) in [
                (
                    0.,
                    "Career",
                    true,
                    "Earn grants and unlock tools as the city grows.",
                ),
                (164., "Sandbox", false, "Every tool is open from the start."),
            ] {
                if button_response(
                    ui,
                    rect(x + dx, y - 6., 156., 32.),
                    name,
                    draft.career == career,
                    GOLD,
                )
                .on_hover_text(hint)
                .clicked()
                {
                    draft.career = career;
                }
            }
        }
        if button(
            ui,
            rect(x, y + 45., 156., 30.),
            "Empty map",
            draft.start == Start::Empty,
            GOLD,
        ) {
            draft.start = Start::Empty;
        }
        if button(
            ui,
            rect(x + 164., y + 45., 156., 30.),
            "Sample cities",
            draft.start != Start::Empty,
            GOLD,
        ) && draft.start == Start::Empty
        {
            draft.start = Start::Town;
        }
        well(&p, rect(x - 8., y + 357., 336., 53.));
        if draft.start == Start::Empty {
            let on = draft.tutorial;
            let name = if on { "Tutorial: on" } else { "Tutorial: off" };
            let r = rect(left, y + 377., 311., 33.);
            if button_response(ui, r, name, on, GOLD)
                .on_hover_text("Ten short lessons while you build your first city.\nYou can leave them at any time.")
                .clicked()
            {
                draft.tutorial = !on;
            }
            well(&p, rect(x - 8., y + 78., 336., 144.));
            well(&p, rect(x - 8., y + 234., 336., 72.));
            for (i, t) in Terrain::ALL.into_iter().enumerate() {
                let r = rect(
                    x + 164. * (i % 2) as f32,
                    y + 81. + (i / 2) as f32 * 41.,
                    156.,
                    35.,
                );
                if button(ui, r, t.name(), draft.terrain == t, GOLD) {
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
                GOLD,
            ) {
                draft.randomize(self.land.seed);
            }
            let mode = if draft.career {
                "Grow through nine ranks. Tools open as you go."
            } else {
                "Every tool is open. No ranks or grants."
            };
            label(&p, x, y + 317., mode, 13.5, SOFT);
        } else {
            well(&p, rect(x - 8., y + 78., 336., 191.));
            for (n, (start, title)) in [
                (Start::Town, "River town     ·     800+ residents"),
                (Start::City, "Twin banks     ·     110,000+ residents"),
                (Start::Valley, "Valley towns     ·     145,000+ residents"),
                (Start::Metropolis, "Metropolis     ·     340,000+ residents"),
                (Start::Alder, "Alder Bend     ·     60,000+ residents"),
                (Start::Crossroads, "Crossroads     ·     125,000+ residents"),
            ]
            .into_iter()
            .enumerate()
            {
                if button(
                    ui,
                    rect(x, y + 83. + n as f32 * 31., 320., 28.),
                    title,
                    draft.start == start,
                    GOLD,
                ) {
                    draft.start = start;
                }
            }
            let (goal, advice) = match draft.start {
                Start::Crossroads => (
                    "Clear the queue on the Market Line.",
                    "Press T to change metro departures.",
                ),
                Start::Alder => (
                    "Ease congestion on the Crescent.",
                    "Press P to see local plans and costs.",
                ),
                Start::Town => (
                    "Balance the town budget.",
                    "Bring in jobs and let housing grow.",
                ),
                Start::City => (
                    "Fix the power shortage.",
                    "Open Traffic to find the busiest road.",
                ),
                Start::Valley => (
                    "Connect the outlying towns by transit.",
                    "Press M to survey all ten towns.",
                ),
                _ => (
                    "Keep the city moving.",
                    "Follow congestion alerts to busy streets.",
                ),
            };
            label(&p, x, y + 281., goal, 15., PAPER);
            label(&p, x, y + 299., advice, 13.5, SOFT);
            label(
                &p,
                x,
                y + 316.,
                "Opens paused. Press Space to play.",
                14.,
                GOOD,
            );
        }
        let map = draft.map();
        if let Some((s, terrain)) = map {
            let photo = draft.start != Start::Empty && !self.survey.site_map;
            let id = if photo {
                self.survey.city_view(ui, draft.start)
            } else {
                self.survey.texture(ui, &self.land, s, terrain)
            };
            let preview = rect(left, y + 57., 311., 311.);
            map_frame(&p, id, preview);
            if draft.start == Start::Empty {
                let center = preview.center();
                p.circle_stroke(center, 6., Stroke::new(1.6, PAPER));
                p.circle_filled(center, 2., INK);
            } else if !photo {
                let scale = preview.width() / SIZE;
                let at = |x: f32, z: f32| preview.center() + vec2(x, z) * scale;
                let size = vec2(640., 576.) * scale;
                let tint = Color::from_rgba_unmultiplied(56, 245, 186, 171);
                let count = match draft.start {
                    Start::Alder | Start::Crossroads => 0,
                    Start::Town => 1,
                    Start::City | Start::Valley => 12,
                    _ => 20,
                };
                if matches!(draft.start, Start::Alder | Start::Crossroads) {
                    for [west, north, east, south] in [
                        [-1088., -1376., -320., -352.],
                        [-320., -928., 640., -352.],
                        [640., -1050., 1096., -304.],
                        [0., -352., 610., 234.],
                        [-584., 117., 332., 834.],
                        [1468., -1112., 2090., -96.],
                        [858., 135., 2048., 832.],
                    ] {
                        p.rect_filled(
                            Rect::from_min_max(at(west, north), at(east, south)),
                            0,
                            tint,
                        );
                    }
                    line(&p, at(756., -640.), at(1696., -640.), PAPER);
                    line(&p, at(0., 832.), at(1216., 832.), PAPER);
                    p.rect_filled(
                        Rect::from_min_max(at(-1192., 1090.), at(20., 2040.)),
                        0,
                        AMBER,
                    );
                }
                if draft.start == Start::Crossroads {
                    let map = |v: Vec2| at(v.x, v.y);
                    for [west, north, east, south] in [
                        [-2512., -640., -2000., 832.],
                        [-1610., -1600., -1152., -720.],
                        [-1552., -560., -896., 800.],
                    ] {
                        p.rect_filled(
                            Rect::from_min_max(at(west, north), at(east, south)),
                            0,
                            tint,
                        );
                    }
                    for &[a, b] in crate::play::crossroads::highway() {
                        line(&p, map(a), map(b), PAPER);
                    }
                    for gate in [at(922., -HALF), at(-HALF, 3936.)] {
                        p.circle_filled(gate, 3.5, GOOD);
                        p.circle_stroke(gate, 4., Stroke::new(1.4, INK));
                    }
                }
                if draft.start == Start::Valley {
                    use crate::play::valley::{LINKS, OUTPOSTS, TOWNS};
                    let map = |v: Vec2| at(v.x, v.y);
                    for &(a, i, c) in LINKS {
                        let b = TOWNS[i].0;
                        for j in 0..10 {
                            let point = |t: f32| map(a.lerp(c, t).lerp(c.lerp(b, t), t));
                            line(
                                &p,
                                point(j as f32 * 0.1),
                                point((j + 1) as f32 * 0.1),
                                PAPER,
                            );
                        }
                    }
                    for route in OUTPOSTS {
                        for ends in route.windows(2) {
                            line(&p, map(ends[0]), map(ends[1]), PAPER);
                        }
                    }
                    for (pos, dir) in TOWNS {
                        p.circle_filled(map(pos + Vec2::from_angle(dir) * 226.), 8., tint);
                    }
                    p.rect_filled(
                        Rect::from_min_max(at(-1728., 1964.), at(-442., 3012.)),
                        0,
                        AMBER,
                    );
                }
                for &(dx, dz) in crate::play::DISTRICTS.iter().take(count) {
                    let r = Rect::from_min_size(
                        at((dx * 640) as f32, (dz * 576) as f32),
                        size - vec2(1., 1.),
                    );
                    p.rect_filled(r, 0, tint);
                }
                if count > 1 {
                    line(&p, at(0., 0.), at(1664., 0.), PAPER);
                    p.rect_filled(Rect::from_min_size(at(1664., 0.), size), 0, tint);
                    p.rect_filled(Rect::from_min_size(at(1664., 680.), size * 0.94), 0, AMBER);
                }
            }
            label(
                &p,
                x,
                y + 339.,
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
        if draft.start != Start::Empty {
            if button(
                ui,
                rect(left, y + 376., 151., 28.),
                "City view",
                !self.survey.site_map,
                GOLD,
            ) {
                self.survey.site_map = false;
            }
            if button_response(
                ui,
                rect(left + 159., y + 376., 152., 28.),
                "Region map",
                self.survey.site_map,
                GOLD,
            )
            .on_hover_text("North up. Built land in mint, farms in gold.")
            .clicked()
            {
                self.survey.site_map = true;
            }
        }
        if button(ui, rect(x, y + 365., 122., 37.), "Cancel", false, GOLD) {
            self.cancel_draft();
            return;
        }
        if button(
            ui,
            rect(x + 132., y + 365., 188., 37.),
            "Start new city",
            map.is_some(),
            GOLD,
        ) && map.is_some()
        {
            self.new_map();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_relief_reuses_the_same_samples_as_the_seed_preview() {
        let land = Land::generate_as(84749, Terrain::Highlands);
        let active = relief(&land, land.seed, land.terrain);
        let draft = relief(&Land::generate(1234), land.seed, land.terrain);
        assert!(active.pixels() == draft.pixels());
    }
}
