use crate::theme::Theme;
use egui::{Color32, RichText, Stroke, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeKind {
    Success,
    Warning,
    Error,
    Info,
    Neutral,
}

impl BadgeKind {
    pub fn colors(&self) -> (Color32, Color32, Color32) {
        let p = Theme::p();
        // Flat solid fills: (background, border, text)
        match self {
            Self::Success => (p.status_ok_bg, p.status_ok_border, p.ok),
            Self::Warning => (p.status_warn_bg, p.status_warn_border, p.warn),
            Self::Error => (p.status_err_bg, p.status_err_border, p.err),
            Self::Info => (p.status_accent_bg, p.status_accent_border, p.accent),
            Self::Neutral => (p.bg_card, p.border, p.text_secondary),
        }
    }
}

pub struct Badge;

impl Badge {
    pub fn show(ui: &mut Ui, text: impl Into<String>, kind: BadgeKind) {
        let (bg, border, fg) = kind.colors();
        egui::Frame::new()
            .fill(bg)
            .stroke(Stroke::new(1.0, border))
            .corner_radius(0)
            .inner_margin(egui::Margin::symmetric(6, 2))
            .show(ui, |ui| {
                ui.label(RichText::new(text.into()).size(10.5).strong().color(fg));
            });
    }

    pub fn dot(ui: &mut Ui, text: impl Into<String>, kind: BadgeKind) {
        let (bg, border, fg) = kind.colors();
        egui::Frame::new()
            .fill(bg)
            .stroke(Stroke::new(1.0, border))
            .corner_radius(0)
            .inner_margin(egui::Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("▪").size(8.0).color(fg));
                    ui.add_space(2.0);
                    ui.label(RichText::new(text.into()).size(10.5).strong().color(fg));
                });
            });
    }
}
