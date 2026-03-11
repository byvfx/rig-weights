use crate::app::RigWeightsApp;
use egui::{Color32, Ui};

pub fn show(app: &mut RigWeightsApp, ctx: &egui::Context) {
    egui::TopBottomPanel::bottom("sliders")
        .exact_height(56.0)
        .show(ctx, |ui: &mut Ui| {
            ui.add_space(4.0);
            let mut changed = false;

            // Green-styled midpoint slider
            ui.scope(|ui: &mut Ui| {
                let green = Color32::from_rgb(50, 200, 50);
                let dark_green = Color32::from_rgb(30, 140, 30);
                let style = ui.style_mut();
                style.visuals.widgets.inactive.bg_fill = dark_green;
                style.visuals.widgets.inactive.fg_stroke.color = green;
                style.visuals.widgets.hovered.bg_fill = green;
                style.visuals.widgets.hovered.fg_stroke.color = green;
                style.visuals.widgets.active.bg_fill = green;
                style.visuals.widgets.active.fg_stroke.color = green;
                style.visuals.selection.bg_fill = dark_green;

                if ui
                    .add(
                        egui::Slider::new(&mut app.midpoint_pct, 1.0..=99.0)
                            .text("Midpoint")
                            .fixed_decimals(1),
                    )
                    .changed()
                {
                    changed = true;
                }
            });

            // Falloff slider (default styling)
            if ui
                .add(
                    egui::Slider::new(&mut app.falloff, 0.1..=5.0)
                        .text("Falloff")
                        .fixed_decimals(2)
                        .logarithmic(true),
                )
                .changed()
            {
                changed = true;
            }

            if changed {
                app.recompute();
            }
        });
}
