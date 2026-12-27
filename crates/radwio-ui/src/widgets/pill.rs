// status_pill  — subtle non-interactive status badge (no button-like heavy outline)
// provenance_badge — Simulation | Hardware | ImportedMeasurement | Inferred badge

use crate::theme::Theme;
use egui::{Color32, Frame, Margin, RichText, Stroke, Ui};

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
            Status::Accent => (p.status_accent_bg, p.accent, p.status_accent_border),
            Status::Neutral => (p.bg_raised, p.text_secondary, p.border_subtle),
        }
    }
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
