use crate::app::RigWeightsApp;
use egui::{Color32, RichText, Ui};

pub fn show(app: &mut RigWeightsApp, ctx: &egui::Context) {
    egui::TopBottomPanel::top("top_bar")
        .exact_height(36.0)
        .show(ctx, |ui: &mut Ui| {
            ui.horizontal_centered(|ui: &mut Ui| {
                ui.label(
                    RichText::new("Rig Weights Graph")
                        .size(22.0)
                        .strong()
                        .italics()
                        .color(Color32::WHITE),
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
                            .size(14.0)
                            .color(Color32::WHITE),
                    );
                });
            });
        });
}
