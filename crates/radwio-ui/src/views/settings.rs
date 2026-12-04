// SettingsView — DB path, theme switcher, and background update checking

use crate::theme::{Theme, ThemeMode};
use crate::widgets::{card, primary_button, secondary_button, section_header, status_pill, Status};
use egui::{Frame, Margin, RichText, Stroke, Ui};

pub struct SettingsView;

impl SettingsView {
    pub fn show(
        ui: &mut Ui,
        db_path: &str,
        theme_mode: &mut ThemeMode,
        on_theme_changed: &mut bool,
        update_info: &UpdateInfo,
        on_check_updates: &mut bool,
    ) {
        let p = Theme::p();
        ui.vertical(|ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Settings")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                status_pill(ui, &update_info.current_version, Status::Neutral);
            });
            ui.add_space(16.0);

            card(ui, |ui| {
                section_header(ui, "", "Database & Storage", None);
                ui.label(
                    RichText::new("radwio persists experiment history, topologies, and PPK2 datasets to a local SQLite database.")
                        .size(12.0)
                        .color(p.text_secondary),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Active SQLite Path")
                            .size(13.0)
                            .color(p.text_secondary),
                    );
                    Frame::new()
                        .fill(p.bg_raised)
                        .stroke(Stroke::new(1.0, p.border))
                        .corner_radius(6)
                        .inner_margin(Margin::symmetric(10, 5))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(db_path)
                                    .size(12.0)
                                    .family(egui::FontFamily::Monospace)
                                    .color(p.text_primary),
                            );
                        });
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Configured at startup (override with the RADWIO_DB environment variable).")
                        .size(11.0)
                        .color(p.text_disabled),
                );
            });

            ui.add_space(8.0);

            card(ui, |ui| {
                section_header(ui, "", "Visual Theme", None);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Theme Mode")
                            .size(13.0)
                            .color(p.text_secondary),
                    );
                    ui.add_space(8.0);
                    for mode in [ThemeMode::Dark, ThemeMode::Light] {
                        let selected = *theme_mode == mode;
                        let clicked = if selected {
                            primary_button(ui, mode.label()).clicked()
                        } else {
                            secondary_button(ui, mode.label()).clicked()
                        };
                        if clicked && !selected {
                            *theme_mode = mode;
                            Theme::set_mode(mode);
                            *on_theme_changed = true;
                        }
                    }
                    ui.add_space(8.0);
                    status_pill(ui, theme_mode.label(), Status::Accent);
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Single-accent engineering palette with persistent Dark Instrument and Light Daylight modes.",
                    )
                    .size(12.0)
                    .color(p.text_secondary),
                );
            });

            // Update checking section
            ui.add_space(8.0);
            card(ui, |ui| {
                section_header(ui, "", "Updates", None);
                ui.label(
                    RichText::new("Check GitHub releases asynchronously in the background")
                        .size(12.0)
                        .color(p.text_secondary),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let btn_label = if update_info.is_checking {
                        "Checking..."
                    } else {
                        "Check for updates"
                    };
                    ui.add_enabled_ui(!update_info.is_checking, |ui| {
                        if primary_button(ui, btn_label).clicked() {
                            *on_check_updates = true;
                        }
                    });
                    if update_info.is_checking {
                        status_pill(ui, "Contacting GitHub...", Status::Neutral);
                    } else if !update_info.latest_version.is_empty() {
                        status_pill(
                            ui,
                            &format!("Available: v{}", update_info.latest_version),
                            Status::Accent,
                        );
                    } else if update_info.checked_once && update_info.error.is_none() {
                        status_pill(
                            ui,
                            &format!("Up to date ({})", update_info.current_version),
                            Status::Ok,
                        );
                    }
                });
                if !update_info.release_url.is_empty() && !update_info.latest_version.is_empty() {
                    ui.add_space(4.0);
                    ui.hyperlink_to(
                        format!("Open release v{} on GitHub", update_info.latest_version),
                        &update_info.release_url,
                    );
                }
                if let Some(ref error) = update_info.error {
                    ui.add_space(4.0);
                    ui.label(RichText::new(format!("Update check failed: {error}")).size(12.0).color(p.err));
                }
            });
        });
    }
}

pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub is_checking: bool,
    pub checked_once: bool,
    pub error: Option<String>,
}
