use crate::app::RigWeightsApp;
use egui::{Color32, RichText, Sense, Ui};

pub fn show(app: &mut RigWeightsApp, ctx: &egui::Context) {
    egui::SidePanel::right("side_panel")
        .min_width(180.0)
        .max_width(200.0)
        .show(ctx, |ui: &mut Ui| {
            ui.add_space(8.0);

            // Midpoint display
            ui.horizontal(|ui: &mut Ui| {
                ui.label(RichText::new("Midpoint").size(16.0).strong().color(Color32::WHITE));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("{:.1}", app.midpoint_pct))
                        .size(16.0)
                        .color(Color32::WHITE)
                        .background_color(Color32::from_rgb(40, 40, 45)),
                );
            });

            // Falloff display
            ui.horizontal(|ui: &mut Ui| {
                ui.label(RichText::new("Falloff").size(13.0).color(Color32::LIGHT_GRAY));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("{:.2}", app.falloff))
                        .size(13.0)
                        .color(Color32::LIGHT_GRAY),
                );
            });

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
                        .color(Color32::from_rgb(100, 255, 100)),
                );
            }

            ui.add_space(6.0);

            // Weight table (scrollable)
            draw_weight_table(app, ui);
        });
}

fn draw_weight_table(app: &mut RigWeightsApp, ui: &mut Ui) {
    let header_bg = Color32::from_rgb(100, 20, 30);
    let highlight_bg = Color32::from_rgb(180, 30, 30);
    let row_even = Color32::from_rgb(50, 50, 55);
    let row_odd = Color32::from_rgb(40, 40, 45);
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
    let weights = app.weights.clone();
    let num_edges = app.num_edges;
    let highlighted = app.highlighted_edge;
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
                    brighten(bg_base, 25)
                } else {
                    bg_base
                };

                ui.painter().rect_filled(rect, 0.0, bg);

                let text_color = if i == highlighted {
                    Color32::WHITE
                } else {
                    Color32::LIGHT_GRAY
                };

                ui.painter().text(
                    rect.left_center() + egui::vec2(24.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    format!("{i}"),
                    egui::FontId::proportional(12.0),
                    text_color,
                );
                ui.painter().text(
                    rect.left_center() + egui::vec2(row_width * 0.5, 0.0),
                    egui::Align2::LEFT_CENTER,
                    format!("{:.3}", weights[i]),
                    egui::FontId::proportional(12.0),
                    text_color,
                );

                if response.clicked() {
                    clicked_idx = Some(i);
                }
            }
        });

    if let Some(i) = clicked_idx {
        let val_str = format!("{:.3}", weights[i]);
        app.copy_to_clipboard(&val_str, &val_str);
    }
}

fn brighten(c: Color32, amount: u8) -> Color32 {
    Color32::from_rgb(
        c.r().saturating_add(amount),
        c.g().saturating_add(amount),
        c.b().saturating_add(amount),
    )
}
