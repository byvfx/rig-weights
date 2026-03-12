use crate::app::{RigWeightsApp, ThemeMode};
use crate::curve::editable::{CurveMode, EditableCurve};
use egui::{RichText, Ui};

pub fn show(app: &mut RigWeightsApp, ctx: &egui::Context) {
    egui::TopBottomPanel::top("top_bar")
        .exact_height(36.0)
        .show(ctx, |ui: &mut Ui| {
            ui.horizontal_centered(|ui: &mut Ui| {
                ui.label(
                    RichText::new("Rig Weights Graph")
                        .size(22.0)
                        .strong()
                        .italics(),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui: &mut Ui| {
                    let mut edges = app.num_edges as u32;
                    let resp = ui.add(
                        egui::DragValue::new(&mut edges)
                            .range(2..=100)
                            .speed(0.1),
                    );
                    if resp.changed() {
                        app.num_edges = edges as usize;
                        app.recompute();
                    }

                    ui.label(
                        RichText::new("Number of Edges")
                            .size(14.0),
                    );

                    ui.separator();

                    // Mode toggle
                    let is_legacy = matches!(app.curve_mode, CurveMode::Legacy);
                    if ui.selectable_label(!is_legacy, "Editable").clicked() && is_legacy {
                        app.curve_mode = CurveMode::Editable(EditableCurve::default_linear());
                        app.recompute();
                    }
                    if ui.selectable_label(is_legacy, "Legacy").clicked() && !is_legacy {
                        app.curve_mode = CurveMode::Legacy;
                        app.recompute();
                    }

                    ui.separator();

                    egui::ComboBox::from_id_salt("theme_selector")
                        .selected_text(app.theme_mode.to_string())
                        .width(70.0)
                        .show_ui(ui, |ui: &mut Ui| {
                            ui.selectable_value(&mut app.theme_mode, ThemeMode::System, "System");
                            ui.selectable_value(&mut app.theme_mode, ThemeMode::Light, "Light");
                            ui.selectable_value(&mut app.theme_mode, ThemeMode::Dark, "Dark");
                        });
                });
            });
        });
}
