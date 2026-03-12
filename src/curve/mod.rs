pub mod legacy;
pub mod editable;
pub mod interpolation;
pub mod presets;

// Re-export legacy functions for backward compatibility
pub use legacy::{compute_weights, highlighted_edge, weight_at};
