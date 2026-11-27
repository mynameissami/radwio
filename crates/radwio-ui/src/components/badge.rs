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
        // Flat solid fills: (background, border, text)
        match self {
            Self::Success => (
                Color32::from_rgb(22, 60, 36),
                Color32::from_rgb(34, 100, 58),
                Theme::ACCENT_GREEN,
            ),
            Self::Warning => (
                Color32::from_rgb(60, 48, 10),
                Color32::from_rgb(100, 80, 16),
                Theme::ACCENT_AMBER,
            ),
            Self::Error => (
                Color32::from_rgb(60, 20, 20),
                Color32::from_rgb(100, 40, 40),
                Theme::ACCENT_RED,
            ),
            Self::Info => (
                Color32::from_rgb(14, 50, 72),
                Color32::from_rgb(26, 80, 110),
                Theme::ACCENT_CYAN,
            ),
            Self::Neutral => (Theme::BG_CARD, Theme::BORDER_COLOR, Theme::TEXT_SECONDARY),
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
