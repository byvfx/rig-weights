/// Compute weight values for each edge loop.
///
/// Formula: weight(t) = 0.5^(((1-t)/(1-m))^falloff)
/// where t = i/(N-1) and m = midpoint_pct/100.
///
/// Edge 0 is clamped to 0.0, edge N-1 is clamped to 1.0.
pub fn compute_weights(num_edges: usize, midpoint_pct: f64, falloff: f64) -> Vec<f64> {
    if num_edges < 2 {
        return vec![0.0; num_edges];
    }

    let m = (midpoint_pct / 100.0).clamp(0.01, 0.99);
    let n = num_edges;

    (0..n)
        .map(|i| {
            if i == 0 {
                0.0
            } else if i == n - 1 {
                1.0
            } else {
                let t = i as f64 / (n - 1) as f64;
                let exponent = ((1.0 - t) / (1.0 - m)).powf(falloff);
                0.5_f64.powf(exponent)
            }
        })
        .collect()
}

/// Which edge index the midpoint falls on: floor(m * (N-1)).
pub fn highlighted_edge(num_edges: usize, midpoint_pct: f64) -> usize {
    if num_edges < 2 {
        return 0;
    }
    let m = midpoint_pct / 100.0;
    let idx = (m * (num_edges - 1) as f64).floor() as usize;
    idx.min(num_edges - 1)
}

/// Compute weight at any normalized position t in [0,1] (for smooth curve drawing).
pub fn weight_at(t: f64, midpoint_pct: f64, falloff: f64) -> f64 {
    let m = (midpoint_pct / 100.0).clamp(0.01, 0.99);
    let t = t.clamp(0.0, 1.0);
    if t == 0.0 { return 0.0; }
    if t == 1.0 { return 1.0; }
    let exponent = ((1.0 - t) / (1.0 - m)).powf(falloff);
    0.5_f64.powf(exponent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screenshot_values() {
        let weights = compute_weights(8, 85.7, 1.0);
        let expected = [0.000, 0.016, 0.031, 0.063, 0.125, 0.250, 0.500, 1.000];
        assert_eq!(weights.len(), 8);
        for (i, (got, exp)) in weights.iter().zip(expected.iter()).enumerate() {
            let rounded = (got * 1000.0).round() / 1000.0;
            assert!(
                (rounded - exp).abs() < 0.002,
                "Edge {i}: expected {exp}, got {got} (rounded {rounded})"
            );
        }
    }

    #[test]
    fn test_highlighted_edge() {
        assert_eq!(highlighted_edge(8, 85.7), 5);
    }

    #[test]
    fn test_two_edges() {
        let weights = compute_weights(2, 50.0, 1.0);
        assert_eq!(weights, vec![0.0, 1.0]);
    }

    #[test]
    fn test_three_edges_midpoint_50() {
        let weights = compute_weights(3, 50.0, 1.0);
        assert_eq!(weights[0], 0.0);
        assert!((weights[1] - 0.5).abs() < 0.01);
        assert_eq!(weights[2], 1.0);
    }

    #[test]
    fn test_endpoints_always_clamped() {
        for midpoint in [10.0, 50.0, 90.0] {
            for falloff in [0.5, 1.0, 2.0] {
                let weights = compute_weights(10, midpoint, falloff);
                assert_eq!(weights[0], 0.0, "Edge 0 not clamped (mid={midpoint}, f={falloff})");
                assert_eq!(weights[9], 1.0, "Edge 9 not clamped (mid={midpoint}, f={falloff})");
            }
        }
    }

    #[test]
    fn test_monotonically_increasing() {
        for num in [5, 8, 20, 50] {
            for midpoint in [20.0, 50.0, 80.0] {
                let weights = compute_weights(num, midpoint, 1.0);
                for i in 1..weights.len() {
                    assert!(
                        weights[i] >= weights[i - 1],
                        "Not monotonic at edge {i} (N={num}, mid={midpoint}): {} < {}",
                        weights[i],
                        weights[i - 1]
                    );
                }
            }
        }
    }

    #[test]
    fn test_falloff_sharper() {
        // Higher falloff should push interior weights closer to 0
        let w_normal = compute_weights(8, 50.0, 1.0);
        let w_sharp = compute_weights(8, 50.0, 3.0);
        // Edge 1 should be smaller with higher falloff
        assert!(w_sharp[1] < w_normal[1]);
    }

    #[test]
    fn test_falloff_gentler() {
        // Lower falloff should push interior weights closer to 0.5
        let w_normal = compute_weights(8, 50.0, 1.0);
        let w_gentle = compute_weights(8, 50.0, 0.3);
        // Edge 1 should be larger with lower falloff
        assert!(w_gentle[1] > w_normal[1]);
    }

    #[test]
    fn test_weight_at_endpoints() {
        // At t=1, weight is always 1.0 (0.5^0 = 1)
        let w1 = weight_at(1.0, 50.0, 1.0);
        assert!((w1 - 1.0).abs() < 0.001, "weight_at(1) should be 1, got {w1}");

        // At t=0, weight is always 0.0 (clamped)
        let w0 = weight_at(0.0, 85.7, 1.0);
        assert_eq!(w0, 0.0, "weight_at(0) should be exactly 0.0, got {w0}");

        // At t=midpoint, weight = 0.5
        let w_mid = weight_at(0.5, 50.0, 1.0);
        assert!((w_mid - 0.5).abs() < 0.01, "weight_at(midpoint) should be 0.5, got {w_mid}");
    }

    #[test]
    fn test_weight_at_extreme_params() {
        // falloff=0: exponent is always 1, so weight=0.5 for interior points
        assert_eq!(weight_at(0.0, 50.0, 0.0), 0.0);
        assert_eq!(weight_at(1.0, 50.0, 0.0), 1.0);
        let w = weight_at(0.5, 50.0, 0.0);
        assert!((w - 0.5).abs() < 0.01, "falloff=0 at midpoint should be 0.5, got {w}");

        // midpoint_pct=0 (clamped to 0.01 internally)
        assert_eq!(weight_at(0.0, 0.0, 1.0), 0.0);
        assert_eq!(weight_at(1.0, 0.0, 1.0), 1.0);

        // midpoint_pct=100 (clamped to 0.99 internally)
        assert_eq!(weight_at(0.0, 100.0, 1.0), 0.0);
        assert_eq!(weight_at(1.0, 100.0, 1.0), 1.0);
    }
}
