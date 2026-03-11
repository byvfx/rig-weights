# Rig Weights Graph

A desktop tool for generating weight values (0.0–1.0) distributed across N mesh edge loops between two joints. Used in 3D rigging workflows to create smooth weight distributions with interactive control over the curve shape.

![Screenshot](screenshots/graph_ss.png)

## Features

- Adjustable number of edge loops (2–100)
- Midpoint slider — controls where weight = 0.5 falls along the edges
- Falloff slider — controls the steepness/shape of the distribution curve
- Real-time interactive graph with smooth curve and per-edge data points
- Weight value table with highlighted midpoint edge
- Click any table row to copy that weight value to clipboard
- "Copy All Weights" button for the full comma-separated list

## Build & Run

Requires [Rust](https://rustup.rs/).

```bash
cargo build --release
cargo run --release
```

## Run Tests

```bash
cargo test
```

## Dependencies

- [eframe](https://crates.io/crates/eframe) / [egui](https://crates.io/crates/egui) — Immediate-mode GUI
- [egui_plot](https://crates.io/crates/egui_plot) — Plot widget
- [arboard](https://crates.io/crates/arboard) — Cross-platform clipboard
