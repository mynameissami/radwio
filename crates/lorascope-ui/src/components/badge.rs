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
        // (background, border, text)
        match self {
            Self::Success => (
                Color32::from_rgba_unmultiplied(0, 230, 118, 30),
                Color32::from_rgba_unmultiplied(0, 230, 118, 120),
                Theme::ACCENT_GREEN,
            ),
            Self::Warning => (
                Color32::from_rgba_unmultiplied(255, 179, 0, 30),
                Color32::from_rgba_unmultiplied(255, 179, 0, 120),
                Theme::ACCENT_AMBER,
            ),
            Self::Error => (
                Color32::from_rgba_unmultiplied(255, 42, 85, 30),
                Color32::from_rgba_unmultiplied(255, 42, 85, 120),
                Theme::ACCENT_RED,
            ),
            Self::Info => (
                Color32::from_rgba_unmultiplied(0, 229, 255, 30),
                Color32::from_rgba_unmultiplied(0, 229, 255, 120),
                Theme::ACCENT_CYAN,
            ),
            Self::Neutral => (
                Color32::from_rgba_unmultiplied(144, 164, 174, 25),
                Color32::from_rgba_unmultiplied(144, 164, 174, 80),
                Theme::TEXT_SECONDARY,
            ),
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
            .corner_radius(4)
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
            .corner_radius(10)
            .inner_margin(egui::Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("●").size(8.0).color(fg));
                    ui.add_space(2.0);
                    ui.label(RichText::new(text.into()).size(10.5).strong().color(fg));
                });
            });
    }
}
