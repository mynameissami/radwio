use crate::icons::{self, Icons};
use crate::theme::Theme;
use crate::widgets::card::{SP_12, SP_4, SP_8};
use crate::widgets::sparkline::draw_labeled_sparkline;
use egui::{Color32, Frame, Margin, RichText, Stroke, Ui};

/// Optional real time-series mini-chart attached to a KPI card.
/// Static or flat counters pass `None` so meaningless flat bars are never rendered.
pub struct SparklineSpec<'a> {
    pub data: &'a [f32],
    pub color: Color32,
    pub min_label: String,
    pub max_label: String,
    pub last_label: String,
}

pub struct HeroStatTile;

impl HeroStatTile {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        icon: &str,
        label: &str,
        value: &str,
        value_color: Option<Color32>,
        subtitle: &str,
        tooltip: Option<&str>,
        min_height: f32,
        spark: Option<SparklineSpec<'_>>,
    ) {
        let p = Theme::p();
        let val_col = value_color.unwrap_or(p.text_primary);
        let pad = SP_12;
        let target_w = ui.available_width().max(1.0);
        // Subtract stroke + inner margin so outer frame width matches `target_w` precisely across all rows.
        let inner_w = (target_w - pad * 2.0 - 2.0).max(1.0);
        let inner_h = (min_height - pad * 2.0 - 2.0).max(0.0);

        let resp = Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(pad as i8))
            .show(ui, |ui| {
                ui.set_min_size(egui::Vec2::new(inner_w, inner_h));
                ui.set_width(inner_w);

                ui.horizontal(|ui| {
                    // Calm semantic-neutral icon box across all KPI cards
                    Frame::new()
                        .fill(p.bg_raised)
                        .stroke(Stroke::new(1.0, p.border_subtle))
                        .corner_radius(6)
                        .inner_margin(Margin::same(SP_4 as i8))
                        .show(ui, |ui| {
                            Icons::show(
                                ui,
                                Icons::glyph_for_key(icon),
                                icons::SIZE_SM,
                                p.text_secondary,
                            );
                        });
                    ui.add_space(SP_8);

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.add(
                            egui::Label::new(
                                RichText::new(label).size(12.0).color(p.text_secondary),
                            )
                            .truncate(),
                        );
                        ui.label(
                            RichText::new(value)
                                .size(20.0)
                                .strong()
                                .family(egui::FontFamily::Monospace)
                                .color(val_col),
                        );
                    });
                });

                ui.add_space(SP_4);

                ui.add(
                    egui::Label::new(
                        RichText::new(if subtitle.is_empty() { " " } else { subtitle })
                            .size(12.0)
                            .color(p.text_muted),
                    )
                    .truncate(),
                );

                if let Some(s) = spark {
                    if s.data.len() >= 2 {
                        ui.add_space(SP_4);
                        let w = ui.available_width().max(72.0);
                        draw_labeled_sparkline(
                            ui,
                            w,
                            20.0,
                            s.color,
                            s.data,
                            &s.min_label,
                            &s.max_label,
                            &s.last_label,
                        );
                    }
                }
            });

        if let Some(tip) = tooltip {
            resp.response.on_hover_text(tip);
        }
    }
}
