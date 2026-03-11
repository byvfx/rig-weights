# Rig Weights Graph

## Build & Run

```bash
cargo build --release
cargo run
cargo test
```

## Architecture

- `src/main.rs` — eframe entry point, window config
- `src/app.rs` — `RigWeightsApp` state struct, `eframe::App` impl, clipboard helper
- `src/curve.rs` — Weight computation math with unit tests
- `src/ui/top_bar.rs` — Title + Number of Edges input
- `src/ui/graph.rs` — egui_plot curve + data points
- `src/ui/side_panel.rs` — Midpoint/falloff display, weight table, copy buttons
- `src/ui/slider.rs` — Bottom midpoint + falloff sliders

## Curve Formula

`weight(t) = 0.5^(((1-t)/(1-m))^falloff)` where `t = i/(N-1)` and `m = midpoint/100`.
Edge 0 clamped to 0.0, edge N-1 clamped to 1.0.

## Dependencies

- `eframe` / `egui` — GUI framework
- `egui_plot` — Plot widget
- `arboard` — System clipboard access
