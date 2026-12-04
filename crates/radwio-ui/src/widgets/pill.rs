// status_pill  — Allowed/Guarded/Prohibited/Delivered/Lost/InFlight indicator
// provenance_badge — Simulation | Hardware | ImportedMeasurement outline badge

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
    fn colors(self) -> (Color32, Color32) {
        // (fill at low alpha, text / border)
        let p = Theme::p();
        match self {
            Status::Ok => (p.status_ok_bg, p.ok),
            Status::Warn => (p.status_warn_bg, p.warn),
            Status::Err => (p.status_err_bg, p.err),
            Status::Accent => (p.status_accent_bg, p.accent),
            Status::Neutral => (p.bg_raised, p.text_secondary),
        }
    }
}

pub fn status_pill(ui: &mut Ui, text: &str, status: Status) {
    let (bg, fg) = status.colors();
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, fg))
        .corner_radius(100) // full pill
        .inner_margin(Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.0).strong().color(fg));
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
    let (label, color) = match prov {
        Provenance::Simulation => ("Simulation", p.accent),
        Provenance::Hardware => ("Hardware", p.ok),
        Provenance::ImportedMeasurement => ("Imported Measurement", p.accent_purple),
        Provenance::Inferred => ("Inferred", p.warn),
    };
    Frame::new()
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0, color))
        .corner_radius(100)
        .inner_margin(Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(label).size(12.0).color(color));
        });
}
