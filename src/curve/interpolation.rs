use super::editable::{ControlPoint, CurveType};

/// Evaluate the curve defined by sorted control points at a given x.
pub fn evaluate(points: &[ControlPoint], curve_type: CurveType, x: f64) -> f64 {
    if points.is_empty() {
        return 0.0;
    }
    if points.len() == 1 {
        return points[0].pos.y;
    }

    // Clamp x to point range
    let x_min = points.first().unwrap().pos.x;
    let x_max = points.last().unwrap().pos.x;
    let x = x.clamp(x_min, x_max);

    // Find which segment x falls in
    let seg = find_segment(points, x);

    match curve_type {
        CurveType::Linear => eval_linear(points, seg, x),
        CurveType::CubicBezier => eval_cubic_bezier(points, seg, x),
        CurveType::CatmullRom => eval_catmull_rom(points, seg, x),
        CurveType::Hermite => eval_hermite(points, seg, x),
    }
}

/// Find the segment index (left point index) for x.
fn find_segment(points: &[ControlPoint], x: f64) -> usize {
    let n = points.len();
    // Binary search for the rightmost point with pos.x <= x
    let idx = points.partition_point(|p| p.pos.x <= x);
    if idx == 0 { 0 } else { (idx - 1).min(n - 2) }
}

// --- Linear ---

fn eval_linear(points: &[ControlPoint], seg: usize, x: f64) -> f64 {
    let p0 = &points[seg];
    let p1 = &points[seg + 1];
    let dx = p1.pos.x - p0.pos.x;
    if dx.abs() < 1e-12 {
        return p0.pos.y;
    }
    let t = (x - p0.pos.x) / dx;
    p0.pos.y + t * (p1.pos.y - p0.pos.y)
}

// --- Cubic Bezier ---

/// Evaluate a cubic bezier segment using the handles.
/// We need to solve x(t) = target_x for parameter t, then compute y(t).
fn eval_cubic_bezier(points: &[ControlPoint], seg: usize, x: f64) -> f64 {
    let p0 = &points[seg];
    let p1 = &points[seg + 1];

    let (h0_out, h1_in) = match (&p0.handles, &p1.handles) {
        (Some(h0), Some(h1)) => (&h0.handle_out, &h1.handle_in),
        // Fallback to linear if handles missing
        _ => return eval_linear(points, seg, x),
    };

    // Bezier control points for x
    let x0 = p0.pos.x;
    let x1 = h0_out.x;
    let x2 = h1_in.x;
    let x3 = p1.pos.x;

    // Bezier control points for y
    let y0 = p0.pos.y;
    let y1 = h0_out.y;
    let y2 = h1_in.y;
    let y3 = p1.pos.y;

    // Solve for t where cubic_bezier_x(t) = x using Newton's method + bisection
    let t = solve_cubic_bezier_t(x0, x1, x2, x3, x);

    // Evaluate y at t
    cubic_bezier_eval(y0, y1, y2, y3, t)
}

/// Evaluate cubic bezier: B(t) = (1-t)^3*p0 + 3*(1-t)^2*t*p1 + 3*(1-t)*t^2*p2 + t^3*p3
fn cubic_bezier_eval(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    let u = 1.0 - t;
    u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3
}

/// Derivative of cubic bezier: B'(t) = 3*(1-t)^2*(p1-p0) + 6*(1-t)*t*(p2-p1) + 3*t^2*(p3-p2)
fn cubic_bezier_deriv(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    let u = 1.0 - t;
    3.0 * u * u * (p1 - p0) + 6.0 * u * t * (p2 - p1) + 3.0 * t * t * (p3 - p2)
}

/// Newton iteration with bisection fallback to solve B_x(t) = target_x.
fn solve_cubic_bezier_t(x0: f64, x1: f64, x2: f64, x3: f64, target_x: f64) -> f64 {
    // Initial guess: linear approximation
    let total_dx = x3 - x0;
    if total_dx.abs() < 1e-12 {
        return 0.5;
    }
    let mut t = ((target_x - x0) / total_dx).clamp(0.0, 1.0);

    // Newton iterations
    for _ in 0..8 {
        let x_at_t = cubic_bezier_eval(x0, x1, x2, x3, t);
        let err = x_at_t - target_x;
        if err.abs() < 1e-10 {
            return t;
        }
        let dx_dt = cubic_bezier_deriv(x0, x1, x2, x3, t);
        if dx_dt.abs() < 1e-12 {
            break;
        }
        t -= err / dx_dt;
        t = t.clamp(0.0, 1.0);
    }

    // Bisection fallback
    let mut lo = 0.0_f64;
    let mut hi = 1.0_f64;
    for _ in 0..50 {
        let mid = (lo + hi) * 0.5;
        let x_mid = cubic_bezier_eval(x0, x1, x2, x3, mid);
        if (x_mid - target_x).abs() < 1e-12 {
            return mid;
        }
        if x_mid < target_x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) * 0.5
}

// --- Catmull-Rom ---

fn eval_catmull_rom(points: &[ControlPoint], seg: usize, x: f64) -> f64 {
    let n = points.len();
    let p0 = &points[seg];
    let p1 = &points[seg + 1];

    let dx = p1.pos.x - p0.pos.x;
    if dx.abs() < 1e-12 {
        return p0.pos.y;
    }
    let t = (x - p0.pos.x) / dx;

    // Tangents: (p[i+1] - p[i-1]) / 2 scaled by segment length
    let m0 = catmull_tangent(points, seg, n) * dx;
    let m1 = catmull_tangent(points, seg + 1, n) * dx;

    hermite_interp(p0.pos.y, p1.pos.y, m0, m1, t)
}

fn catmull_tangent(points: &[ControlPoint], i: usize, n: usize) -> f64 {
    if n < 2 {
        return 0.0;
    }
    if i == 0 {
        // One-sided
        let dx = points[1].pos.x - points[0].pos.x;
        if dx.abs() < 1e-12 { return 0.0; }
        (points[1].pos.y - points[0].pos.y) / dx
    } else if i == n - 1 {
        // One-sided
        let dx = points[n - 1].pos.x - points[n - 2].pos.x;
        if dx.abs() < 1e-12 { return 0.0; }
        (points[n - 1].pos.y - points[n - 2].pos.y) / dx
    } else {
        let dx = points[i + 1].pos.x - points[i - 1].pos.x;
        if dx.abs() < 1e-12 { return 0.0; }
        (points[i + 1].pos.y - points[i - 1].pos.y) / dx
    }
}

// --- Hermite (Fritsch-Carlson monotone) ---

fn eval_hermite(points: &[ControlPoint], seg: usize, x: f64) -> f64 {
    let p0 = &points[seg];
    let p1 = &points[seg + 1];

    let dx = p1.pos.x - p0.pos.x;
    if dx.abs() < 1e-12 {
        return p0.pos.y;
    }
    let t = (x - p0.pos.x) / dx;

    let tangents = monotone_tangents(points);
    let m0 = tangents[seg] * dx;
    let m1 = tangents[seg + 1] * dx;

    hermite_interp(p0.pos.y, p1.pos.y, m0, m1, t)
}

/// Fritsch-Carlson monotone tangent computation.
fn monotone_tangents(points: &[ControlPoint]) -> Vec<f64> {
    let n = points.len();
    if n < 2 {
        return vec![0.0; n];
    }

    // Compute secants (delta_k = (y[k+1] - y[k]) / (x[k+1] - x[k]))
    let mut deltas: Vec<f64> = Vec::with_capacity(n - 1);
    for i in 0..n - 1 {
        let dx = points[i + 1].pos.x - points[i].pos.x;
        if dx.abs() < 1e-12 {
            deltas.push(0.0);
        } else {
            deltas.push((points[i + 1].pos.y - points[i].pos.y) / dx);
        }
    }

    // Initial tangents (average of adjacent secants)
    let mut tangents = vec![0.0; n];
    tangents[0] = deltas[0];
    tangents[n - 1] = deltas[n - 2];
    for i in 1..n - 1 {
        tangents[i] = (deltas[i - 1] + deltas[i]) * 0.5;
    }

    // Fritsch-Carlson: clamp tangents to ensure monotonicity
    for i in 0..n - 1 {
        if deltas[i].abs() < 1e-12 {
            // Flat segment: zero tangents at both ends
            tangents[i] = 0.0;
            tangents[i + 1] = 0.0;
        } else {
            let alpha = tangents[i] / deltas[i];
            let beta = tangents[i + 1] / deltas[i];
            // Restrict to circle of radius 3
            let s = alpha * alpha + beta * beta;
            if s > 9.0 {
                let tau = 3.0 / s.sqrt();
                tangents[i] = tau * alpha * deltas[i];
                tangents[i + 1] = tau * beta * deltas[i];
            }
        }
    }

    tangents
}

/// Evaluate many x values at once, precomputing tangents for Hermite/CatmullRom.
/// `xs` must be sorted. Returns corresponding y values.
pub fn evaluate_many(points: &[ControlPoint], curve_type: CurveType, xs: &[f64]) -> Vec<f64> {
    if points.is_empty() {
        return vec![0.0; xs.len()];
    }
    if points.len() == 1 {
        return vec![points[0].pos.y; xs.len()];
    }

    let x_min = points.first().unwrap().pos.x;
    let x_max = points.last().unwrap().pos.x;

    // Precompute tangents for Hermite
    let tangents = if curve_type == CurveType::Hermite {
        Some(monotone_tangents(points))
    } else {
        None
    };

    xs.iter()
        .map(|&x| {
            let x = x.clamp(x_min, x_max);
            let seg = find_segment(points, x);
            match curve_type {
                CurveType::Linear => eval_linear(points, seg, x),
                CurveType::CubicBezier => eval_cubic_bezier(points, seg, x),
                CurveType::CatmullRom => eval_catmull_rom(points, seg, x),
                CurveType::Hermite => {
                    let tans = tangents.as_ref().unwrap();
                    eval_hermite_with_tangents(points, seg, x, tans)
                }
            }
        })
        .collect()
}

fn eval_hermite_with_tangents(points: &[ControlPoint], seg: usize, x: f64, tangents: &[f64]) -> f64 {
    let p0 = &points[seg];
    let p1 = &points[seg + 1];
    let dx = p1.pos.x - p0.pos.x;
    if dx.abs() < 1e-12 {
        return p0.pos.y;
    }
    let t = (x - p0.pos.x) / dx;
    let m0 = tangents[seg] * dx;
    let m1 = tangents[seg + 1] * dx;
    hermite_interp(p0.pos.y, p1.pos.y, m0, m1, t)
}

/// Cubic Hermite basis: H(t) using tangent values m0, m1
fn hermite_interp(y0: f64, y1: f64, m0: f64, m1: f64, t: f64) -> f64 {
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    h00 * y0 + h10 * m0 + h01 * y1 + h11 * m1
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::editable::{ControlPoint, CurvePoint, CurveType};

    fn make_linear_points() -> Vec<ControlPoint> {
        vec![
            ControlPoint { pos: CurvePoint { x: 0.0, y: 0.0 }, handles: None },
            ControlPoint { pos: CurvePoint { x: 1.0, y: 1.0 }, handles: None },
        ]
    }

    fn make_three_points() -> Vec<ControlPoint> {
        vec![
            ControlPoint { pos: CurvePoint { x: 0.0, y: 0.0 }, handles: None },
            ControlPoint { pos: CurvePoint { x: 0.5, y: 0.8 }, handles: None },
            ControlPoint { pos: CurvePoint { x: 1.0, y: 1.0 }, handles: None },
        ]
    }

    #[test]
    fn test_linear_two_points() {
        let pts = make_linear_points();
        for i in 0..=10 {
            let x = i as f64 / 10.0;
            let y = evaluate(&pts, CurveType::Linear, x);
            assert!((y - x).abs() < 1e-10, "Linear: at x={x}, got y={y}");
        }
    }

    #[test]
    fn test_linear_three_points() {
        let pts = make_three_points();
        let y = evaluate(&pts, CurveType::Linear, 0.25);
        // Between (0,0) and (0.5,0.8): t=0.5, y = 0 + 0.5*0.8 = 0.4
        assert!((y - 0.4).abs() < 1e-10, "got {y}");
    }

    #[test]
    fn test_catmull_rom_endpoints() {
        let pts = make_linear_points();
        let y0 = evaluate(&pts, CurveType::CatmullRom, 0.0);
        let y1 = evaluate(&pts, CurveType::CatmullRom, 1.0);
        assert!((y0 - 0.0).abs() < 1e-10);
        assert!((y1 - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_catmull_rom_passes_through_points() {
        let pts = make_three_points();
        let y = evaluate(&pts, CurveType::CatmullRom, 0.5);
        assert!((y - 0.8).abs() < 1e-10, "CatmullRom at x=0.5: expected 0.8, got {y}");
    }

    #[test]
    fn test_hermite_monotone() {
        // Points that rise monotonically: result should also be monotonic
        let pts = vec![
            ControlPoint { pos: CurvePoint { x: 0.0, y: 0.0 }, handles: None },
            ControlPoint { pos: CurvePoint { x: 0.3, y: 0.1 }, handles: None },
            ControlPoint { pos: CurvePoint { x: 0.7, y: 0.9 }, handles: None },
            ControlPoint { pos: CurvePoint { x: 1.0, y: 1.0 }, handles: None },
        ];
        let mut prev_y = -1.0;
        for i in 0..=100 {
            let x = i as f64 / 100.0;
            let y = evaluate(&pts, CurveType::Hermite, x);
            assert!(
                y >= prev_y - 1e-10,
                "Hermite not monotone at x={x}: {y} < {prev_y}"
            );
            prev_y = y;
        }
    }

    #[test]
    fn test_hermite_passes_through_points() {
        let pts = make_three_points();
        let y = evaluate(&pts, CurveType::Hermite, 0.5);
        assert!((y - 0.8).abs() < 1e-10, "Hermite at x=0.5: expected 0.8, got {y}");
    }

    #[test]
    fn test_linear_two_points_identity() {
        // For 2-point linear (0,0)->(1,1), CatmullRom/Hermite should also be identity
        let pts = make_linear_points();
        for curve_type in [CurveType::CatmullRom, CurveType::Hermite] {
            for i in 0..=10 {
                let x = i as f64 / 10.0;
                let y = evaluate(&pts, curve_type, x);
                assert!(
                    (y - x).abs() < 1e-10,
                    "{curve_type:?} 2-point identity: at x={x}, got y={y}"
                );
            }
        }
    }
}
