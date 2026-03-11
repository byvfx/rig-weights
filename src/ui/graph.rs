use crate::app::RigWeightsApp;
use egui::{Color32, Ui};
use egui_plot::{Line, Plot, PlotPoints, Points};

const CURVE_SAMPLES: usize = 300;

pub fn show(app: &RigWeightsApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui: &mut Ui| {
        let n = app.num_edges;
        debug_assert!(n >= 2, "num_edges must be >= 2");
        let max_x = (n - 1) as f64;

        let curve_color = ui.visuals().weak_text_color();

        // Smooth curve
        let curve_points: Vec<[f64; 2]> = (0..=CURVE_SAMPLES)
            .map(|i| {
                let t = i as f64 / CURVE_SAMPLES as f64;
                let x = t * max_x;
                let y = crate::curve::weight_at(t, app.midpoint_pct, app.falloff);
                [x, y]
            })
            .collect();
        let curve_line = Line::new(PlotPoints::new(curve_points))
            .color(curve_color)
            .width(2.0);

        // Regular data points (blue)
        let regular: Vec<[f64; 2]> = (0..n)
            .filter(|&i| i != app.highlighted_edge)
            .map(|i| [i as f64, app.weights[i]])
            .collect();
        let regular_dots = Points::new(PlotPoints::new(regular))
            .radius(5.0)
            .color(Color32::from_rgb(60, 100, 220));

        // Highlighted point (red)
        let hl = app.highlighted_edge;
        let highlighted_dot = Points::new(PlotPoints::new(vec![[hl as f64, app.weights[hl]]]))
            .radius(6.0)
            .color(Color32::from_rgb(220, 40, 40));

        Plot::new("weight_graph")
            .allow_zoom(false)
            .allow_drag(false)
            .allow_scroll(false)
            .allow_boxed_zoom(false)
            .include_x(-0.2)
            .include_x(max_x + 0.2)
            .include_y(-0.05)
            .include_y(1.08)
            .show(ui, |plot_ui: &mut egui_plot::PlotUi| {
                plot_ui.line(curve_line);
                plot_ui.points(regular_dots);
                plot_ui.points(highlighted_dot);
            });
    });
}
