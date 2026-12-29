use super::*;

impl Game {
    pub(super) fn angle_guides(&self, ui: &Ui) {
        if self.tools.blocks_world(self.cursor) || self.tools.pane == Pane::Districts {
            return;
        }
        let p = ui.painter();
        let scale = self.tools.pixels;
        let to_pixel = |at| {
            let v = self.pixel(at, self.window) / scale;
            pos2(v.x, v.y)
        };
        let mut prev = None;
        for mark in self.road_angles().into_iter().flatten() {
            let origin = to_pixel(mark.at);
            if !origin.is_finite() || !ui.max_rect().contains(origin) {
                continue;
            }
            let radius = (self.camera.distance * 0.052).clamp(6., 240.);
            let at = |f: f32, r: f32| {
                to_pixel(
                    mark.at + mark.base.rotate(glam::Vec2::from_angle(mark.sweep * f)) * r * radius,
                )
            };
            let angle = mark.degrees();
            let label_text = if mark.bearing {
                format!("{}° from N", angle.round() as u32 % 360)
            } else {
                format!("{angle:.0}°")
            };
            let square = !mark.bearing && (angle - 90.).abs() < 0.05;
            let color = if square { GOOD } else { GOLD };
            let mut center = at(0.5, 1.6);
            if center.distance(origin) < 44. {
                center = origin + (center - origin).normalized() * 44.;
            }
            if !center.is_finite() {
                continue;
            }
            let size = vec2(if mark.bearing { 88. } else { 49. }, 24.);
            let r = Rect::from_center_size(center, size);
            if self.tools.blocks.iter().any(|b| b.intersects(r))
                || prev.is_some_and(|other| r.intersects(other))
            {
                continue;
            }
            prev = Some(r);
            let segment = |a: Pos2, b: Pos2| {
                p.line_segment([a, b], Stroke::new(4., Color::from_black_alpha(144)));
                p.line_segment([a, b], Stroke::new(1.8, color));
            };
            segment(origin, at(0., 1.18));
            segment(origin, at(1., 1.18));
            for i in 0..20 {
                segment(at(i as f32 / 20., 1.), at((i + 1) as f32 / 20., 1.));
            }
            if square {
                let corner = at(0.5, 0.52);
                segment(at(0., 0.37), corner);
                segment(corner, at(1., 0.37));
            }
            p.rect_filled(r, 4, INK);
            p.rect_stroke(r, 4, Stroke::new(1., color), StrokeKind::Inside);
            text(p, center, Align2::CENTER_CENTER, label_text, 14., color);
        }
    }
}
