// Shared layout spacing constants and unified card helpers.
// Dashboard cards must use `dashboard_card` / `dashboard_card_simple` so padding,
// rounding, border stroke, and header typography stay strictly consistent.

use crate::theme::Theme;
use egui::{Align, Frame, Layout, Margin, RichText, Stroke, Ui, Vec2};

/// Shared dashboard spacing scale (px).
pub const SP_4: f32 = 4.0;
pub const SP_8: f32 = 8.0;
pub const SP_12: f32 = 12.0;
pub const SP_16: f32 = 16.0;
pub const SP_24: f32 = 24.0;

pub fn card<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    let p = Theme::p();
    Frame::new()
        .fill(p.bg_raised)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(10)
        .inner_margin(Margin::same(SP_16 as i8))
        .show(ui, content)
}

/// Unified dashboard card with consistent outer frame, padding, border, and header baseline.
/// Optional `add_right` renders a right-aligned status pill or action control only.
pub fn dashboard_card<R>(
    ui: &mut Ui,
    title: &str,
    min_height: f32,
    add_right: Option<&mut dyn FnMut(&mut Ui)>,
    add_body: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let p = Theme::p();
    let pad = SP_16;
    let target_w = ui.available_width().max(1.0);
    // Subtract stroke + inner margin so outer frame width matches `target_w` precisely across all rows.
    let inner_w = (target_w - pad * 2.0 - 2.0).max(1.0);
    let inner_h = (min_height - pad * 2.0 - 2.0).max(0.0);

    Frame::new()
        .fill(p.bg_card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(10)
        .inner_margin(Margin::same(pad as i8))
        .show(ui, |ui| {
            ui.set_min_size(Vec2::new(inner_w, inner_h));
            ui.set_width(inner_w);

            // Consistent single-row header: fixed 14px strong title, optional right-aligned slot.
            ui.horizontal(|ui| {
                ui.set_min_height(22.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(title)
                            .size(14.0)
                            .strong()
                            .color(p.text_primary),
                    )
                    .truncate(),
                );
                if let Some(right_fn) = add_right {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = SP_8;
                        right_fn(ui);
                    });
                }
            });

            ui.add_space(SP_8);
            add_body(ui)
        })
}

/// Convenience wrapper for dashboard cards with no right-aligned header slot.
#[allow(dead_code)]
pub fn dashboard_card_simple<R>(
    ui: &mut Ui,
    title: &str,
    add_body: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    dashboard_card(ui, title, 0.0, None, add_body)
}

pub fn section_header(ui: &mut Ui, icon: &str, title: &str, subtitle: Option<&str>) {
    let p = Theme::p();
    ui.horizontal(|ui| {
        if !icon.is_empty() {
            ui.label(RichText::new(icon).size(14.0).color(p.text_primary));
        }
        ui.vertical(|ui| {
            ui.label(
                RichText::new(title)
                    .size(14.0)
                    .strong()
                    .color(p.text_primary),
            );
            if let Some(sub) = subtitle {
                ui.label(RichText::new(sub).size(12.0).color(p.text_secondary));
            }
        });
    });
    ui.add_space(SP_8);
    ui.separator();
    ui.add_space(SP_8);
}
