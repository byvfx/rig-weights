use crate::app::RigWeightsApp;
use crate::curve::editable::CurveMode;
use egui::{Color32, RichText, Sense, Ui};

pub fn show(app: &mut RigWeightsApp, ctx: &egui::Context) {
    egui::SidePanel::right("side_panel")
        .min_width(180.0)
        .max_width(200.0)
        .show(ctx, |ui: &mut Ui| {
            ui.add_space(8.0);

            match &app.curve_mode {
                CurveMode::Legacy => {
                    // Midpoint display
                    ui.horizontal(|ui: &mut Ui| {
                        ui.label(RichText::new("Midpoint").size(16.0).strong());
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!("{:.1}", app.midpoint_pct))
                                .size(16.0)
                                .background_color(ui.visuals().faint_bg_color),
                        );
                    });

                    // Falloff display
                    ui.horizontal(|ui: &mut Ui| {
                        ui.label(
                            RichText::new("Falloff")
                                .size(13.0)
                                .color(ui.visuals().weak_text_color()),
                        );
                        ui.add_space(4.0);
                        let falloff_text = if app.falloff_enabled {
                            format!("{:.2}", app.falloff)
                        } else {
                            "Off".into()
                        };
                        ui.label(
                            RichText::new(falloff_text)
                                .size(13.0)
                                .color(ui.visuals().weak_text_color()),
                        );
                    });
                }
                CurveMode::Editable(curve) => {
                    ui.horizontal(|ui: &mut Ui| {
                        ui.label(RichText::new("Curve").size(16.0).strong());
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(curve.curve_type.to_string())
                                .size(16.0)
                                .background_color(ui.visuals().faint_bg_color),
                        );
                    });

                    ui.horizontal(|ui: &mut Ui| {
                        ui.label(
                            RichText::new("Points")
                                .size(13.0)
                                .color(ui.visuals().weak_text_color()),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!("{}", curve.points.len()))
                                .size(13.0)
                                .color(ui.visuals().weak_text_color()),
                        );
                    });
                }
            }

            ui.add_space(8.0);

            // Copy All button
            if ui.button("Copy All Weights").clicked() {
                let text = app
                    .weights
                    .iter()
                    .map(|w| format!("{w:.3}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                app.copy_to_clipboard(&text, "all weights");
            }

            // Status message
            if let Some((msg, _)) = &app.status_msg {
                ui.label(
                    RichText::new(msg.as_str())
                        .size(11.0)
                        .color(Color32::from_rgb(30, 150, 30)),
                );
            }

            ui.add_space(6.0);

            // Weight table (scrollable)
            let clicked = draw_weight_table(
                ui,
                &app.weights,
                app.num_edges,
                app.highlighted_edge,
            );
            if let Some(i) = clicked {
                let val_str = format!("{:.3}", app.weights[i]);
                app.copy_to_clipboard(&val_str, &val_str);
            }
        });
}

fn draw_weight_table(
    ui: &mut Ui,
    weights: &[f64],
    num_edges: usize,
    highlighted: usize,
) -> Option<usize> {
    let dark_mode = ui.visuals().dark_mode;
    let header_bg = Color32::from_rgb(100, 20, 30);
    let highlight_bg = Color32::from_rgb(180, 30, 30);
    let row_even = ui.visuals().faint_bg_color;
    let row_odd = ui.visuals().window_fill;
    let text_color = ui.visuals().text_color();
    let row_height = 20.0;

    // Table header
    let row_width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(row_width, row_height), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, header_bg);
    ui.painter().text(
        rect.left_center() + egui::vec2(16.0, 0.0),
        egui::Align2::LEFT_CENTER,
        "Edge #",
        egui::FontId::proportional(12.0),
        Color32::WHITE,
    );
    ui.painter().text(
        rect.left_center() + egui::vec2(row_width * 0.45, 0.0),
        egui::Align2::LEFT_CENTER,
        "Weight Value",
        egui::FontId::proportional(12.0),
        Color32::WHITE,
    );

    // Scrollable rows
    let mut clicked_idx: Option<usize> = None;

    egui::ScrollArea::vertical()
        .auto_shrink([false, true])
        .show(ui, |ui: &mut Ui| {
            for i in 0..num_edges {
                let bg_base = if i == highlighted {
                    highlight_bg
                } else if i % 2 == 0 {
                    row_even
                } else {
                    row_odd
                };

                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(row_width, row_height), Sense::click());

                let bg = if response.hovered() {
                    hover_tint(bg_base, dark_mode)
                } else {
                    bg_base
                };

                ui.painter().rect_filled(rect, 0.0, bg);

                let cell_color = if i == highlighted {
                    Color32::WHITE
                } else {
                    text_color
                };

                ui.painter().text(
                    rect.left_center() + egui::vec2(24.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    format!("{i}"),
                    egui::FontId::proportional(12.0),
                    cell_color,
                );
                ui.painter().text(
                    rect.left_center() + egui::vec2(row_width * 0.5, 0.0),
                    egui::Align2::LEFT_CENTER,
                    format!("{:.3}", weights[i]),
                    egui::FontId::proportional(12.0),
                    cell_color,
                );

                if response.clicked() {
                    clicked_idx = Some(i);
                }
            }
        });

    clicked_idx
}

fn hover_tint(c: Color32, dark_mode: bool) -> Color32 {
    let amount = 20;
    if dark_mode {
        Color32::from_rgb(
            c.r().saturating_add(amount),
            c.g().saturating_add(amount),
            c.b().saturating_add(amount),
        )
    } else {
        Color32::from_rgb(
            c.r().saturating_sub(amount),
            c.g().saturating_sub(amount),
            c.b().saturating_sub(amount),
        )
    }
}
