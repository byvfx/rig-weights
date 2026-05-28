---
name: review_findings_editable_curves
description: Code review findings across editable curves and preset management features — rename collisions, unwrap panic, Hermite alloc, I/O error swallowing, tooltip clamping
type: project
---

## Review: Preset Management + UX Improvements (2026-03-11)

### Critical: rename_user_preset can silently overwrite an existing preset (presets.rs:54-58)
- No duplicate-name check before rename; retain in save_user_preset can then delete both
- Fix: reject rename if new_name already exists

### Critical: Rename button unwraps active_preset_name without guard (slider.rs:174)
- show_rename computed before delete handler can set active_preset_name = None
- Fix: use if-let instead of unwrap

### Warning: save_user_preset allows naming collision with builtin presets (presets.rs:43-52)
- Creates duplicate entries in dropdown with identical labels

### Warning: Tooltip shows unclamped pointer coords instead of actual point position (graph.rs:403-413)
- During drag, tooltip can show values outside [0,1] even though point is clamped

### Warning: Hermite single-evaluate path still allocates Vec per sample (interpolation.rs:189)
- show_editable rendering loop calls evaluate() 301 times, each allocating tangent Vecs
- evaluate_many fixes this for sample_weights but rendering path still uses single evaluate()

### Warning: PresetManager silently swallows all I/O errors (presets.rs:66-76)
- User has no feedback if preset save fails

### Suggestion: preset_snapshot clones all names every frame (slider.rs:105-110)
### Suggestion: CurveMode still lacks Debug derive (editable.rs:168)
### Suggestion: No unit tests for preset CRUD operations (presets.rs)

## Previous Review: Editable Curves Feature (2026-03-11)

### Fixed: Right-click delete now uses closest_cp index directly
### Fixed: Y clamping added for drag and ctrl+click add-point
### Fixed: evaluate_many precomputes Hermite tangents for batch path
### Still open: Stale curve clone in show_editable (acceptable egui trade-off)

### Fixed from v0.1.1: set_visuals tracks applied_dark
### Fixed from v0.1.1: draw_weight_table takes &[f64]

## Patterns Observed
- Endpoint clamping: edge 0 and edge N-1 clamped in sample_weights(), matching legacy behavior
- Points must stay sorted by x — enforced by add_point using partition_point and drag clamping between neighbors
- Bezier handle constraint: HandleIn clamped [prev_x, this_x], HandleOut clamped [this_x, next_x]
- CurvePoint is 16 bytes (two f64) — good Copy candidate
- Preset persistence uses dirs::config_dir() -> rig-weights/presets.json
- Builtin presets filtered out on load from disk (security-aware)
