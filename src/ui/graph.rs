use crate::app::RigWeightsApp;
use crate::curve::editable::{CurveMode, CurveType};
use crate::ui::graph_interaction::DragTarget;
use egui::{Color32, Ui};
use egui_plot::{Line, Plot, PlotPoints, Points};

const CURVE_SAMPLES: usize = 300;
const CONTROL_POINT_RADIUS: f32 = 7.0;
const HANDLE_POINT_RADIUS: f32 = 5.0;
const HIT_RADIUS_PX: f32 = 12.0;

pub fn show(app: &mut RigWeightsApp, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui: &mut Ui| {
        match &app.curve_mode {
            CurveMode::Legacy => show_legacy(app, ui),
            CurveMode::Editable(_) => show_editable(app, ui),
        }
    });
}

// ─── Legacy mode (with Phase 1 click-to-set midpoint) ───

fn show_legacy(app: &mut RigWeightsApp, ui: &mut Ui) {
    let n = app.num_edges;
    debug_assert!(n >= 2, "num_edges must be >= 2");
    let max_x = (n - 1) as f64;

    let curve_color = ui.visuals().weak_text_color();

    let curve_points: Vec<[f64; 2]> = (0..=CURVE_SAMPLES)
        .map(|i| {
            let t = i as f64 / CURVE_SAMPLES as f64;
            let x = t * max_x;
            let y = crate::curve::weight_at(t, app.midpoint_pct, app.effective_falloff());
            [x, y]
        })
        .collect();
    let curve_line = Line::new(PlotPoints::new(curve_points))
        .color(curve_color)
        .width(2.0);

    let regular: Vec<[f64; 2]> = (0..n)
        .filter(|&i| i != app.highlighted_edge)
        .map(|i| [i as f64, app.weights[i]])
        .collect();
    let regular_dots = Points::new(PlotPoints::new(regular))
        .radius(5.0)
        .color(Color32::from_rgb(60, 100, 220));

    let hl = app.highlighted_edge;
    let highlighted_dot = Points::new(PlotPoints::new(vec![[hl as f64, app.weights[hl]]]))
        .radius(6.0)
        .color(Color32::from_rgb(220, 40, 40));

    // Capture click/drag from plot
    let mut clicked_x: Option<f64> = None;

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

            if plot_ui.response().clicked() || plot_ui.response().dragged() {
                if let Some(coord) = plot_ui.pointer_coordinate() {
                    clicked_x = Some(coord.x);
                }
            }
        });

    // Phase 1: click/drag to set midpoint
    if let Some(x) = clicked_x {
        let new_midpoint = (x / max_x * 100.0).clamp(1.0, 99.0);
        app.midpoint_pct = new_midpoint;
        app.recompute();
    }
}

// ─── Editable mode ───

fn show_editable(app: &mut RigWeightsApp, ui: &mut Ui) {
    let n = app.num_edges;
    let max_x = if n >= 2 { (n - 1) as f64 } else { 1.0 };

    // We need to extract curve data before the closure to avoid borrow issues.
    // We'll clone the curve for rendering, then apply interactions after.
    let curve = match &app.curve_mode {
        CurveMode::Editable(c) => c.clone(),
        _ => unreachable!(),
    };

    let curve_color = ui.visuals().weak_text_color();
    let cp_color = Color32::from_rgb(255, 180, 40);
    let cp_hover_color = Color32::from_rgb(255, 220, 80);
    let handle_color = Color32::from_rgb(120, 200, 120);
    let tangent_line_color = Color32::from_rgb(120, 200, 120).linear_multiply(0.5);
    let edge_dot_color = Color32::from_rgb(60, 100, 220);

    // Evaluate smooth curve for rendering
    let x_first = curve.points.first().map_or(0.0, |p| p.pos.x);
    let x_last = curve.points.last().map_or(1.0, |p| p.pos.x);
    let x_range = x_last - x_first;

    let smooth_points: Vec<[f64; 2]> = (0..=CURVE_SAMPLES)
        .map(|i| {
            let frac = i as f64 / CURVE_SAMPLES as f64;
            let x = x_first + frac * x_range;
            let y = curve.evaluate(x);
            // Map normalized x to graph x (edge-index space)
            [x * max_x, y]
        })
        .collect();
    let curve_line = Line::new(PlotPoints::new(smooth_points))
        .color(curve_color)
        .width(2.0);

    // Control point positions in graph space
    let cp_plot_points: Vec<[f64; 2]> = curve
        .points
        .iter()
        .map(|p| [p.pos.x * max_x, p.pos.y])
        .collect();

    // Edge sample dots
    let edge_dots: Vec<[f64; 2]> = (0..n).map(|i| [i as f64, app.weights[i]]).collect();
    let edge_points = Points::new(PlotPoints::new(edge_dots))
        .radius(5.0)
        .color(edge_dot_color);

    // Prepare handle data for bezier mode
    let is_bezier = curve.curve_type == CurveType::CubicBezier;

    let mut pointer_coord: Option<egui::Pos2> = None;
    let mut primary_clicked = false;
    let mut primary_down = false;
    let mut drag_started = false;
    let mut drag_stopped = false;
    let mut secondary_clicked = false;
    let mut ctrl_held = false;

    let plot_resp = Plot::new("weight_graph")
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
            plot_ui.points(edge_points);

            // Draw control points
            let hovered = app.graph_interaction.hovered_point;
            for (i, cp) in cp_plot_points.iter().enumerate() {
                let color = if hovered == Some(i) { cp_hover_color } else { cp_color };
                let pts = Points::new(PlotPoints::new(vec![*cp]))
                    .radius(CONTROL_POINT_RADIUS)
                    .color(color);
                plot_ui.points(pts);
            }

            // Draw bezier handles and tangent lines
            if is_bezier {
                for (_i, cp) in curve.points.iter().enumerate() {
                    if let Some(ref handles) = cp.handles {
                        let cp_screen = [cp.pos.x * max_x, cp.pos.y];
                        let hin = [handles.handle_in.x * max_x, handles.handle_in.y];
                        let hout = [handles.handle_out.x * max_x, handles.handle_out.y];

                        // Tangent lines
                        let line_in = Line::new(PlotPoints::new(vec![hin, cp_screen]))
                            .color(tangent_line_color)
                            .width(1.0);
                        let line_out = Line::new(PlotPoints::new(vec![cp_screen, hout]))
                            .color(tangent_line_color)
                            .width(1.0);
                        plot_ui.line(line_in);
                        plot_ui.line(line_out);

                        // Handle dots
                        let hin_dot = Points::new(PlotPoints::new(vec![hin]))
                            .radius(HANDLE_POINT_RADIUS)
                            .color(handle_color);
                        let hout_dot = Points::new(PlotPoints::new(vec![hout]))
                            .radius(HANDLE_POINT_RADIUS)
                            .color(handle_color);
                        plot_ui.points(hin_dot);
                        plot_ui.points(hout_dot);
                    }
                }
            }

            // Capture pointer info
            let resp = plot_ui.response();
            if let Some(coord) = plot_ui.pointer_coordinate() {
                pointer_coord = Some(egui::pos2(coord.x as f32, coord.y as f32));
            }
            primary_clicked = resp.clicked();
            primary_down = resp.dragged();
            drag_started = resp.drag_started();
            drag_stopped = resp.drag_stopped();
            secondary_clicked = resp.secondary_clicked();
            ctrl_held = resp.ctx.input(|i| i.modifiers.ctrl);
        });

    // ─── Interaction state machine (outside closure) ───
    let transform = &plot_resp.transform;

    if let Some(ptr) = pointer_coord {
        let ptr_plot = egui_plot::PlotPoint::new(ptr.x as f64, ptr.y as f64);

        // Hit-test: find closest element
        let mut closest_cp: Option<(usize, f32)> = None;
        let mut closest_hin: Option<(usize, f32)> = None;
        let mut closest_hout: Option<(usize, f32)> = None;
        let ptr_screen = transform.position_from_point(&ptr_plot);

        for (i, cp) in curve.points.iter().enumerate() {
            let cp_screen = transform.position_from_point(&egui_plot::PlotPoint::new(
                cp.pos.x * max_x,
                cp.pos.y,
            ));
            let dist = cp_screen.distance(ptr_screen);
            if dist < HIT_RADIUS_PX {
                if closest_cp.is_none() || dist < closest_cp.unwrap().1 {
                    closest_cp = Some((i, dist));
                }
            }

            if is_bezier {
                if let Some(ref handles) = cp.handles {
                    let hin_screen = transform.position_from_point(&egui_plot::PlotPoint::new(
                        handles.handle_in.x * max_x,
                        handles.handle_in.y,
                    ));
                    let hout_screen = transform.position_from_point(&egui_plot::PlotPoint::new(
                        handles.handle_out.x * max_x,
                        handles.handle_out.y,
                    ));

                    let dist_in = hin_screen.distance(ptr_screen);
                    if dist_in < HIT_RADIUS_PX {
                        if closest_hin.is_none() || dist_in < closest_hin.unwrap().1 {
                            closest_hin = Some((i, dist_in));
                        }
                    }
                    let dist_out = hout_screen.distance(ptr_screen);
                    if dist_out < HIT_RADIUS_PX {
                        if closest_hout.is_none() || dist_out < closest_hout.unwrap().1 {
                            closest_hout = Some((i, dist_out));
                        }
                    }
                }
            }
        }

        // Determine best hit (handles take priority over control points for overlaps)
        let best_hit: Option<DragTarget> = {
            let mut best: Option<(DragTarget, f32)> = None;
            if let Some((i, d)) = closest_cp {
                best = Some((DragTarget::ControlPoint(i), d));
            }
            if let Some((i, d)) = closest_hin {
                if best.is_none() || d < best.unwrap().1 {
                    best = Some((DragTarget::HandleIn(i), d));
                }
            }
            if let Some((i, d)) = closest_hout {
                if best.is_none() || d < best.unwrap().1 {
                    best = Some((DragTarget::HandleOut(i), d));
                }
            }
            best.map(|(t, _)| t)
        };

        // Update hover state
        app.graph_interaction.hovered_point = closest_cp.map(|(i, _)| i);

        // Drag start
        if drag_started {
            app.graph_interaction.drag_target = best_hit;
        }

        // Drag in progress
        if primary_down {
            if let Some(target) = app.graph_interaction.drag_target {
                let plot_x = ptr.x as f64 / max_x; // normalized
                let plot_y = (ptr.y as f64).clamp(0.0, 1.0);
                let mut needs_recompute = false;

                if let CurveMode::Editable(ref mut curve) = app.curve_mode {
                    match target {
                        DragTarget::ControlPoint(idx) => {
                            if idx < curve.points.len() {
                                // Clamp x between neighbors
                                let x_min = if idx > 0 {
                                    curve.points[idx - 1].pos.x + 0.001
                                } else {
                                    0.0
                                };
                                let x_max_clamp = if idx < curve.points.len() - 1 {
                                    curve.points[idx + 1].pos.x - 0.001
                                } else {
                                    1.0
                                };
                                let new_x = plot_x.clamp(x_min, x_max_clamp);

                                // Move handles with the point
                                let dx = new_x - curve.points[idx].pos.x;
                                let dy = plot_y - curve.points[idx].pos.y;
                                if let Some(ref mut h) = curve.points[idx].handles {
                                    h.handle_in.x += dx;
                                    h.handle_in.y += dy;
                                    h.handle_out.x += dx;
                                    h.handle_out.y += dy;
                                }

                                curve.points[idx].pos.x = new_x;
                                curve.points[idx].pos.y = plot_y;
                                needs_recompute = true;
                            }
                        }
                        DragTarget::HandleIn(idx) => {
                            if idx < curve.points.len() {
                                let prev_x = if idx > 0 {
                                    curve.points[idx - 1].pos.x
                                } else {
                                    0.0
                                };
                                let this_x = curve.points[idx].pos.x;
                                if let Some(ref mut h) = curve.points[idx].handles {
                                    h.handle_in.x = plot_x.clamp(prev_x, this_x);
                                    h.handle_in.y = plot_y;
                                    needs_recompute = true;
                                }
                            }
                        }
                        DragTarget::HandleOut(idx) => {
                            if idx < curve.points.len() {
                                let this_x = curve.points[idx].pos.x;
                                let next_x = if idx < curve.points.len() - 1 {
                                    curve.points[idx + 1].pos.x
                                } else {
                                    1.0
                                };
                                if let Some(ref mut h) = curve.points[idx].handles {
                                    h.handle_out.x = plot_x.clamp(this_x, next_x);
                                    h.handle_out.y = plot_y;
                                    needs_recompute = true;
                                }
                            }
                        }
                    }
                }

                if needs_recompute {
                    app.recompute();
                }
            }
        }

        // Drag stop
        if drag_stopped {
            app.graph_interaction.drag_target = None;
        }

        // Ctrl+click: add new control point
        if primary_clicked && ctrl_held && app.graph_interaction.drag_target.is_none() {
            let norm_x = (ptr.x as f64 / max_x).clamp(0.0, 1.0);
            let y = (ptr.y as f64).clamp(0.0, 1.0);
            if let CurveMode::Editable(ref mut curve) = app.curve_mode {
                curve.add_point(norm_x, y);
                app.recompute();
            }
        }

        // Right-click: delete control point (only if a control point is hit, not a handle)
        if secondary_clicked {
            if let Some((cp_idx, _)) = closest_cp {
                if let CurveMode::Editable(ref mut curve) = app.curve_mode {
                    if curve.remove_point(cp_idx) {
                        app.graph_interaction.drag_target = None;
                        app.graph_interaction.hovered_point = None;
                        app.recompute();
                    }
                }
            }
        }
    } else {
        app.graph_interaction.hovered_point = None;
    }

    // Coordinate tooltip while dragging
    if app.graph_interaction.drag_target.is_some() {
        if let Some(ptr) = pointer_coord {
            let norm_x = (ptr.x as f64 / max_x).clamp(0.0, 1.0);
            let y = (ptr.y as f64).clamp(0.0, 1.0);
            let layer = egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("drag_tooltip_layer"));
            egui::show_tooltip_at_pointer(ui.ctx(), layer, egui::Id::new("drag_tooltip"), |ui: &mut Ui| {
                ui.label(format!("x: {:.3}  y: {:.3}", norm_x, y));
            });
        }
    }

    // Cursor feedback
    if app.graph_interaction.drag_target.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if app.graph_interaction.hovered_point.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
}
