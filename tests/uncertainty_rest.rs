//! Independent analytic checks for the remaining uncertainty forms.
mod common;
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
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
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

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn annular_ring_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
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

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn circular_offcentre_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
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

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn cylinder_edge_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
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

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn levy_simply_supported_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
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

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn levy_clamped_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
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

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn levy_edges_uniform_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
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

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn levy_edges_point_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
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

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn navier_uniform_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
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

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn navier_patch_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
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

// Given a linear load response, when only its load is measured, then sigma = |response/load| sigma_load.
#[test]
fn navier_point_load_derivative_and_nominal_bits() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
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

// Given independent material errors, when deflection is propagated, then its E^-1 h^-3 derivatives combine.
#[test]
fn material_deviations_combine_analytic_derivatives() {
    let plate = Plate::new_u(
        Measured::new(12.0, 0.02).unwrap(),
        Measured::new(1.0, 0.001).unwrap(),
        exact(0.3),
    )
    .unwrap();
    let [w, ..] = navier_uniform_u(
        &plate,
        [exact(2.0), exact(3.0)],
        exact(3.0),
        [exact(0.7), exact(0.8)],
        9,
    )
    .unwrap();
    let expected = w.value.abs() * (0.02_f64 / 12.0).hypot(0.003);
    assert!((w.std_dev / expected - 1.0).abs() < 1e-6);
}

// Given a shear jump at the ring, when its radius is uncertain, then no finite slope is returned.
#[test]
fn ring_seam_is_unavailable_but_exact_inputs_preserve_the_nominal() {
    let plate = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    let edges = [AnnularEdge::Free, AnnularEdge::Clamped];
    let out = annular_ring_u(
        &plate,
        edges,
        exact(2.0),
        exact(0.4),
        exact(3.0),
        exact(1.0),
        Measured::new(1.0, 0.01).unwrap(),
    );
    assert!(matches!(
        out,
        Err(ricemath_plates_shells::uncertain::UncertainError::Unavailable(_))
    ));
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let nominal = annular_ring(&p, edges, 2.0, 0.4, 3.0, 1.0, 1.0).unwrap();
    let out = annular_ring_u(
        &plate,
        edges,
        exact(2.0),
        exact(0.4),
        exact(3.0),
        exact(1.0),
        exact(1.0),
    )
    .unwrap();
    for (v, u) in nominal.into_iter().zip(out) {
        assert_eq!(v.to_bits(), u.value.to_bits());
        assert_eq!(u.std_dev, 0.0);
        assert!(u.warning.is_none());
    }
}

// Given a domain edge, when the evaluation position has uncertainty, then a finite one-sided slope warns.
#[test]
fn boundary_position_warns_and_plain_errors_are_preserved() {
    use ricemath_plates_shells::uncertain::{UncertainError, WarningKind};
    let plate = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    let out = cylinder_edge_u(
        &plate,
        exact(2.0),
        [exact(3.0), exact(1.0)],
        Measured::new(0.0, 0.001).unwrap(),
    )
    .unwrap();
    assert!(out.iter().all(|v| {
        v.warning
            .is_some_and(|w| w.kind == WarningKind::NearLimit && w.input == "x")
    }));
    assert!(out.iter().all(|v| v.std_dev.is_finite()));
    let err = navier_uniform_u(
        &plate,
        [exact(2.0), exact(3.0)],
        exact(3.0),
        [exact(0.7), exact(0.8)],
        0,
    )
    .unwrap_err();
    assert!(matches!(
        err,
        UncertainError::Plain(ricemath_plates_shells::Error::InvalidInput { name: "terms", .. })
    ));
}

// Given the original cylinder fixtures, when the nominal function is replayed, then its reference bounds still hold.
#[test]
fn original_cylinder_fixtures_keep_their_bounds() {
    common::replay::<f64, _>("cylinder_edge", "-", |c| {
        Ok(cylinder_edge(&c.plate::<f64>()?, c.arg(3), [c.arg(4), c.arg(5)], c.arg(6))?.to_vec())
    });
}

// Given a linear load response, when only the top pressure is measured, then nominal bits equal the plain result and sigma is finite.
#[test]
fn levy_edges_hydrostatic_nominal_bits_and_std_dev() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let u = Plate::new_u(exact(12.0), exact(1.0), exact(0.3)).unwrap();
    let plain = levy_edges_hydrostatic(
        &p,
        [LevyEdge::Clamped, LevyEdge::Free],
        [2.0, 3.0],
        [0.0, 1.0],
        [0.7, 0.2],
        9,
    )
    .unwrap();
    let with = levy_edges_hydrostatic_u(
        &u,
        [LevyEdge::Clamped, LevyEdge::Free],
        [exact(2.0), exact(3.0)],
        [exact(0.0), Measured::new(1.0, 0.01).unwrap()],
        [exact(0.7), exact(0.2)],
        9,
    )
    .unwrap();
    let uniform_like = levy_edges_hydrostatic(
        &p,
        [LevyEdge::Clamped, LevyEdge::Free],
        [2.0, 3.0],
        [0.0, 1.01],
        [0.7, 0.2],
        9,
    )
    .unwrap();
    for i in 0..4 {
        assert_eq!(with[i].value.to_bits(), plain[i].to_bits());
        // The response is linear in q_hi, so sigma = |dR/dq| * 0.01.
        let want = (uniform_like[i] - plain[i]).abs();
        assert!((with[i].std_dev - want).abs() <= 1e-6 * want.max(1e-300) + 1e-12 * plain[i].abs());
    }
}
