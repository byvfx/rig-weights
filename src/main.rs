mod app;
mod curve;
mod ui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([650.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Rig Weights Graph",
        options,
        Box::new(|_cc| Ok(Box::new(app::RigWeightsApp::default()))),
    )
}
