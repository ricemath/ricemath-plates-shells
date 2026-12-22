//! Given annular loads and edge pairs, verify references, equilibrium and input errors.

mod common;

use common::Case;
use ricemath_plates_shells::{
    AnnularEdge, Edge, Error, Float, Plate, annular_uniform_edges, annular_ring,
};

fn legacy<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let outer = if c.edge() == Edge::Clamped {
        AnnularEdge::Clamped
    } else {
        AnnularEdge::SimplySupported
    };
    Ok(annular_uniform_edges(&c.plate()?, [AnnularEdge::Free, outer],
        c.arg(3), c.arg(4), c.arg(5), c.arg(6))?.to_vec())
}

#[test]
fn given_existing_cases_when_generalized_then_same_within_original_bounds() {
    for method in ["ss", "clamped"] {
        common::replay::<f64, _>("annular_uniform", method, legacy);
        common::replay::<f32, _>("annular_uniform", method, legacy);
    }
}

#[test]
fn given_ring_when_crossing_load_then_continuous_bending_and_shear_jump() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let edges = [AnnularEdge::Clamped, AnnularEdge::Free];
    let left = annular_ring(&plate, edges, 1.0, 0.2, 3.0, 0.6, 0.6 - 1e-9).unwrap();
    let right = annular_ring(&plate, edges, 1.0, 0.2, 3.0, 0.6, 0.6).unwrap();
    for (l, r) in left.iter().zip(right).take(4) {
        assert!((l - r).abs() < 1e-7);
    }
    assert!((right[4] - left[4] + 3.0 / (2.0 * core::f64::consts::PI * 0.6)).abs() < 1e-7);
}
