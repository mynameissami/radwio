// status_chip      — pure non-interactive status indicator (leading dot + text, no fill or border)
// status_pill      — subtle tinted status badge (for compact KPI/table tags where a tint helps)
// provenance_badge — Simulation | Hardware | ImportedMeasurement | Inferred badge

use crate::theme::Theme;
use egui::{Color32, Frame, Margin, RichText, Stroke, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    Warn,
    Err,
    Accent,
    Neutral,
}

impl Status {
    fn colors(self) -> (Color32, Color32, Color32) {
        // (soft fill, text fg, subtle border)
        let p = Theme::p();
        match self {
            Status::Ok => (p.status_ok_bg, p.ok, p.status_ok_border),
            Status::Warn => (p.status_warn_bg, p.warn, p.status_warn_border),
            Status::Err => (p.status_err_bg, p.danger, p.status_err_border),
            Status::Accent => (p.status_accent_bg, p.accent_text, p.status_accent_border),
            Status::Neutral => (p.bg_raised, p.text_secondary, p.border_subtle),
        }
    }

    pub fn fg(self) -> Color32 {
        self.colors().1
    }
}

/// Non-interactive status indicator with a small leading dot and text — NO fill and NO border,
/// so it can never be mistaken for a clickable button.
/// Uses exact content sizing so it behaves identically inside LTR and RTL layouts.
pub fn status_chip(ui: &mut Ui, text: &str, status: Status) {
    let fg = status.fg();
    let dot_d = 6.0;
    let gap = 5.0;
    let font = egui::FontId::proportional(12.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let size = Vec2::new(dot_d + gap + galley.size().x, galley.size().y.max(14.0));
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let dot_center = egui::pos2(rect.left() + dot_d * 0.5, rect.center().y);
    ui.painter().circle_filled(dot_center, dot_d * 0.5, fg);
    let text_pos = egui::pos2(
        rect.left() + dot_d + gap,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(text_pos, galley, fg);
}

pub fn status_pill(ui: &mut Ui, text: &str, status: Status) {
    let (bg, fg, border) = status.colors();
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(0.75, border))
        .corner_radius(4) // square-rounded status tag (distinct from pill buttons)
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(RichText::new(text).size(12.0).strong().color(fg))
                    .wrap_mode(egui::TextWrapMode::Extend),
            );
        });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provenance {
    Simulation,
    Hardware,
    ImportedMeasurement,
    /// Derived from other data (e.g. HIL deltas); never a direct measurement.
    Inferred,
}

pub fn provenance_badge(ui: &mut Ui, prov: Provenance) {
    let p = Theme::p();
    let (label, bg, fg, border) = match prov {
        Provenance::Simulation => (
            "Simulation",
            p.status_accent_bg,
            p.accent,
            p.status_accent_border,
        ),
        Provenance::Hardware => ("Hardware", p.status_ok_bg, p.ok, p.status_ok_border),
        Provenance::ImportedMeasurement => (
            "Imported Measurement",
            Theme::with_alpha(p.series[3], 28),
            p.series[3],
            Theme::with_alpha(p.series[3], 84),
        ),
        Provenance::Inferred => ("Inferred", p.status_warn_bg, p.warn, p.status_warn_border),
    };
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(0.75, border))
        .corner_radius(4)
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(RichText::new(label).size(12.0).color(fg))
                    .wrap_mode(egui::TextWrapMode::Extend),
            );
        });
}
