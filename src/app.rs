use std::time::Instant;
use crate::curve::editable::CurveMode;
use crate::curve::presets::PresetManager;
use crate::ui::graph_interaction::GraphInteraction;

#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

impl std::fmt::Display for ThemeMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::System => write!(f, "System"),
            Self::Light => write!(f, "Light"),
            Self::Dark => write!(f, "Dark"),
        }
    }
}

pub struct RigWeightsApp {
    pub num_edges: usize,
    pub midpoint_pct: f64,
    pub falloff: f64,
    pub falloff_enabled: bool,
    pub weights: Vec<f64>,
    pub highlighted_edge: usize,
    pub status_msg: Option<(String, Instant)>,
    pub theme_mode: ThemeMode,
    applied_dark: Option<bool>,
    pub curve_mode: CurveMode,
    pub graph_interaction: GraphInteraction,
    pub preset_manager: PresetManager,
    pub preset_name_buf: String,
    pub active_preset_name: Option<String>,
    pub cached_curve_points: Vec<[f64; 2]>,
    pub undo_stack: Vec<CurveMode>,
    pub redo_stack: Vec<CurveMode>,
    pub symmetry_enabled: bool,
    pub show_inverse: bool,
}

impl Default for RigWeightsApp {
    fn default() -> Self {
        let mut app = Self {
            num_edges: 8,
            midpoint_pct: 85.7,
            falloff: 1.0,
            falloff_enabled: true,
            weights: Vec::new(),
            highlighted_edge: 0,
            status_msg: None,
            theme_mode: ThemeMode::System,
            applied_dark: None,
            curve_mode: CurveMode::Legacy,
            graph_interaction: GraphInteraction::default(),
            preset_manager: PresetManager::load(),
            preset_name_buf: String::new(),
            active_preset_name: None,
            cached_curve_points: Vec::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            symmetry_enabled: false,
            show_inverse: false,
        };
        app.recompute();
        app
    }
}

impl RigWeightsApp {
    pub fn effective_falloff(&self) -> f64 {
        if self.falloff_enabled { self.falloff } else { 1.0 }
    }

    pub fn recompute(&mut self) {
        let max_x = if self.num_edges >= 2 { (self.num_edges - 1) as f64 } else { 1.0 };
        const CURVE_SAMPLES: usize = 300;

        match &self.curve_mode {
            CurveMode::Legacy => {
                self.weights = crate::curve::compute_weights(
                    self.num_edges, self.midpoint_pct, self.effective_falloff(),
                );
                self.highlighted_edge = crate::curve::highlighted_edge(self.num_edges, self.midpoint_pct);

                self.cached_curve_points = (0..=CURVE_SAMPLES).map(|i| {
                    let t = i as f64 / CURVE_SAMPLES as f64;
                    let x = t * max_x;
                    let y = crate::curve::weight_at(t, self.midpoint_pct, self.effective_falloff());
                    [x, y]
                }).collect();
            }
            CurveMode::Editable(curve) => {
                self.weights = curve.sample_weights(self.num_edges);
                self.highlighted_edge = 0; // No midpoint concept in editable mode

                let x_first = curve.points.first().map_or(0.0, |p| p.pos.x);
                let x_last = curve.points.last().map_or(1.0, |p| p.pos.x);
                let x_range = x_last - x_first;
                self.cached_curve_points = (0..=CURVE_SAMPLES).map(|i| {
                    let frac = i as f64 / CURVE_SAMPLES as f64;
                    let x = x_first + frac * x_range;
                    let y = curve.evaluate(x);
                    [x * max_x, y]
                }).collect();
            }
        }

        if self.symmetry_enabled {
            let n = self.weights.len();
            for i in 0..(n / 2) {
                self.weights[n - 1 - i] = self.weights[i];
            }
        }
    }


    pub fn push_undo(&mut self) {
        if self.undo_stack.last() != Some(&self.curve_mode) {
            self.undo_stack.push(self.curve_mode.clone());
            self.redo_stack.clear();
        }
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.curve_mode.clone());
            self.curve_mode = prev;
            self.recompute();
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.curve_mode.clone());
            self.curve_mode = next;
            self.recompute();
        }
    }

    pub fn copy_to_clipboard(&mut self, text: &str, label: &str) {
        match arboard::Clipboard::new() {
            Ok(mut clipboard) => {
                if clipboard.set_text(text).is_ok() {
                    self.status_msg = Some((format!("Copied {label}"), Instant::now()));
                } else {
                    self.status_msg = Some(("Clipboard write failed".into(), Instant::now()));
                }
            }
            Err(_) => {
                self.status_msg = Some(("Clipboard unavailable".into(), Instant::now()));
            }
        }
    }

    fn clear_stale_status(&mut self) {
        if let Some((_, time)) = &self.status_msg {
            if time.elapsed() > std::time::Duration::from_secs(2) {
                self.status_msg = None;
            }
        }
    }
}

impl eframe::App for RigWeightsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.clear_stale_status();

        let should_be_dark = match self.theme_mode {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::System => !matches!(ctx.system_theme(), Some(egui::Theme::Light)),
        };
        if self.applied_dark != Some(should_be_dark) {
            let visuals = if should_be_dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            };
            ctx.set_visuals(visuals);
            self.applied_dark = Some(should_be_dark);
        }

        crate::ui::top_bar::show(self, ctx);
        crate::ui::slider::show(self, ctx);
        crate::ui::side_panel::show(self, ctx);
        crate::ui::graph::show(self, ctx);

        if self.status_msg.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve::editable::{CurveMode, CurveType, EditableCurve};

    #[test]
    fn test_symmetry_mode() {
        let mut app = RigWeightsApp::default();
        app.num_edges = 8;
        app.curve_mode = CurveMode::Legacy;
        app.symmetry_enabled = true;
        app.recompute();
        
        let w = &app.weights;
        assert_eq!(w.len(), 8);
        assert_eq!(w[0], w[7]);
        assert_eq!(w[1], w[6]);
        assert_eq!(w[2], w[5]);
        assert_eq!(w[3], w[4]);
    }

    #[test]
    fn test_undo_redo() {
        let mut app = RigWeightsApp::default();
        app.curve_mode = CurveMode::Editable(EditableCurve::default_linear());
        app.recompute();

        let original = app.curve_mode.clone();
        
        // Push state, then change it
        app.push_undo();
        app.curve_mode = CurveMode::Editable(EditableCurve {
            curve_type: CurveType::Linear,
            points: vec![],
        });
        
        let changed = app.curve_mode.clone();

        assert_eq!(app.undo_stack.len(), 1);
        assert_eq!(app.undo_stack[0], original);

        app.undo();
        assert_eq!(app.curve_mode, original);
        assert_eq!(app.undo_stack.len(), 0);
        assert_eq!(app.redo_stack.len(), 1);
        
        app.redo();
        assert_eq!(app.curve_mode, changed);
        assert_eq!(app.undo_stack.len(), 1);
        assert_eq!(app.redo_stack.len(), 0);
    }
}
