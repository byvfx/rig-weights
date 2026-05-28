use crate::app::RigWeightsApp;
use crate::curve::editable::CurveMode;
use egui::{Color32, RichText, Sense, Ui};
use egui_extras::{TableBuilder, Column};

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

            // Export / Copy buttons
            ui.horizontal(|ui: &mut Ui| {
                if ui.button("Copy CSV").clicked() {
                    let text = app.weights.iter().map(|w| format!("{w:.3}")).collect::<Vec<_>>().join(", ");
                    app.copy_to_clipboard(&text, "CSV weights");
                }
                ui.menu_button("Export Script", |ui| {
                    if ui.button("Maya (Python)").clicked() {
                        let text = format!("import cmds\nweights = [{}]\n# Apply to selection logic here...", 
                            app.weights.iter().map(|w| format!("{w:.3}")).collect::<Vec<_>>().join(", "));
                        app.copy_to_clipboard(&text, "Maya Script");
                        ui.close_menu();
                    }
                    if ui.button("Blender (Python)").clicked() {
                        let text = format!("import bpy\nweights = [{}]\n# Apply to vertex group logic here...", 
                            app.weights.iter().map(|w| format!("{w:.3}")).collect::<Vec<_>>().join(", "));
                        app.copy_to_clipboard(&text, "Blender Script");
                        ui.close_menu();
                    }
                });
            });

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
    let mut clicked_idx = None;

    TableBuilder::new(ui)
        .striped(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::initial(50.0).at_least(40.0))
        .column(Column::remainder())
        .header(20.0, |mut header| {
            header.col(|ui| { ui.strong("Edge #"); });
            header.col(|ui| { ui.strong("Weight"); });
        })
        .body(|body| {
            body.rows(20.0, num_edges, |mut row| {
                let i = row.index();
                let is_highlighted = i == highlighted;
                
                row.col(|ui| {
                    let text = if is_highlighted {
                        RichText::new(format!("{i}")).color(Color32::from_rgb(255, 100, 100)).strong()
                    } else {
                        RichText::new(format!("{i}"))
                    };
                    // Use a full-width label
                    if ui.add_sized(ui.available_size(), egui::Label::new(text).sense(Sense::click())).clicked() {
                        clicked_idx = Some(i);
                    }
                });
                row.col(|ui| {
                    let text = if is_highlighted {
                        RichText::new(format!("{:.3}", weights[i])).color(Color32::from_rgb(255, 100, 100)).strong()
                    } else {
                        RichText::new(format!("{:.3}", weights[i]))
                    };
                    if ui.add_sized(ui.available_size(), egui::Label::new(text).sense(Sense::click())).clicked() {
                        clicked_idx = Some(i);
                    }
                });
            });
        });

    clicked_idx
}
