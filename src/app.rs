use std::time::Instant;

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
    pub weights: Vec<f64>,
    pub highlighted_edge: usize,
    pub status_msg: Option<(String, Instant)>,
    pub theme_mode: ThemeMode,
    applied_dark: Option<bool>,
}

impl Default for RigWeightsApp {
    fn default() -> Self {
        let num_edges = 8;
        let midpoint_pct = 85.7;
        let falloff = 1.0;
        let weights = crate::curve::compute_weights(num_edges, midpoint_pct, falloff);
        let highlighted_edge = crate::curve::highlighted_edge(num_edges, midpoint_pct);
        Self {
            num_edges,
            midpoint_pct,
            falloff,
            weights,
            highlighted_edge,
            status_msg: None,
            theme_mode: ThemeMode::System,
            applied_dark: None,
        }
    }
}

impl RigWeightsApp {
    pub fn recompute(&mut self) {
        self.weights = crate::curve::compute_weights(self.num_edges, self.midpoint_pct, self.falloff);
        self.highlighted_edge = crate::curve::highlighted_edge(self.num_edges, self.midpoint_pct);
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
