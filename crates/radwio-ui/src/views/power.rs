// PowerView — real PPK2 CSV import, device metadata, charge/energy metrics, interactive window & SQLite storage

use crate::theme::Theme;
use crate::widgets::{
    card, primary_button, provenance_badge, secondary_button, section_header, stat_tile,
    status_pill, Provenance, Status,
};
use egui::{
    Color32, CursorIcon, Frame, Margin, Pos2, Rect, RichText, ScrollArea, Stroke, Ui, Vec2,
};
use radwio_import::PPK2Dataset;
use radwio_storage::SavedPowerDataset;
use uuid::Uuid;

pub struct PowerView;

impl PowerView {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        csv_path_input: &mut String,
        device_name: &mut String,
        supply_voltage_v: &mut f64,
        notes: &mut String,
        dataset: &mut Option<PPK2Dataset>,
        import_error: &mut Option<String>,
        window_selection: &mut Option<(f32, f32)>,
        battery_mah: &mut f64,
        saved_datasets: &[SavedPowerDataset],
        on_save_dataset: &mut bool,
        on_load_saved_dataset: &mut Option<Uuid>,
        on_delete_saved_dataset: &mut Option<Uuid>,
    ) {
        let p = Theme::p();
        ui.vertical(|ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Power Analysis")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                provenance_badge(ui, Provenance::ImportedMeasurement);
                if dataset.is_some() {
                    status_pill(ui, "Dataset Loaded", Status::Ok);
                } else {
                    status_pill(ui, "No Dataset", Status::Neutral);
                }
            });
            ui.label(
                RichText::new(
                    "Nordic PPK2 CSV import, interactive time-window integration (mAh / mWh), battery estimation & SQLite archive",
                )
                .size(12.0)
                .color(p.text_secondary),
            );
            ui.add_space(12.0);

            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // 1. Import & Device Metadata Card
                    card(ui, |ui| {
                        section_header(
                            ui,
                            "",
                            "Import PPK2 CSV Recording",
                            Some("Specify measured device & supply voltage (never assumed to be Wio-E5)"),
                        );

                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new("CSV Path").size(12.5).color(p.text_secondary),
                            );
                            ui.add(
                                egui::TextEdit::singleline(csv_path_input)
                                    .hint_text("/path/to/ppk2_capture.csv")
                                    .desired_width(260.0),
                            );
                            let has_path = !csv_path_input.trim().is_empty();
                            let clicked_load = ui
                                .add_enabled_ui(has_path, |ui| {
                                    primary_button(ui, "Load CSV File").clicked()
                                })
                                .inner;
                            let clicked_reload = ui
                                .add_enabled_ui(has_path && dataset.is_some(), |ui| {
                                    secondary_button(ui, "Quick Reload").clicked()
                                })
                                .inner;
                            if clicked_load || clicked_reload {
                                match std::fs::read_to_string(csv_path_input.trim()) {
                                    Ok(content) => {
                                        let name = std::path::Path::new(csv_path_input.trim())
                                            .file_name()
                                            .and_then(|s| s.to_str())
                                            .unwrap_or("ppk2_capture.csv");
                                        match PPK2Dataset::parse_csv_with_metadata(
                                            name,
                                            device_name,
                                            *supply_voltage_v,
                                            notes,
                                            &content,
                                        ) {
                                            Ok(ds) => {
                                                *dataset = Some(ds);
                                                *window_selection = None;
                                                *import_error = None;
                                            }
                                            Err(e) => {
                                                *import_error = Some(format!("CSV parse error: {}", e));
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        *import_error = Some(format!("File read error: {}", e));
                                    }
                                }
                            }
                            ui.add_enabled_ui(dataset.is_some(), |ui| {
                                if secondary_button(ui, "Save to DB").clicked() {
                                    *on_save_dataset = true;
                                }
                            });
                            if dataset.is_some() && secondary_button(ui, "Clear").clicked() {
                                *dataset = None;
                                *window_selection = None;
                                *import_error = None;
                            }
                        });

                        ui.add_space(6.0);

                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new("Measured Device")
                                    .size(12.5)
                                    .color(p.text_secondary),
                            );
                            ui.add(egui::TextEdit::singleline(device_name).desired_width(155.0));
                            ui.label(RichText::new("VDD (V)").size(12.5).color(p.text_secondary));
                            ui.add(
                                egui::DragValue::new(supply_voltage_v)
                                    .speed(0.1)
                                    .range(1.2..=5.5)
                                    .suffix(" V"),
                            );
                            ui.label(RichText::new("Battery (mAh)").size(12.5).color(p.text_secondary));
                            ui.add(
                                egui::DragValue::new(battery_mah)
                                    .speed(25.0)
                                    .range(50.0..=20000.0)
                                    .suffix(" mAh"),
                            );
                            ui.label(RichText::new("Notes").size(12.5).color(p.text_secondary));
                            ui.add(egui::TextEdit::singleline(notes).desired_width(160.0));
                        });

                        if let Some(err) = import_error {
                            ui.add_space(6.0);
                            ui.label(RichText::new(err.as_str()).size(12.0).color(p.accent_red));
                        }
                    });

                    ui.add_space(8.0);

                    if let Some(ds) = dataset {
                        let active_avg_ma = if let Some((s, e)) = *window_selection {
                            ds.window_stats(s, e).1.max(1e-6)
                        } else {
                            ds.average_current_ma.max(1e-6)
                        };
                        let est_hours = *battery_mah / active_avg_ma;
                        let est_days = est_hours / 24.0;

                        ui.columns(4, |cols| {
                            stat_tile(
                                &mut cols[0],
                                "Avg Current",
                                &format!("{:.2} mA", ds.average_current_ma),
                                Some(&format!("{} samples", ds.sample_count)),
                            );
                            stat_tile(
                                &mut cols[1],
                                "Peak Current",
                                &format!("{:.2} mA", ds.max_current_ma),
                                Some(&format!("Min {:.2} mA", ds.min_current_ma)),
                            );
                            stat_tile(
                                &mut cols[2],
                                "Total Charge",
                                &format!("{:.4} mAh", ds.total_charge_mah),
                                Some(&format!("{:.2} s | {:.4} mWh", ds.duration_sec, ds.energy_mwh())),
                            );
                            stat_tile(
                                &mut cols[3],
                                "Est. Battery Life",
                                &format!("{:.1} hrs", est_hours),
                                Some(&format!(
                                    "{:.1} days @ {:.0} mAh (avg {:.2} mA)",
                                    est_days, *battery_mah, active_avg_ma
                                )),
                            );
                        });

                        ui.add_space(8.0);

                        card(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(format!("Current Profile Waveform — {}", ds.name))
                                            .size(14.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(
                                            "Drag horizontally to inspect a window · Right-click or Reset to clear",
                                        )
                                        .size(12.0)
                                        .color(p.text_secondary),
                                    );
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.add_enabled_ui(window_selection.is_some(), |ui| {
                                        if secondary_button(ui, "Reset Window").clicked() {
                                            *window_selection = None;
                                        }
                                    });
                                });
                            });
                            ui.add_space(6.0);
                            ui.separator();
                            ui.add_space(6.0);

                            let wave = ds.normalized_waveform(240);
                            let (rect, resp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 200.0),
                                egui::Sense::click_and_drag(),
                            );
                            let resp = resp.on_hover_cursor(CursorIcon::Crosshair);

                            if resp.drag_started() {
                                if let Some(pos) = resp.interact_pointer_pos() {
                                    let frac = ((pos.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
                                    *window_selection = Some((frac, frac));
                                }
                            }
                            if resp.dragged() {
                                if let Some(pos) = resp.interact_pointer_pos() {
                                    let frac = ((pos.x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0);
                                    if let Some((start, _)) = *window_selection {
                                        *window_selection = Some((start, frac));
                                    }
                                }
                            }
                            if resp.secondary_clicked() {
                                *window_selection = None;
                            }

                            let painter = ui.painter();
                            painter.rect_filled(rect, 6.0, p.bg_base);
                            painter.rect_stroke(
                                rect,
                                6.0,
                                Stroke::new(1.0, p.border),
                                egui::StrokeKind::Outside,
                            );

                            // Shaded window overlay
                            if let Some((s, e)) = *window_selection {
                                let lo = s.min(e);
                                let hi = s.max(e);
                                let x0 = rect.left() + lo * rect.width();
                                let x1 = rect.left() + hi * rect.width();
                                let sel_rect = Rect::from_min_max(
                                    Pos2::new(x0, rect.top() + 2.0),
                                    Pos2::new(x1.max(x0 + 2.0), rect.bottom() - 2.0),
                                );
                                painter.rect_filled(
                                    sel_rect,
                                    0.0,
                                    Color32::from_rgba_unmultiplied(47, 129, 247, 45),
                                );
                                painter.line_segment(
                                    [Pos2::new(x0, rect.top()), Pos2::new(x0, rect.bottom())],
                                    Stroke::new(1.0, p.accent_blue),
                                );
                                painter.line_segment(
                                    [Pos2::new(x1, rect.top()), Pos2::new(x1, rect.bottom())],
                                    Stroke::new(1.0, p.accent_blue),
                                );
                            }

                            if wave.len() >= 2 {
                                let step_x = rect.width() / (wave.len() - 1) as f32;
                                let mut pts = Vec::with_capacity(wave.len());
                                for (i, &v) in wave.iter().enumerate() {
                                    let x = rect.left() + i as f32 * step_x;
                                    let y = rect.bottom()
                                        - 12.0
                                        - v.clamp(0.0, 1.0) * (rect.height() - 24.0);
                                    pts.push(Pos2::new(x, y));
                                }
                                for i in 0..pts.len() - 1 {
                                    painter.line_segment(
                                        [pts[i], pts[i + 1]],
                                        Stroke::new(1.6, p.accent),
                                    );
                                }
                            }

                            if let Some((s, e)) = *window_selection {
                                let (wdur, wavg, wpeak, wcharge) = ds.window_stats(s, e);
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    status_pill(ui, "Selected Window", Status::Accent);
                                    ui.label(
                                        RichText::new(format!(
                                            "Span {:.3} s | Avg {:.2} mA | Peak {:.2} mA | Charge {:.5} mAh ({:.5} mWh @ {:.2}V)",
                                            wdur,
                                            wavg,
                                            wpeak,
                                            wcharge,
                                            wcharge * ds.supply_voltage_v,
                                            ds.supply_voltage_v
                                        ))
                                        .family(egui::FontFamily::Monospace)
                                        .size(11.5)
                                        .color(p.text_primary),
                                    );
                                });
                            }
                        });
                    } else {
                        card(ui, |ui| {
                            section_header(
                                ui,
                                "",
                                "Current Profile Waveform",
                                Some("Time-series & charge integration"),
                            );

                            Frame::new()
                                .fill(p.bg_base)
                                .stroke(Stroke::new(1.0, p.border))
                                .corner_radius(6)
                                .inner_margin(Margin::same(32))
                                .show(ui, |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.label(
                                            RichText::new("No PPK2 dataset loaded")
                                                .size(14.0)
                                                .strong()
                                                .color(p.text_secondary),
                                        );
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(
                                                "Enter the path to an exported Nordic PPK2 CSV file above or load a saved dataset below.",
                                            )
                                            .size(12.0)
                                            .color(p.text_disabled),
                                        );
                                    });
                                });
                        });
                    }

                    ui.add_space(8.0);

                    // 3. Persisted SQLite Power Datasets
                    card(ui, |ui| {
                        section_header(
                            ui,
                            "",
                            "Saved PPK2 Datasets (SQLite)",
                            Some("Imported power measurements archived locally with device & supply voltage provenance"),
                        );
                        if saved_datasets.is_empty() {
                            ui.label(
                                RichText::new("No saved power datasets in SQLite yet. Load a CSV and click Save to DB.")
                                    .size(12.0)
                                    .color(p.text_disabled),
                            );
                        } else {
                            egui::Grid::new("saved_ppk2_grid")
                                .num_columns(5)
                                .striped(true)
                                .spacing([16.0, 6.0])
                                .show(ui, |ui| {
                                    for hdr in ["File", "Device", "Avg / Peak", "Charge / Span", "Actions"] {
                                        ui.label(RichText::new(hdr).size(11.5).strong().color(p.text_secondary));
                                    }
                                    ui.end_row();
                                    for item in saved_datasets {
                                        ui.label(RichText::new(&item.name).size(12.0).color(p.text_primary));
                                        ui.label(
                                            RichText::new(format!("{} ({:.2}V)", item.device_name, item.supply_voltage_v))
                                                .size(11.5)
                                                .color(p.text_secondary),
                                        );
                                        ui.label(
                                            RichText::new(format!("{:.2} / {:.2} mA", item.average_current_ma, item.max_current_ma))
                                                .family(egui::FontFamily::Monospace)
                                                .size(11.5),
                                        );
                                        ui.label(
                                            RichText::new(format!("{:.4} mAh ({:.2}s)", item.total_charge_mah, item.duration_sec))
                                                .family(egui::FontFamily::Monospace)
                                                .size(11.5),
                                        );
                                        ui.horizontal(|ui| {
                                            if secondary_button(ui, "Load").clicked() {
                                                *on_load_saved_dataset = Some(item.id);
                                            }
                                            if secondary_button(ui, "Delete").clicked() {
                                                *on_delete_saved_dataset = Some(item.id);
                                            }
                                        });
                                        ui.end_row();
                                    }
                                });
                        }
                    });
                });
        });
    }
}
