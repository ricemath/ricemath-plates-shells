//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_plates_shells::annular_edges::{AnnularEdge, annular_ring, annular_uniform_edges};
use ricemath_plates_shells::circular_offcentre::circular_offcentre;
use ricemath_plates_shells::convergence::{series_sum_aitken, series_sum_st};
use ricemath_plates_shells::levy_edges::{
    LevyEdge, levy_edges_hydrostatic, levy_edges_point, levy_edges_uniform,
};
use ricemath_plates_shells::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn plate_and_circular_plates() {
    sweeps! {
        // name(argument = good value, ...) => call;
        plate_new(e = 2.1e11, h = 0.01, nu = 0.3) => Plate::new(e, h, nu);
        circular_uniform(e = 2.1e11, h = 0.01, nu = 0.3, a = 1.0, q = 1000.0, r = 0.4) =>
            Plate::new(e, h, nu).and_then(|p| circular_uniform(&p, Edge::Clamped, a, q, r));
        circular_point(e = 2.1e11, h = 0.01, nu = 0.3, a = 1.0, p = 1000.0, r = 0.4) =>
            Plate::new(e, h, nu).and_then(|pl| circular_point(&pl, Edge::SimplySupported, a, p, r));
        circular_patch(e = 2.1e11, h = 0.01, nu = 0.3, a = 1.0, q = 1000.0, c = 0.5, r = 0.4) =>
            Plate::new(e, h, nu).and_then(|p| circular_patch(&p, Edge::Clamped, a, q, c, r));
        circular_offcentre(e = 2.1e11, h = 0.01, nu = 0.3, a = 1.0, p = 1000.0, c = 0.3, r = 0.4, t = 0.2) =>
            Plate::new(e, h, nu).and_then(|pl| circular_offcentre(&pl, Edge::Clamped, a, p, c, [r, t], 12));
    }
}

#[test]
fn annular_plates() {
    sweeps! {
        annular_uniform(e = 2.1e11, h = 0.01, nu = 0.3, a = 1.0, b = 0.1, q = 1000.0, r = 0.4) =>
            Plate::new(e, h, nu).and_then(|p| annular_uniform(&p, Edge::Clamped, a, b, q, r));
        annular_inner_load(e = 2.1e11, h = 0.01, nu = 0.3, a = 1.0, b = 0.1, p = 1000.0, r = 0.4) =>
            Plate::new(e, h, nu).and_then(|pl| annular_inner_load(&pl, Edge::SimplySupported, a, b, p, r));
        annular_uniform_edges(e = 2.1e11, h = 0.01, nu = 0.3, a = 1.0, b = 0.1, q = 1000.0, r = 0.4) =>
            Plate::new(e, h, nu).and_then(|p| {
                annular_uniform_edges(&p, [AnnularEdge::Free, AnnularEdge::Clamped], a, b, q, r)
            });
        annular_ring(e = 2.1e11, h = 0.01, nu = 0.3, a = 1.0, b = 0.1, p = 1000.0, c = 0.5, r = 0.4) =>
            Plate::new(e, h, nu).and_then(|pl| {
                annular_ring(&pl, [AnnularEdge::Clamped, AnnularEdge::Free], a, b, p, c, r)
            });
    }
}

#[test]
fn rectangular_plates() {
    sweeps! {
        navier_uniform(e = 2.1e11, h = 0.01, nu = 0.3, a = 2.0, b = 3.0, q = 1000.0, x = 0.4, y = 0.3) =>
            Plate::new(e, h, nu).and_then(|p| navier_uniform(&p, [a, b], q, [x, y], 5));
        navier_patch(e = 2.1e11, h = 0.01, nu = 0.3, a = 2.0, b = 3.0, q = 1000.0, xi = 0.8, eta = 1.0, u = 0.4, v = 0.5, x = 0.4, y = 0.3) =>
            Plate::new(e, h, nu).and_then(|p| navier_patch(&p, [a, b], q, [xi, eta, u, v], [x, y], 5));
        navier_point(e = 2.1e11, h = 0.01, nu = 0.3, a = 2.0, b = 3.0, p = 1000.0, xi = 0.8, eta = 1.0, x = 0.4, y = 0.3) =>
            Plate::new(e, h, nu).and_then(|pl| navier_point(&pl, [a, b], p, [xi, eta], [x, y], 5));
        levy_simply_supported(e = 2.1e11, h = 0.01, nu = 0.3, a = 2.0, b = 3.0, q = 1000.0, x = 0.4, y = 0.3) =>
            Plate::new(e, h, nu).and_then(|p| levy_simply_supported(&p, [a, b], q, [x, y], 5));
        levy_clamped(e = 2.1e11, h = 0.01, nu = 0.3, a = 2.0, b = 3.0, q = 1000.0, x = 0.4, y = 0.3) =>
            Plate::new(e, h, nu).and_then(|p| levy_clamped(&p, [a, b], q, [x, y], 5));
        levy_edges_uniform(e = 2.1e11, h = 0.01, nu = 0.3, a = 2.0, b = 3.0, q = 1000.0, x = 0.4, y = 0.3) =>
            Plate::new(e, h, nu).and_then(|p| {
                levy_edges_uniform(&p, [LevyEdge::Clamped; 2], [a, b], q, [x, y], 5)
            });
        levy_edges_hydrostatic(e = 2.1e11, h = 0.01, nu = 0.3, a = 2.0, b = 3.0, q = 1000.0, q1 = 500.0, x = 0.4, y = 0.3) =>
            Plate::new(e, h, nu).and_then(|p| {
                levy_edges_hydrostatic(&p, [LevyEdge::SimplySupported; 2], [a, b], [q, q1], [x, y], 5)
            });
        levy_edges_point(e = 2.1e11, h = 0.01, nu = 0.3, a = 2.0, b = 3.0, p = 1000.0, xi = 0.8, eta = 0.5, x = 0.4, y = 0.3) =>
            Plate::new(e, h, nu).and_then(|pl| {
                levy_edges_point(&pl, [LevyEdge::Clamped; 2], [a, b], p, [xi, eta], [x, y], 5)
            });
    }
}

#[test]
fn shells() {
    sweeps! {
        sphere_pressure(p = 1000.0, radius = 0.4) => sphere_pressure(p, radius);
        cylinder_pressure(p = 1000.0, radius = 0.4) => cylinder_pressure(p, radius);
        cone_pressure(p = 1000.0, alpha = 0.4, r0 = 1.0) => cone_pressure(p, alpha, r0);
        ellipsoid_pressure(p = 1000.0, a = 1.0, b = 2.0, phi = 0.4) => ellipsoid_pressure(p, a, b, phi);
        torus_pressure(p = 1000.0, a = 1.0, r0 = 3.0, phi = 0.4) => torus_pressure(p, a, r0, phi);
        spherical_dome_weight(g = 1000.0, radius = 1.0, phi = 0.4) => spherical_dome_weight(g, radius, phi);
        spherical_dome_snow(s = 1000.0, radius = 1.0, phi = 0.4) => spherical_dome_snow(s, radius, phi);
        conical_roof_weight(g = 1000.0, alpha = 0.4, s = 1.0) => conical_roof_weight(g, alpha, s);
        cylinder_edge(e = 2.1e11, h = 0.01, nu = 0.3, radius = 1.0, m0 = 1000.0, q0 = 500.0, x = 0.4) =>
            Plate::new(e, h, nu).and_then(|p| cylinder_edge(&p, radius, [m0, q0], x));
    }
}

#[test]
fn convergence_helpers() {
    sweeps! {
        series_sum_st(tol = 1e-10, ratio = 1.0) =>
            series_sum_st(50, tol, |k| ratio * 0.5_f64.powi(i32::try_from(k).unwrap_or(0)));
        series_sum_aitken(tol = 1e-10, ratio = 1.0) =>
            series_sum_aitken(50, tol, |k| ratio * 0.5_f64.powi(i32::try_from(k).unwrap_or(0)));
    }
}

#[test]
fn whole_numbers_and_wrong_sizes() {
    let plate = Plate::new(2.1e11, 0.01, 0.3).unwrap();
    for terms in [0, 1, 2] {
        let name = format!("terms={terms}");
        run(&name, &[], || {
            navier_uniform(&plate, [2.0, 3.0], 1000.0, [0.4, 0.3], terms)
        });
        run(&name, &[], || {
            levy_clamped(&plate, [2.0, 3.0], 1000.0, [0.4, 0.3], terms)
        });
        run(&name, &[], || {
            circular_offcentre(&plate, Edge::Clamped, 1.0, 1.0, 0.3, [0.4, 0.2], terms)
        });
    }
    for max in [0, 1, 2, 3] {
        run("series_sum_st", &[], || {
            series_sum_st(max, 1e-9, |_| 1.0_f64)
        });
        run("series_sum_aitken", &[], || {
            series_sum_aitken(max, 1e-9, |_| 1.0_f64)
        });
    }
    // A permitted NaN: none of the plain functions documents NaN as an input or a result.
    assert!(batch_kernel().len() < 64);
}
