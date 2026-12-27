use crate::theme::Theme;
use egui::{Align2, Color32, FontId, Pos2, Stroke, Ui, Vec2};

/// Renders a labeled mini-chart with min/max bounds and last value in monospace.
#[allow(clippy::too_many_arguments)]
pub fn draw_labeled_sparkline(
    ui: &mut Ui,
    width: f32,
    height: f32,
    color: Color32,
    data: &[f32],
    min_label: &str,
    max_label: &str,
    last_label: &str,
) {
    if data.len() < 2 {
        return;
    }
    let p = Theme::p();
    let label_h = 13.0;
    let (total_rect, _) =
        ui.allocate_exact_size(Vec2::new(width, height + label_h), egui::Sense::hover());
    let plot_rect = egui::Rect::from_min_max(
        total_rect.min,
        Pos2::new(total_rect.right(), total_rect.bottom() - label_h),
    );
    let painter = ui.painter();

    // Subtle baseline & plot bounds
    painter.line_segment(
        [plot_rect.left_bottom(), plot_rect.right_bottom()],
        Stroke::new(0.75, p.border_subtle),
    );

    let min_val = data.iter().copied().fold(f32::INFINITY, f32::min);
    let max_val = data.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let range = (max_val - min_val).max(0.001);

    let pad_y = 2.0;
    let usable_h = (plot_rect.height() - pad_y * 2.0).max(4.0);
    let step_x = plot_rect.width() / (data.len() - 1) as f32;

    let mut prev: Option<Pos2> = None;
    let mut last_pt = plot_rect.left_bottom();
    for (i, &val) in data.iter().enumerate() {
        let norm = ((val - min_val) / range).clamp(0.0, 1.0);
        let pt = Pos2::new(
            plot_rect.left() + i as f32 * step_x,
            plot_rect.bottom() - pad_y - norm * usable_h,
        );
        if let Some(p0) = prev {
            painter.line_segment([p0, pt], Stroke::new(1.75, color));
        }
        prev = Some(pt);
        last_pt = pt;
    }
    // Highlight last value dot
    painter.circle_filled(last_pt, 2.5, color);

    // Min / Max / Last monospace annotations (11.5–12px readable scale)
    let font = FontId::monospace(10.5);
    painter.text(
        Pos2::new(total_rect.left(), plot_rect.bottom() + 2.0),
        Align2::LEFT_TOP,
        format!("min {min_label} · max {max_label}"),
        font.clone(),
        p.text_muted,
    );
    painter.text(
        Pos2::new(total_rect.right(), plot_rect.bottom() + 2.0),
        Align2::RIGHT_TOP,
        last_label,
        font,
        color,
    );
}

/// Kept for non-dashboard callers (e.g. PowerView) with zero unnecessary polygon allocations.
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

    let pad_y = 2.0;
    let usable_height = (rect.height() - pad_y * 2.0).max(4.0);
    let step_x = rect.width() / (data.len() - 1) as f32;

    if fill_alpha > 0 {
        let fill_color = Theme::with_alpha(color, fill_alpha);
        let mut pts = Vec::with_capacity(data.len() + 2);
        for (i, &val) in data.iter().enumerate() {
            let norm = ((val - min_val) / range).clamp(0.0, 1.0);
            pts.push(Pos2::new(
                rect.left() + i as f32 * step_x,
                rect.bottom() - pad_y - norm * usable_height,
            ));
        }
        pts.push(Pos2::new(rect.right(), rect.bottom()));
        pts.push(Pos2::new(rect.left(), rect.bottom()));
        painter.add(egui::epaint::PathShape::convex_polygon(
            pts,
            fill_color,
            Stroke::NONE,
        ));
    }

    let mut prev: Option<Pos2> = None;
    for (i, &val) in data.iter().enumerate() {
        let norm = ((val - min_val) / range).clamp(0.0, 1.0);
        let pt = Pos2::new(
            rect.left() + i as f32 * step_x,
            rect.bottom() - pad_y - norm * usable_height,
        );
        if let Some(p0) = prev {
            painter.line_segment([p0, pt], Stroke::new(1.75, color));
        }
        prev = Some(pt);
    }
}
