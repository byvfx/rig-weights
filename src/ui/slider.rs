use crate::app::RigWeightsApp;
use crate::curve::editable::{CurveMode, CurveType};
use egui::{Color32, Ui};

pub fn show(app: &mut RigWeightsApp, ctx: &egui::Context) {
    egui::TopBottomPanel::bottom("sliders")
        .exact_height(76.0)
        .show(ctx, |ui: &mut Ui| {
            ui.add_space(4.0);

            ui.horizontal(|ui: &mut Ui| {
                if ui.checkbox(&mut app.symmetry_enabled, "Symmetry").changed() {
                    app.recompute();
                }
                ui.checkbox(&mut app.show_inverse, "Show Inverse");

                if let CurveMode::Editable(_) = &app.curve_mode {
                    ui.separator();
                    if ui.add_enabled(!app.undo_stack.is_empty(), egui::Button::new("Undo (Ctrl+Z)")).clicked() {
                        app.undo();
                    }
                    if ui.add_enabled(!app.redo_stack.is_empty(), egui::Button::new("Redo (Ctrl+Y)")).clicked() {
                        app.redo();
                    }
                }
            });

            ui.add_space(4.0);
            match &app.curve_mode {
                CurveMode::Legacy => show_legacy_sliders(app, ui),
                CurveMode::Editable(_) => show_curve_toolbar(app, ui),
            }
        });

    if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Z)) {
        app.undo();
    }
    if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Y)) {
        app.redo();
    }
}

fn show_legacy_sliders(app: &mut RigWeightsApp, ui: &mut Ui) {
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

    // Falloff toggle + slider
    ui.horizontal(|ui: &mut Ui| {
        if ui.checkbox(&mut app.falloff_enabled, "").changed() {
            changed = true;
        }
        if ui
            .add_enabled(
                app.falloff_enabled,
                egui::Slider::new(&mut app.falloff, 0.1..=5.0)
                    .text("Falloff")
                    .fixed_decimals(2)
                    .logarithmic(true),
            )
            .changed()
        {
            changed = true;
        }
    });

    if changed {
        app.recompute();
    }
}

fn show_curve_toolbar(app: &mut RigWeightsApp, ui: &mut Ui) {
    ui.horizontal(|ui: &mut Ui| {
        // Curve type selector
        let current_type = match &app.curve_mode {
            CurveMode::Editable(c) => c.curve_type,
            _ => CurveType::Linear,
        };

        let mut selected_type = current_type;
        egui::ComboBox::from_id_salt("curve_type_selector")
            .selected_text(selected_type.to_string())
            .width(110.0)
            .show_ui(ui, |ui: &mut Ui| {
                ui.selectable_value(&mut selected_type, CurveType::Linear, "Linear");
                ui.selectable_value(&mut selected_type, CurveType::CubicBezier, "Cubic Bezier");
                ui.selectable_value(&mut selected_type, CurveType::CatmullRom, "Catmull-Rom");
                ui.selectable_value(&mut selected_type, CurveType::Hermite, "Hermite");
            });

        if selected_type != current_type {
            app.push_undo();
            if let CurveMode::Editable(ref mut curve) = app.curve_mode {
                let was_bezier = curve.curve_type == CurveType::CubicBezier;
                let is_bezier = selected_type == CurveType::CubicBezier;
                curve.curve_type = selected_type;
                if is_bezier && !was_bezier {
                    curve.ensure_handles();
                } else if !is_bezier && was_bezier {
                    curve.clear_handles();
                }
            }
            app.recompute();
        }

        ui.separator();

        // Preset selector with delete buttons for user presets
        let preset_snapshot: Vec<(String, bool)> = app
            .preset_manager
            .presets
            .iter()
            .map(|p| (p.name.clone(), p.builtin))
            .collect();

        let mut preset_to_apply: Option<String> = None;
        let mut preset_to_delete: Option<String> = None;

        egui::ComboBox::from_id_salt("preset_selector")
            .selected_text("Presets")
            .width(100.0)
            .show_ui(ui, |ui: &mut Ui| {
                for (name, builtin) in &preset_snapshot {
                    if *builtin {
                        if ui.selectable_label(false, name).clicked() {
                            preset_to_apply = Some(name.clone());
                        }
                    } else {
                        ui.horizontal(|ui: &mut Ui| {
                            if ui.selectable_label(false, name).clicked() {
                                preset_to_apply = Some(name.clone());
                            }
                            if ui.small_button("\u{2715}").clicked() {
                                preset_to_delete = Some(name.clone());
                            }
                        });
                    }
                }
            });

        if let Some(name) = preset_to_delete {
            if app.active_preset_name.as_deref() == Some(&name) {
                app.active_preset_name = None;
            }
            if let Err(e) = app.preset_manager.delete_user_preset(&name) {
                app.status_msg = Some((format!("Error deleting: {}", e), std::time::Instant::now()));
            }
        }
        if let Some(name) = preset_to_apply {
            apply_preset_by_name(app, &name);
        }

        ui.separator();

        // Preset name text input + Save/Rename buttons
        ui.add(
            egui::TextEdit::singleline(&mut app.preset_name_buf)
                .desired_width(120.0)
                .hint_text("Preset name"),
        );

        let name_filled = !app.preset_name_buf.trim().is_empty();

        if ui.add_enabled(name_filled, egui::Button::new("Save")).clicked() {
            if let CurveMode::Editable(ref curve) = app.curve_mode {
                let name = app.preset_name_buf.trim().to_string();
                if let Err(e) = app.preset_manager.save_user_preset(name.clone(), curve.clone()) {
                    app.status_msg = Some((format!("Error saving: {}", e), std::time::Instant::now()));
                } else {
                    app.active_preset_name = Some(name);
                }
            }
        }

        // Rename: visible only when active preset exists and name differs
        let show_rename = if let Some(ref active) = app.active_preset_name {
            name_filled && app.preset_name_buf.trim() != active.as_str()
        } else {
            false
        };
        if show_rename {
            if ui.button("Rename").clicked() {
                if let Some(old) = app.active_preset_name.clone() {
                    let new_name = app.preset_name_buf.trim().to_string();
                    if let Err(e) = app.preset_manager.rename_user_preset(&old, new_name.clone()) {
                        app.status_msg = Some((format!("Error renaming: {}", e), std::time::Instant::now()));
                    } else {
                        app.active_preset_name = Some(new_name);
                    }
                }
            }
        }

        ui.separator();

        // Reset button
        if ui.button("Reset").clicked() {
            app.curve_mode = CurveMode::Editable(
                crate::curve::editable::EditableCurve::default_linear(),
            );
            app.preset_name_buf.clear();
            app.active_preset_name = None;
            app.recompute();
        }

        ui.separator();

        // Info: control point count
        if let CurveMode::Editable(ref curve) = app.curve_mode {
            ui.label(format!("{} points", curve.points.len()));
        }

        ui.label(
            egui::RichText::new("Ctrl+Click: add point | Right-Click: delete")
                .size(10.0)
                .color(ui.visuals().weak_text_color()),
        );
    });
}

fn apply_preset_by_name(app: &mut RigWeightsApp, name: &str) {
    let preset = app.preset_manager.presets.iter().find(|p| p.name == name).cloned();
    if let Some(preset) = preset {
        if preset.builtin {
            app.preset_name_buf.clear();
            app.active_preset_name = None;
        } else {
            app.preset_name_buf = preset.name.clone();
            app.active_preset_name = Some(preset.name.clone());
        }
        match preset.curve {
            None => {
                app.curve_mode = CurveMode::Legacy;
            }
            Some(curve) => {
                app.curve_mode = CurveMode::Editable(curve);
            }
        }
        app.recompute();
    }
}
