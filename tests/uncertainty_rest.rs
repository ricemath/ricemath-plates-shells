//! Independent analytic checks for the remaining uncertainty forms.
use ricemath_plates_shells::uncertain::{Measured, Uncertain};
use ricemath_plates_shells::{Edge, Float, Plate};
use ricemath_plates_shells::{
    annular_edges::*, circular_offcentre::*, cylinder_edge::*, levy::*, levy_edges::*, navier::*,
};
fn exact(x: f64) -> Measured<f64> {
    Measured::exact(x)
}
fn check<T: Float, const N: usize>(plain: [T; N], result: [Uncertain<T>; N]) {
    for (v, r) in plain.into_iter().zip(result) {
        let v = v.to_f64();
        assert_eq!(v.to_bits(), r.value.to_f64().to_bits());
        let std_dev = r.std_dev.to_f64();
        let expected = (v * 0.01).abs();
        assert!(
            (std_dev - expected).abs() <= 1e-6 * expected.max(1e-20),
            "{} != {}",
            r.std_dev,
            expected
        );
    }
}

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn annular_uniform_edges_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        annular_uniform_edges(
            &p,
            [AnnularEdge::Free, AnnularEdge::Clamped],
            2.0,
            0.4,
            3.0,
            0.7,
        )
        .unwrap(),
        annular_uniform_edges_u(
            &u,
            [AnnularEdge::Free, AnnularEdge::Clamped],
            exact(2.0),
            exact(0.4),
            Measured::new(3.0, 0.03).unwrap(),
            exact(0.7),
        )
        .unwrap(),
    );
}

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn annular_ring_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        annular_ring(
            &p,
            [AnnularEdge::Free, AnnularEdge::Clamped],
            2.0,
            0.4,
            3.0,
            1.0,
            0.7,
        )
        .unwrap(),
        annular_ring_u(
            &u,
            [AnnularEdge::Free, AnnularEdge::Clamped],
            exact(2.0),
            exact(0.4),
            Measured::new(3.0, 0.03).unwrap(),
            exact(1.0),
            exact(0.7),
        )
        .unwrap(),
    );
}

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn circular_offcentre_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        circular_offcentre(&p, Edge::Clamped, 2.0, 3.0, 0.5, [0.8, 0.7], 12).unwrap(),
        circular_offcentre_u(
            &u,
            Edge::Clamped,
            exact(2.0),
            Measured::new(3.0, 0.03).unwrap(),
            exact(0.5),
            [exact(0.8), exact(0.7)],
            12,
        )
        .unwrap(),
    );
}

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn cylinder_edge_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        cylinder_edge(&p, 2.0, [3.0, 0.0], 0.7).unwrap(),
        cylinder_edge_u(
            &u,
            exact(2.0),
            [Measured::new(3.0, 0.03).unwrap(), exact(0.0)],
            exact(0.7),
        )
        .unwrap(),
    );
}

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn levy_simply_supported_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        levy_simply_supported(&p, [2.0, 3.0], 3.0, [0.7, 0.2], 9).unwrap(),
        levy_simply_supported_u(
            &u,
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(0.7), exact(0.2)],
            9,
        )
        .unwrap(),
    );
}

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn levy_clamped_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        levy_clamped(&p, [2.0, 3.0], 3.0, [0.7, 0.2], 9).unwrap(),
        levy_clamped_u(
            &u,
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(0.7), exact(0.2)],
            9,
        )
        .unwrap(),
    );
}

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn levy_edges_uniform_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        levy_edges_uniform(
            &p,
            [LevyEdge::Clamped, LevyEdge::Free],
            [2.0, 3.0],
            3.0,
            [0.7, 0.2],
            9,
        )
        .unwrap(),
        levy_edges_uniform_u(
            &u,
            [LevyEdge::Clamped, LevyEdge::Free],
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(0.7), exact(0.2)],
            9,
        )
        .unwrap(),
    );
}

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn levy_edges_point_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        levy_edges_point(
            &p,
            [LevyEdge::Clamped, LevyEdge::Free],
            [2.0, 3.0],
            3.0,
            [0.9, 0.1],
            [0.7, 0.2],
            9,
        )
        .unwrap(),
        levy_edges_point_u(
            &u,
            [LevyEdge::Clamped, LevyEdge::Free],
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(0.9), exact(0.1)],
            [exact(0.7), exact(0.2)],
            9,
        )
        .unwrap(),
    );
}

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn navier_uniform_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        navier_uniform(&p, [2.0, 3.0], 3.0, [0.7, 0.8], 9).unwrap(),
        navier_uniform_u(
            &u,
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(0.7), exact(0.8)],
            9,
        )
        .unwrap(),
    );
}

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn navier_patch_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        navier_patch(&p, [2.0, 3.0], 3.0, [1.0, 1.5, 0.4, 0.6], [0.7, 0.8], 9).unwrap(),
        navier_patch_u(
            &u,
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(1.0), exact(1.5), exact(0.4), exact(0.6)],
            [exact(0.7), exact(0.8)],
            9,
        )
        .unwrap(),
    );
}

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn navier_point_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        navier_point(&p, [2.0, 3.0], 3.0, [0.9, 1.1], [0.7, 0.8], 9).unwrap(),
        navier_point_u(
            &u,
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(0.9), exact(1.1)],
            [exact(0.7), exact(0.8)],
            9,
        )
        .unwrap(),
    );
}

#[test]
fn annular_uniform_edges_f32_load_derivative_and_nominal_bits() {
    let exact = |x: f32| Measured::exact(x);
    let p = Plate::new(12.0_f32, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        annular_uniform_edges(
            &p,
            [AnnularEdge::Free, AnnularEdge::Clamped],
            2.0,
            0.4,
            3.0,
            0.7,
        )
        .unwrap(),
        annular_uniform_edges_u(
            &u,
            [AnnularEdge::Free, AnnularEdge::Clamped],
            exact(2.0),
            exact(0.4),
            Measured::new(3.0, 0.03).unwrap(),
            exact(0.7),
        )
        .unwrap(),
    );
}

#[test]
fn annular_ring_f32_load_derivative_and_nominal_bits() {
    let exact = |x: f32| Measured::exact(x);
    let p = Plate::new(12.0_f32, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        annular_ring(
            &p,
            [AnnularEdge::Free, AnnularEdge::Clamped],
            2.0,
            0.4,
            3.0,
            1.0,
            0.7,
        )
        .unwrap(),
        annular_ring_u(
            &u,
            [AnnularEdge::Free, AnnularEdge::Clamped],
            exact(2.0),
            exact(0.4),
            Measured::new(3.0, 0.03).unwrap(),
            exact(1.0),
            exact(0.7),
        )
        .unwrap(),
    );
}

#[test]
fn circular_offcentre_f32_load_derivative_and_nominal_bits() {
    let exact = |x: f32| Measured::exact(x);
    let p = Plate::new(12.0_f32, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        circular_offcentre(&p, Edge::Clamped, 2.0, 3.0, 0.5, [0.8, 0.7], 12).unwrap(),
        circular_offcentre_u(
            &u,
            Edge::Clamped,
            exact(2.0),
            Measured::new(3.0, 0.03).unwrap(),
            exact(0.5),
            [exact(0.8), exact(0.7)],
            12,
        )
        .unwrap(),
    );
}

#[test]
fn cylinder_edge_f32_load_derivative_and_nominal_bits() {
    let exact = |x: f32| Measured::exact(x);
    let p = Plate::new(12.0_f32, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        cylinder_edge(&p, 2.0, [3.0, 0.0], 0.7).unwrap(),
        cylinder_edge_u(
            &u,
            exact(2.0),
            [Measured::new(3.0, 0.03).unwrap(), exact(0.0)],
            exact(0.7),
        )
        .unwrap(),
    );
}

#[test]
fn levy_simply_supported_f32_load_derivative_and_nominal_bits() {
    let exact = |x: f32| Measured::exact(x);
    let p = Plate::new(12.0_f32, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        levy_simply_supported(&p, [2.0, 3.0], 3.0, [0.7, 0.2], 9).unwrap(),
        levy_simply_supported_u(
            &u,
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(0.7), exact(0.2)],
            9,
        )
        .unwrap(),
    );
}

#[test]
fn levy_clamped_f32_load_derivative_and_nominal_bits() {
    let exact = |x: f32| Measured::exact(x);
    let p = Plate::new(12.0_f32, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        levy_clamped(&p, [2.0, 3.0], 3.0, [0.7, 0.2], 9).unwrap(),
        levy_clamped_u(
            &u,
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(0.7), exact(0.2)],
            9,
        )
        .unwrap(),
    );
}

#[test]
fn levy_edges_uniform_f32_load_derivative_and_nominal_bits() {
    let exact = |x: f32| Measured::exact(x);
    let p = Plate::new(12.0_f32, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        levy_edges_uniform(
            &p,
            [LevyEdge::Clamped, LevyEdge::Free],
            [2.0, 3.0],
            3.0,
            [0.7, 0.2],
            9,
        )
        .unwrap(),
        levy_edges_uniform_u(
            &u,
            [LevyEdge::Clamped, LevyEdge::Free],
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(0.7), exact(0.2)],
            9,
        )
        .unwrap(),
    );
}

#[test]
fn levy_edges_point_f32_load_derivative_and_nominal_bits() {
    let exact = |x: f32| Measured::exact(x);
    let p = Plate::new(12.0_f32, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        levy_edges_point(
            &p,
            [LevyEdge::Clamped, LevyEdge::Free],
            [2.0, 3.0],
            3.0,
            [0.9, 0.1],
            [0.7, 0.2],
            9,
        )
        .unwrap(),
        levy_edges_point_u(
            &u,
            [LevyEdge::Clamped, LevyEdge::Free],
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(0.9), exact(0.1)],
            [exact(0.7), exact(0.2)],
            9,
        )
        .unwrap(),
    );
}

#[test]
fn navier_uniform_f32_load_derivative_and_nominal_bits() {
    let exact = |x: f32| Measured::exact(x);
    let p = Plate::new(12.0_f32, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        navier_uniform(&p, [2.0, 3.0], 3.0, [0.7, 0.8], 9).unwrap(),
        navier_uniform_u(
            &u,
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(0.7), exact(0.8)],
            9,
        )
        .unwrap(),
    );
}

#[test]
fn navier_patch_f32_load_derivative_and_nominal_bits() {
    let exact = |x: f32| Measured::exact(x);
    let p = Plate::new(12.0_f32, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        navier_patch(&p, [2.0, 3.0], 3.0, [1.0, 1.5, 0.4, 0.6], [0.7, 0.8], 9).unwrap(),
        navier_patch_u(
            &u,
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(1.0), exact(1.5), exact(0.4), exact(0.6)],
            [exact(0.7), exact(0.8)],
            9,
        )
        .unwrap(),
    );
}

#[test]
fn navier_point_f32_load_derivative_and_nominal_bits() {
    let exact = |x: f32| Measured::exact(x);
    let p = Plate::new(12.0_f32, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    check(
        navier_point(&p, [2.0, 3.0], 3.0, [0.9, 1.1], [0.7, 0.8], 9).unwrap(),
        navier_point_u(
            &u,
            [exact(2.0), exact(3.0)],
            Measured::new(3.0, 0.03).unwrap(),
            [exact(0.9), exact(1.1)],
            [exact(0.7), exact(0.8)],
            9,
        )
        .unwrap(),
    );
}
