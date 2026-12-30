# Rig Weights Graph

A desktop tool for generating weight values (0.0–1.0) distributed across N mesh edge loops between two joints. Used in 3D rigging workflows to create smooth weight distributions with interactive control over the curve shape.

![Screenshot](screenshots/graph_ss.png)

## Features

- **Legacy mode** — Midpoint + falloff sliders for the classic weight formula
- **Editable curve mode** — Click-and-drag control points to shape the weight curve
  - Linear, Cubic Bezier, Catmull-Rom, and Hermite interpolation
  - Ctrl+Click to add points, Right-Click to delete
  - Drag bezier handles for fine-tuned control
  - Coordinate tooltip while dragging
- **Preset system** — Save, rename, and delete custom curve presets (persisted to disk)
  - Built-in presets: Legacy Formula, Linear, S-Curve, Ease In, Ease Out
- Adjustable number of edge loops (2–100)
- Real-time interactive graph with smooth curve and per-edge data points
- Weight value table with highlighted midpoint edge
- Click any table row to copy that weight value to clipboard
- "Copy All Weights" button for the full comma-separated list
- Light / Dark / System theme support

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
- [serde](https://crates.io/crates/serde) / [serde_json](https://crates.io/crates/serde_json) — Preset serialization
- [dirs](https://crates.io/crates/dirs) — Platform config directory

## License

[MIT](LICENSE)
