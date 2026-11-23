use crate::theme::Theme;
use egui::{Color32, Frame, Margin, RichText, Stroke, Ui};

pub struct QuickControlsGrid;

impl QuickControlsGrid {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        is_running: bool,
        on_run_toggle: &mut bool,
        on_stop: &mut bool,
        on_reset: &mut bool,
        on_add_node: &mut bool,
        on_configure: &mut bool,
        on_export: &mut bool,
    ) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Quick Controls")
                        .size(14.0)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(8.0);

                // 2 rows of 3 square action tiles
                let tile_h = 56.0;

                // Row 1: Run Simulation | Stop | Reset
                ui.columns(3, |cols| {
                    // Tile 1: Run Simulation (vibrant blue glowing tile)
                    let (run_icon, run_label, bg_col) = if is_running {
                        ("⏸", "Pause Sim", p.accent_blue)
                    } else {
                        ("▶", "Run Simulation", p.accent_blue)
                    };

                    let f0 = Frame::new()
                        .fill(bg_col)
                        .stroke(Stroke::new(1.0, Color32::from_rgb(80, 160, 255)))
                        .corner_radius(8)
                        .inner_margin(Margin::same(8))
                        .show(&mut cols[0], |ui| {
                            ui.set_min_height(tile_h);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new(run_icon).size(16.0).color(Color32::WHITE));
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(run_label)
                                        .size(11.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                );
                            });
                        });
                    if cols[0]
                        .interact(f0.response.rect, f0.response.id, egui::Sense::click())
                        .clicked()
                    {
                        *on_run_toggle = true;
                    }

                    // Tile 2: Stop
                    let f1 = Frame::new()
                        .fill(p.bg_raised)
                        .stroke(Stroke::new(1.0, p.border))
                        .corner_radius(8)
                        .inner_margin(Margin::same(8))
                        .show(&mut cols[1], |ui| {
                            ui.set_min_height(tile_h);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("⏹").size(16.0).color(p.text_primary));
                                ui.add_space(2.0);
                                ui.label(RichText::new("Stop").size(11.0).color(p.text_secondary));
                            });
                        });
                    if cols[1]
                        .interact(f1.response.rect, f1.response.id, egui::Sense::click())
                        .clicked()
                    {
                        *on_stop = true;
                    }

                    // Tile 3: Reset
                    let f2 = Frame::new()
                        .fill(p.bg_raised)
                        .stroke(Stroke::new(1.0, p.border))
                        .corner_radius(8)
                        .inner_margin(Margin::same(8))
                        .show(&mut cols[2], |ui| {
                            ui.set_min_height(tile_h);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("⟳").size(16.0).color(p.text_primary));
                                ui.add_space(2.0);
                                ui.label(RichText::new("Reset").size(11.0).color(p.text_secondary));
                            });
                        });
                    if cols[2]
                        .interact(f2.response.rect, f2.response.id, egui::Sense::click())
                        .clicked()
                    {
                        *on_reset = true;
                    }
                });

                ui.add_space(6.0);

                // Row 2: Add Node | Configure | Export
                ui.columns(3, |cols| {
                    // Tile 4: Add Node
                    let f3 = Frame::new()
                        .fill(p.bg_raised)
                        .stroke(Stroke::new(1.0, p.border))
                        .corner_radius(8)
                        .inner_margin(Margin::same(8))
                        .show(&mut cols[0], |ui| {
                            ui.set_min_height(tile_h);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("✚").size(16.0).color(p.text_primary));
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new("Add Node").size(11.0).color(p.text_secondary),
                                );
                            });
                        });
                    if cols[0]
                        .interact(f3.response.rect, f3.response.id, egui::Sense::click())
                        .clicked()
                    {
                        *on_add_node = true;
                    }

                    // Tile 5: Configure
                    let f4 = Frame::new()
                        .fill(p.bg_raised)
                        .stroke(Stroke::new(1.0, p.border))
                        .corner_radius(8)
                        .inner_margin(Margin::same(8))
                        .show(&mut cols[1], |ui| {
                            ui.set_min_height(tile_h);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("⚙").size(16.0).color(p.text_primary));
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new("Configure")
                                        .size(11.0)
                                        .color(p.text_secondary),
                                );
                            });
                        });
                    if cols[1]
                        .interact(f4.response.rect, f4.response.id, egui::Sense::click())
                        .clicked()
                    {
                        *on_configure = true;
                    }

                    // Tile 6: Export
                    let f5 = Frame::new()
                        .fill(p.bg_raised)
                        .stroke(Stroke::new(1.0, p.border))
                        .corner_radius(8)
                        .inner_margin(Margin::same(8))
                        .show(&mut cols[2], |ui| {
                            ui.set_min_height(tile_h);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("⤓").size(16.0).color(p.text_primary));
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new("Export").size(11.0).color(p.text_secondary),
                                );
                            });
                        });
                    if cols[2]
                        .interact(f5.response.rect, f5.response.id, egui::Sense::click())
                        .clicked()
                    {
                        *on_export = true;
                    }
                });
            });
    }
}
