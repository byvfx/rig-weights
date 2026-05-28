use serde::{Deserialize, Serialize};
use super::editable::{
    BezierHandles, ControlPoint, CurvePoint, CurveType, EditableCurve,
};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub builtin: bool,
    pub curve: Option<EditableCurve>, // None = Legacy mode
}

pub struct PresetManager {
    pub presets: Vec<Preset>,
}

impl Default for PresetManager {
    fn default() -> Self {
        Self {
            presets: builtin_presets(),
        }
    }
}

impl PresetManager {
    pub fn load() -> Self {
        let mut mgr = Self::default();
        if let Some(path) = presets_file_path() {
            if let Ok(data) = std::fs::read_to_string(&path) {
                if let Ok(user_presets) = serde_json::from_str::<Vec<Preset>>(&data) {
                    for p in user_presets {
                        if !p.builtin {
                            mgr.presets.push(p);
                        }
                    }
                }
            }
        }
        mgr
    }

    pub fn save_user_preset(&mut self, name: String, curve: EditableCurve) -> Result<(), String> {
        // Remove existing preset with same name if it's user-defined
        self.presets.retain(|p| p.builtin || p.name != name);
        self.presets.push(Preset {
            name,
            builtin: false,
            curve: Some(curve),
        });
        self.save_to_disk()
    }

    pub fn rename_user_preset(&mut self, old_name: &str, new_name: String) -> Result<(), String> {
        // Reject if new_name already exists
        if self.presets.iter().any(|p| p.name == new_name) {
            return Err("Preset name already exists".into());
        }
        if let Some(p) = self.presets.iter_mut().find(|p| !p.builtin && p.name == old_name) {
            p.name = new_name;
            return self.save_to_disk();
        }
        Err("Preset not found".into())
    }

    pub fn delete_user_preset(&mut self, name: &str) -> Result<(), String> {
        let count_before = self.presets.len();
        self.presets.retain(|p| p.builtin || p.name != name);
        if self.presets.len() < count_before {
            self.save_to_disk()
        } else {
            Ok(())
        }
    }

    fn save_to_disk(&self) -> Result<(), String> {
        let user_presets: Vec<&Preset> = self.presets.iter().filter(|p| !p.builtin).collect();
        if let Some(path) = presets_file_path() {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let json = serde_json::to_string_pretty(&user_presets).map_err(|e| e.to_string())?;
            std::fs::write(path, json).map_err(|e| e.to_string())?;
            Ok(())
        } else {
            Err("Could not determine config directory".into())
        }
    }
}

fn presets_file_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("rig-weights").join("presets.json"))
}

fn builtin_presets() -> Vec<Preset> {
    vec![
        Preset {
            name: "Legacy Formula".into(),
            builtin: true,
            curve: None, // Signals CurveMode::Legacy
        },
        Preset {
            name: "Linear".into(),
            builtin: true,
            curve: Some(EditableCurve {
                curve_type: CurveType::Linear,
                points: vec![
                    ControlPoint { pos: CurvePoint { x: 0.0, y: 0.0 }, handles: None },
                    ControlPoint { pos: CurvePoint { x: 1.0, y: 1.0 }, handles: None },
                ],
            }),
        },
        Preset {
            name: "S-Curve".into(),
            builtin: true,
            curve: Some(EditableCurve {
                curve_type: CurveType::CubicBezier,
                points: vec![
                    ControlPoint {
                        pos: CurvePoint { x: 0.0, y: 0.0 },
                        handles: Some(BezierHandles {
                            handle_in: CurvePoint { x: 0.0, y: 0.0 },
                            handle_out: CurvePoint { x: 0.4, y: 0.0 },
                        }),
                    },
                    ControlPoint {
                        pos: CurvePoint { x: 1.0, y: 1.0 },
                        handles: Some(BezierHandles {
                            handle_in: CurvePoint { x: 0.6, y: 1.0 },
                            handle_out: CurvePoint { x: 1.0, y: 1.0 },
                        }),
                    },
                ],
            }),
        },
        Preset {
            name: "Ease In".into(),
            builtin: true,
            curve: Some(EditableCurve {
                curve_type: CurveType::CubicBezier,
                points: vec![
                    ControlPoint {
                        pos: CurvePoint { x: 0.0, y: 0.0 },
                        handles: Some(BezierHandles {
                            handle_in: CurvePoint { x: 0.0, y: 0.0 },
                            handle_out: CurvePoint { x: 0.5, y: 0.0 },
                        }),
                    },
                    ControlPoint {
                        pos: CurvePoint { x: 1.0, y: 1.0 },
                        handles: Some(BezierHandles {
                            handle_in: CurvePoint { x: 0.9, y: 1.0 },
                            handle_out: CurvePoint { x: 1.0, y: 1.0 },
                        }),
                    },
                ],
            }),
        },
        Preset {
            name: "Ease Out".into(),
            builtin: true,
            curve: Some(EditableCurve {
                curve_type: CurveType::CubicBezier,
                points: vec![
                    ControlPoint {
                        pos: CurvePoint { x: 0.0, y: 0.0 },
                        handles: Some(BezierHandles {
                            handle_in: CurvePoint { x: 0.0, y: 0.0 },
                            handle_out: CurvePoint { x: 0.1, y: 0.0 },
                        }),
                    },
                    ControlPoint {
                        pos: CurvePoint { x: 1.0, y: 1.0 },
                        handles: Some(BezierHandles {
                            handle_in: CurvePoint { x: 0.5, y: 1.0 },
                            handle_out: CurvePoint { x: 1.0, y: 1.0 },
                        }),
                    },
                ],
            }),
        },
    ]
}
