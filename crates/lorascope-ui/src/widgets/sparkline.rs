use egui::{Color32, Pos2, Stroke, Ui, Vec2};

/// Renders a smooth glowing wave sparkline inside a given width/height box.
pub fn draw_sparkline(
    ui: &mut Ui,
    width: f32,
    height: f32,
    color: Color32,
    fill_alpha: u8,
    data: &[f32],
) {
    if data.len() < 2 {
        return;
    }

    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let painter = ui.painter();

    let min_val = data.iter().copied().fold(f32::INFINITY, f32::min);
    let max_val = data.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let range = (max_val - min_val).max(0.001);

    // Padding inside sparkline box
    let pad_y = 3.0;
    let usable_height = (rect.height() - pad_y * 2.0).max(4.0);

    let step_x = rect.width() / (data.len() - 1) as f32;
    let mut points: Vec<Pos2> = Vec::with_capacity(data.len());

    for (i, &val) in data.iter().enumerate() {
        let norm = (val - min_val) / range;
        let x = rect.left() + i as f32 * step_x;
        let y = rect.bottom() - pad_y - norm * usable_height;
        points.push(Pos2::new(x, y));
    }

    // Optional translucent fill polygon underneath the wave
    if fill_alpha > 0 && points.len() >= 2 {
        let mut fill_pts = points.clone();
        fill_pts.push(Pos2::new(rect.right(), rect.bottom()));
        fill_pts.push(Pos2::new(rect.left(), rect.bottom()));

        let fill_color =
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), fill_alpha);
        painter.add(egui::epaint::PathShape::convex_polygon(
            fill_pts,
            fill_color,
            Stroke::NONE,
        ));
    }

    // Main stroke
    for i in 0..points.len() - 1 {
        painter.line_segment([points[i], points[i + 1]], Stroke::new(1.8, color));
    }
}
