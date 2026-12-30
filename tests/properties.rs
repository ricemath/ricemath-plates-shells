//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_plates_shells::annular_edges::{AnnularEdge, annular_uniform_edges};
use ricemath_plates_shells::circular_offcentre::circular_offcentre;
use ricemath_plates_shells::convergence::{series_sum_aitken, series_sum_st};
use ricemath_plates_shells::levy_edges::{LevyEdge, levy_edges_uniform};
use ricemath_plates_shells::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// Compares with a relative tolerance, plus a floor for values that are zero by symmetry.
fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs() + 1e-300,
        "{what}: {got:e}, not {want:e}"
    );
}

fn close_all(what: &str, got: &[f64], want: &[f64], tolerance: f64) {
    assert_eq!(got.len(), want.len(), "{what}: length");
    let scale = want.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    for (g, w) in got.iter().zip(want) {
        assert!(
            (g - w).abs() <= tolerance * scale + 1e-300,
            "{what}: {got:?}, not {want:?}"
        );
    }
}

fn plate(e: f64, h: f64, nu: f64) -> Plate<f64> {
    Plate::new(e, h, nu).unwrap()
}

fn scaled(values: &[f64], factor: f64) -> Vec<f64> {
    values.iter().map(|v| v * factor).collect()
}

#[test]
fn plate_stiffness_is_the_flexural_rigidity() {
    law(
        1,
        [(1.0e9, 4.0e11), (0.001, 0.1), (-0.5, 0.5)],
        |[e, h, nu]| {
            let p = plate(e, h, nu);
            close("D", p.d, e * h * h * h / (12.0 * (1.0 - nu * nu)), 1e-12);
        },
    );
}

#[test]
fn circular_results_are_linear_in_the_load_and_inverse_in_stiffness() {
    law(
        2,
        [
            (1.0e9, 4.0e11),
            (0.005, 0.05),
            (0.0, 0.45),
            (0.5, 3.0),
            (1.0e2, 1.0e5),
            (0.05, 0.95),
        ],
        |[e, h, nu, a, q, f]| {
            let r = f * a;
            let one = circular_uniform(&plate(e, h, nu), Edge::Clamped, a, q, r).unwrap();
            let two = circular_uniform(&plate(e, h, nu), Edge::Clamped, a, 2.0 * q, r).unwrap();
            close_all("load scale", &two, &scaled(&one, 2.0), 1e-12);
            let stiff = circular_uniform(&plate(2.0 * e, h, nu), Edge::Clamped, a, q, r).unwrap();
            close("deflection scale", stiff[0], one[0] / 2.0, 1e-12);
            let point = circular_point(&plate(e, h, nu), Edge::SimplySupported, a, q, r).unwrap();
            let double =
                circular_point(&plate(e, h, nu), Edge::SimplySupported, a, 2.0 * q, r).unwrap();
            close_all("point load scale", &double, &scaled(&point, 2.0), 1e-12);
            let off =
                circular_offcentre(&plate(e, h, nu), Edge::Clamped, a, q, 0.3 * a, [r, 0.7], 12)
                    .unwrap();
            let off2 = circular_offcentre(
                &plate(e, h, nu),
                Edge::Clamped,
                a,
                2.0 * q,
                0.3 * a,
                [r, 0.7],
                12,
            )
            .unwrap();
            close_all("off centre scale", &off2, &scaled(&off, 2.0), 1e-12);
        },
    );
}

#[test]
fn annular_results_are_linear_in_the_load() {
    law(
        3,
        [
            (1.0e9, 4.0e11),
            (0.005, 0.05),
            (0.5, 3.0),
            (0.05, 0.4),
            (1.0e2, 1.0e5),
            (0.0, 1.0),
        ],
        |[e, h, a, bf, q, f]| {
            let b = bf * a;
            let r = b + f * (a - b);
            let p = plate(e, h, 0.3);
            let one = annular_uniform(&p, Edge::Clamped, a, b, q, r).unwrap();
            let two = annular_uniform(&p, Edge::Clamped, a, b, -2.0 * q, r).unwrap();
            close_all("load scale", &two, &scaled(&one, -2.0), 1e-12);
            let edges = [AnnularEdge::Free, AnnularEdge::Clamped];
            let first = annular_uniform_edges(&p, edges, a, b, q, r).unwrap();
            let second = annular_uniform_edges(&p, edges, a, b, 3.0 * q, r).unwrap();
            close_all("edge load scale", &second, &scaled(&first, 3.0), 1e-12);
            let load = annular_inner_load(&p, Edge::SimplySupported, a, b, q, r).unwrap();
            let half = annular_inner_load(&p, Edge::SimplySupported, a, b, 0.5 * q, r).unwrap();
            close_all("inner load scale", &half, &scaled(&load, 0.5), 1e-12);
        },
    );
}

#[test]
fn rectangular_plates_are_symmetric_and_linear() {
    law(
        4,
        [
            (1.0e9, 4.0e11),
            (0.005, 0.05),
            (1.0, 4.0),
            (1.0, 4.0),
            (1.0e2, 1.0e5),
            (0.1, 0.9),
            (0.1, 0.9),
        ],
        |[e, h, a, b, q, fx, fy]| {
            let p = plate(e, h, 0.3);
            let w = |q: f64, x: f64, y: f64| navier_uniform(&p, [a, b], q, [x, y], 9).unwrap();
            let base = w(q, fx * a, fy * b);
            // A mirror flips the sign of the twisting moment only.
            let flip = |v: [f64; 4]| [v[0], v[1], v[2], -v[3]];
            close_all("mirror in x", &flip(w(q, a - fx * a, fy * b)), &base, 1e-9);
            close_all("mirror in y", &flip(w(q, fx * a, b - fy * b)), &base, 1e-9);
            close_all(
                "load scale",
                &w(2.0 * q, fx * a, fy * b),
                &scaled(&base, 2.0),
                1e-12,
            );
            let levy = levy_simply_supported(&p, [a, b], q, [fx * a, (fy - 0.5) * b], 9).unwrap();
            let levy2 =
                levy_simply_supported(&p, [a, b], 4.0 * q, [fx * a, (fy - 0.5) * b], 9).unwrap();
            close_all("levy scale", &levy2, &scaled(&levy, 4.0), 1e-12);
            let clamped = levy_clamped(&p, [a, b], q, [fx * a, (fy - 0.5) * b], 9).unwrap();
            let clamped2 = levy_clamped(&p, [a, b], 4.0 * q, [fx * a, (fy - 0.5) * b], 9).unwrap();
            close_all("clamped scale", &clamped2, &scaled(&clamped, 4.0), 1e-12);
            let edges = [LevyEdge::Clamped; 2];
            let e1 = levy_edges_uniform(&p, edges, [a, b], q, [fx * a, (fy - 0.5) * b], 9).unwrap();
            let e2 = levy_edges_uniform(&p, edges, [a, b], 4.0 * q, [fx * a, (fy - 0.5) * b], 9)
                .unwrap();
            close_all("edges scale", &e2, &scaled(&e1, 4.0), 1e-12);
            let pt = navier_point(&p, [a, b], q, [0.5 * a, 0.5 * b], [fx * a, fy * b], 9).unwrap();
            let pt2 =
                navier_point(&p, [a, b], 2.0 * q, [0.5 * a, 0.5 * b], [fx * a, fy * b], 9).unwrap();
            close_all("point scale", &pt2, &scaled(&pt, 2.0), 1e-12);
        },
    );
}

#[test]
fn membrane_forces_follow_the_closed_forms() {
    law(5, [(1.0, 1.0e6), (0.1, 10.0), (0.1, 1.4)], |[p, r, phi]| {
        let sphere = sphere_pressure(p, r).unwrap();
        close("sphere", sphere[0], p * r / 2.0, 1e-12);
        close("sphere equal", sphere[1], sphere[0], 1e-12);
        let cylinder = cylinder_pressure(p, r).unwrap();
        let (low, high) = (cylinder[0].min(cylinder[1]), cylinder[0].max(cylinder[1]));
        close("hoop is twice axial", high, 2.0 * low, 1e-12);
        let ball = ellipsoid_pressure(p, r, r, phi).unwrap();
        close_all("equal semi-axes", &ball, &sphere, 1e-12);
    });
}

#[test]
fn dome_and_cylinder_edge_results_are_linear_in_the_load() {
    law(
        6,
        [
            (1.0, 1.0e4),
            (0.5, 10.0),
            (0.1, 1.4),
            (1.0e9, 4.0e11),
            (0.003, 0.05),
        ],
        |[g, r, phi, e, h]| {
            let weight = spherical_dome_weight(g, r, phi).unwrap();
            let double = spherical_dome_weight(2.0 * g, r, phi).unwrap();
            close_all("dome weight", &double, &scaled(&weight, 2.0), 1e-12);
            let snow = spherical_dome_snow(g, r, phi).unwrap();
            let snow2 = spherical_dome_snow(3.0 * g, r, phi).unwrap();
            close_all("dome snow", &snow2, &scaled(&snow, 3.0), 1e-12);
            let roof = conical_roof_weight(g, phi, r).unwrap();
            let roof2 = conical_roof_weight(2.0 * g, phi, r).unwrap();
            close_all("roof", &roof2, &scaled(&roof, 2.0), 1e-12);
            let p = plate(e, h, 0.3);
            let a = cylinder_edge(&p, r, [g, 0.0], 0.3 * r).unwrap();
            let b = cylinder_edge(&p, r, [0.0, g], 0.3 * r).unwrap();
            let both = cylinder_edge(&p, r, [g, g], 0.3 * r).unwrap();
            let sum: Vec<f64> = a.iter().zip(&b).map(|(x, y)| x + y).collect();
            close_all("superposition", &both, &sum, 1e-11);
        },
    );
}

#[test]
fn series_sums_match_the_geometric_closed_form() {
    law(7, [(0.1, 0.6), (0.5, 4.0)], |[ratio, first]| {
        let want = first / (1.0 - ratio);
        let term = |k: u32| first * ratio.powi(i32::try_from(k).unwrap());
        let (sum, _) = series_sum_st(200, 1e-12, term).unwrap();
        close("small term stop", sum, want, 1e-10);
        let (sum, _) = series_sum_aitken(200, 1e-12, term).unwrap();
        close("aitken", sum, want, 1e-10);
    });
}
