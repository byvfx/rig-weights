use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CurvePoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BezierHandles {
    pub handle_in: CurvePoint,
    pub handle_out: CurvePoint,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControlPoint {
    pub pos: CurvePoint,
    pub handles: Option<BezierHandles>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum CurveType {
    Linear,
    CubicBezier,
    CatmullRom,
    Hermite,
}

impl std::fmt::Display for CurveType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Linear => write!(f, "Linear"),
            Self::CubicBezier => write!(f, "Cubic Bezier"),
            Self::CatmullRom => write!(f, "Catmull-Rom"),
            Self::Hermite => write!(f, "Hermite"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditableCurve {
    pub curve_type: CurveType,
    pub points: Vec<ControlPoint>,
}

impl EditableCurve {
    /// Create a default linear curve from (0,0) to (1,1).
    pub fn default_linear() -> Self {
        Self {
            curve_type: CurveType::Linear,
            points: vec![
                ControlPoint {
                    pos: CurvePoint { x: 0.0, y: 0.0 },
                    handles: None,
                },
                ControlPoint {
                    pos: CurvePoint { x: 1.0, y: 1.0 },
                    handles: None,
                },
            ],
        }
    }

    /// Evaluate the curve at a given x position (0..1 normalized).
    pub fn evaluate(&self, x: f64) -> f64 {
        super::interpolation::evaluate(&self.points, self.curve_type, x)
    }

    /// Sample N evenly-spaced weights from the curve.
    /// Edge 0 clamped to first point's y, edge N-1 clamped to last point's y.
    pub fn sample_weights(&self, num_edges: usize) -> Vec<f64> {
        if num_edges == 0 {
            return vec![];
        }
        if num_edges == 1 {
            return vec![self.points.last().map_or(0.0, |p| p.pos.y)];
        }

        let x_first = self.points.first().map_or(0.0, |p| p.pos.x);
        let x_last = self.points.last().map_or(1.0, |p| p.pos.x);
        let range = x_last - x_first;

        if range.abs() < 1e-12 {
            // Degenerate: all points at same x
            let y = self.points.last().map_or(0.0, |p| p.pos.y);
            return vec![y; num_edges];
        }

        // Build sorted x array for interior points, then batch evaluate
        let interior_xs: Vec<f64> = (1..num_edges - 1)
            .map(|i| {
                let t = i as f64 / (num_edges - 1) as f64;
                x_first + t * range
            })
            .collect();

        let interior_ys = super::interpolation::evaluate_many(
            &self.points, self.curve_type, &interior_xs,
        );

        let mut result = Vec::with_capacity(num_edges);
        result.push(self.points.first().map_or(0.0, |p| p.pos.y));
        result.extend(interior_ys);
        result.push(self.points.last().map_or(1.0, |p| p.pos.y));
        result
    }

    /// Ensure handles exist for all points (used when switching to CubicBezier).
    pub fn ensure_handles(&mut self) {
        let n = self.points.len();
        for i in 0..n {
            if self.points[i].handles.is_none() {
                let px = self.points[i].pos.x;
                let py = self.points[i].pos.y;

                let prev_x = if i > 0 { self.points[i - 1].pos.x } else { px };
                let next_x = if i < n - 1 { self.points[i + 1].pos.x } else { px };

                let dx_in = (px - prev_x) * 0.3;
                let dx_out = (next_x - px) * 0.3;

                self.points[i].handles = Some(BezierHandles {
                    handle_in: CurvePoint { x: px - dx_in, y: py },
                    handle_out: CurvePoint { x: px + dx_out, y: py },
                });
            }
        }
    }

    /// Remove all handles (used when switching away from CubicBezier).
    pub fn clear_handles(&mut self) {
        for point in &mut self.points {
            point.handles = None;
        }
    }

    /// Insert a new control point, maintaining x-sorted order.
    pub fn add_point(&mut self, x: f64, y: f64) {
        let pos = self.points.partition_point(|p| p.pos.x < x);
        let handles = if self.curve_type == CurveType::CubicBezier {
            let prev_x = if pos > 0 { self.points[pos - 1].pos.x } else { x };
            let next_x = if pos < self.points.len() { self.points[pos].pos.x } else { x };
            let dx_in = (x - prev_x) * 0.3;
            let dx_out = (next_x - x) * 0.3;
            Some(BezierHandles {
                handle_in: CurvePoint { x: x - dx_in, y },
                handle_out: CurvePoint { x: x + dx_out, y },
            })
        } else {
            None
        };
        self.points.insert(pos, ControlPoint {
            pos: CurvePoint { x, y },
            handles,
        });
    }

    /// Remove a control point by index. Won't remove if only 2 points left.
    pub fn remove_point(&mut self, idx: usize) -> bool {
        if self.points.len() <= 2 || idx >= self.points.len() {
            return false;
        }
        self.points.remove(idx);
        true
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CurveMode {
    Legacy,
    Editable(EditableCurve),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_linear_endpoints() {
        let curve = EditableCurve::default_linear();
        assert_eq!(curve.points.len(), 2);
        assert_eq!(curve.points[0].pos.x, 0.0);
        assert_eq!(curve.points[0].pos.y, 0.0);
        assert_eq!(curve.points[1].pos.x, 1.0);
        assert_eq!(curve.points[1].pos.y, 1.0);
    }

    #[test]
    fn test_sample_weights_linear() {
        let curve = EditableCurve::default_linear();
        let weights = curve.sample_weights(5);
        assert_eq!(weights.len(), 5);
        assert_eq!(weights[0], 0.0);
        assert_eq!(weights[4], 1.0);
        assert!((weights[2] - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_add_remove_point() {
        let mut curve = EditableCurve::default_linear();
        curve.add_point(0.5, 0.5);
        assert_eq!(curve.points.len(), 3);
        assert_eq!(curve.points[1].pos.x, 0.5);

        assert!(curve.remove_point(1));
        assert_eq!(curve.points.len(), 2);

        // Can't remove below 2 points
        assert!(!curve.remove_point(0));
    }

    #[test]
    fn test_ensure_handles() {
        let mut curve = EditableCurve::default_linear();
        curve.curve_type = CurveType::CubicBezier;
        curve.ensure_handles();
        for pt in &curve.points {
            assert!(pt.handles.is_some());
        }
    }
}
