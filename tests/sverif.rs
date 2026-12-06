//! SVERIF 2: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`) and the checks of
//! `docs/sverif/dod.md` that had no test. Route O bound: `k * eps * scale`, the columns of the row.
mod common;

use ricemath_plates_shells::*;

type R<T> = Result<Vec<T>, Error>;

fn call<T: Float>(f: &str, edge: Edge, a: &[f64]) -> R<T> {
    let v = |i: usize| T::from_f64(a[i]);
    let pl = || Plate::new(v(0), v(1), v(2));
    let n = a.len();
    let terms = format!("{}", a[n - 1]).parse().unwrap_or(0);
    let at = || [v(n - 3), v(n - 2)];
    let sz = || [v(3), v(4)];
    Ok(match f {
        "plate" => {
            let p = pl()?;
            vec![p.d]
        }
        "circular_uniform" => circular_uniform(&pl()?, edge, v(3), v(4), v(5))?.to_vec(),
        "circular_point" => circular_point(&pl()?, edge, v(3), v(4), v(5))?.to_vec(),
        "circular_patch" => circular_patch(&pl()?, edge, v(3), v(4), v(5), v(6))?.to_vec(),
        "annular_uniform" => annular_uniform(&pl()?, edge, v(3), v(4), v(5), v(6))?.to_vec(),
        "annular_inner_load" => annular_inner_load(&pl()?, edge, v(3), v(4), v(5), v(6))?.to_vec(),
        "navier_uniform" => navier_uniform(&pl()?, sz(), v(5), at(), terms)?.to_vec(),
        "navier_patch" => {
            navier_patch(&pl()?, sz(), v(5), [v(6), v(7), v(8), v(9)], at(), terms)?.to_vec()
        }
        "navier_point" => navier_point(&pl()?, sz(), v(5), [v(6), v(7)], at(), terms)?.to_vec(),
        "levy_simply_supported" => levy_simply_supported(&pl()?, sz(), v(5), at(), terms)?.to_vec(),
        "levy_clamped" => levy_clamped(&pl()?, sz(), v(5), at(), terms)?.to_vec(),
        "sphere_pressure" => sphere_pressure(v(0), v(1))?.to_vec(),
        "cylinder_pressure" => cylinder_pressure(v(0), v(1))?.to_vec(),
        "cone_pressure" => cone_pressure(v(0), v(1), v(2))?.to_vec(),
        "ellipsoid_pressure" => ellipsoid_pressure(v(0), v(1), v(2), v(3))?.to_vec(),
        "torus_pressure" => torus_pressure(v(0), v(1), v(2), v(3))?.to_vec(),
        "spherical_dome_weight" => spherical_dome_weight(v(0), v(1), v(2))?.to_vec(),
        "spherical_dome_snow" => spherical_dome_snow(v(0), v(1), v(2))?.to_vec(),
        "conical_roof_weight" => conical_roof_weight(v(0), v(1), v(2))?.to_vec(),
        "cylinder_edge" => cylinder_edge(&pl()?, v(3), [v(4), v(5)], v(6))?.to_vec(),
        _ => panic!("unknown function {f}"),
    })
}

/// Replays the rows of one type; returns (rows, x rows). Fails with the list of bad rows.
fn fresh<T: Float>(ty: &str) -> (usize, usize) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let first = text.lines().next().unwrap();
    assert!(
        first.starts_with("# generator: tools/sverif/fresh_points.py "),
        "{first}"
    );
    let eps = T::EPSILON.to_f64();
    let (mut rows, mut xrows, mut bad) = (0, 0, Vec::new());
    for l in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        if f[0] != ty {
            continue;
        }
        let a: Vec<f64> = f[3].split(',').map(|s| s.parse().unwrap()).collect();
        let edge = if f[2] == "ss" {
            Edge::SimplySupported
        } else {
            Edge::Clamped
        };
        let (idx, o, sc, k): (usize, f64, f64, f64) = (
            f[4].parse().unwrap(),
            f[5].parse().unwrap(),
            f[6].parse().unwrap(),
            f[7].parse().unwrap(),
        );
        rows += 1;
        let y = match call::<T>(f[1], edge, &a) {
            Ok(v) => v[idx].to_f64(),
            Err(e) => {
                bad.push(format!("{l}: {e:?}"));
                continue;
            }
        };
        let bound = k * eps * sc;
        if y.is_nan() || (y - o).abs() > bound {
            bad.push(format!(
                "{} {} {:?} i{idx}: got {y:e} oracle {o:e} bound {bound:e}",
                f[1], f[2], a
            ));
        }
        if f[8] != "-" {
            xrows += 1;
            let x: f64 = f[8].parse().unwrap();
            if (y - x).abs() > bound + (x - o).abs() {
                bad.push(format!(
                    "route X {} {:?} i{idx}: got {y:e} x {x:e}",
                    f[1], a
                ));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} of {rows} rows failed:\n{}",
        bad.len(),
        bad.join("\n")
    );
    (rows, xrows)
}

#[test]
fn fresh_points_f64() {
    let (r, x) = fresh::<f64>("f64");
    assert!(r > 1000 && x > 100);
}

#[test]
fn fresh_points_f32() {
    let (r, x) = fresh::<f32>("f32");
    assert!(r > 1000 && x > 100);
}

#[test]
fn shared_replay_helper_runs() {
    // Uses the helpers of tests/common: D of Plate::new against the fixture rows.
    let r = common::replay::<f64, _>("plate", "-", |c| c.plate::<f64>().map(|p| vec![p.d]));
    assert!(r.rows > 0 && common::PLAN.len() == 25);
}

fn name_of(e: Error) -> &'static str {
    match e {
        Error::InvalidInput { name, .. } => name,
        _ => "other",
    }
}

#[test]
fn nan_names_each_argument_in_order() {
    // D3.1, D3.3
    let n = f64::NAN;
    assert_eq!(name_of(sphere_pressure(n, 1.0).unwrap_err()), "p");
    assert_eq!(name_of(sphere_pressure(1.0, n).unwrap_err()), "radius");
    assert_eq!(name_of(sphere_pressure(n, n).unwrap_err()), "p");
    assert_eq!(
        name_of(ellipsoid_pressure(1.0, 1.0, 1.0, n).unwrap_err()),
        "phi"
    );
    assert_eq!(
        name_of(cone_pressure(1.0, f64::INFINITY, 1.0).unwrap_err()),
        "alpha"
    );
    assert_eq!(
        name_of(spherical_dome_snow(1.0, f64::NEG_INFINITY, 1.0).unwrap_err()),
        "radius"
    );
}

#[test]
fn plate_new_edges() {
    // D3.4, D3.5
    assert!(Plate::new(1.0, 1.0, 0.5).is_ok() && Plate::new(1.0, 1.0, 0.0).is_ok());
    for (e, h, nu) in [
        (0.0, 1.0, 0.3),
        (1.0, 0.0, 0.3),
        (1.0, 1.0, -1.0),
        (1.0, 1.0, 0.51),
        (f64::INFINITY, 1.0, 0.3),
    ] {
        assert!(Plate::new(e, h, nu).is_err(), "{e} {h} {nu}");
    }
    assert!(Plate::new(1e30_f32, 1e10, 0.3).is_err());
}

#[test]
fn membrane_ranges() {
    // D3.19, D3.23, D3.24, D4.19
    assert!(cone_pressure(1.0, 0.0, 1.0).is_ok());
    assert!(cone_pressure(1.0, core::f64::consts::FRAC_PI_2, 1.0).is_err());
    assert!(
        conical_roof_weight(1.0, 0.5, 0.0).is_ok() && conical_roof_weight(1.0, 0.5, -1.0).is_err()
    );
    assert!(spherical_dome_snow(1.0, 1.0, core::f64::consts::FRAC_PI_2).is_ok());
    assert!(spherical_dome_snow(1.0, 1.0, 1.6).is_err());
    let s = sphere_pressure(3.0, 2.0).unwrap();
    let e = ellipsoid_pressure(3.0, 2.0, 2.0, 0.7).unwrap();
    assert!((s[0] - e[0]).abs() < 1e-12 && (s[1] - e[1]).abs() < 1e-12);
    let p = Plate::new(2e11, 0.01, 0.3).unwrap();
    let far = cylinder_edge(&p, 1.0, [1.0, 1.0], 100.0).unwrap();
    assert!(far.iter().all(|v| v.is_finite()));
}

#[test]
fn dome_weight_sign_change() {
    // D3.26: N_theta changes sign at cos(phi) = (sqrt 5 - 1) / 2
    let phi0 = (((5.0_f64).sqrt() - 1.0) / 2.0).acos();
    let lo = spherical_dome_weight(1.0, 1.0, phi0 - 0.01).unwrap()[1];
    let hi = spherical_dome_weight(1.0, 1.0, phi0 + 0.01).unwrap()[1];
    assert!(lo * hi < 0.0, "{lo} {hi}");
}

#[test]
fn patch_with_full_radius_equals_uniform() {
    // D3.10
    let p = Plate::new(2e11, 0.02, 0.3).unwrap();
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        let u = circular_uniform(&p, edge, 1.5, 1e4, 0.6).unwrap();
        let q = circular_patch(&p, edge, 1.5, 1e4, 1.5, 0.6).unwrap();
        for i in 0..5 {
            assert!(
                (u[i] - q[i]).abs() <= 1e-9 * (u[i].abs() + 1e-12),
                "{i} {u:?} {q:?}"
            );
        }
    }
}

#[test]
fn terms_zero_and_navier_levy_ranges() {
    // D3.13, D3.14, D3.16
    let p = Plate::new(2e11, 0.02, 0.3).unwrap();
    assert_eq!(
        name_of(navier_uniform(&p, [2.0, 3.0], 1.0, [1.0, 1.0], 0).unwrap_err()),
        "terms"
    );
    assert_eq!(
        name_of(levy_clamped(&p, [2.0, 3.0], 1.0, [1.0, 0.0], 0).unwrap_err()),
        "terms"
    );
    let w = navier_uniform(&p, [2.0, 3.0], 1.0, [0.0, 1.0], 5).unwrap();
    assert!(w[0].abs() < 1e-30 && w[1].abs() < 1e-12);
    assert!(levy_simply_supported(&p, [2.0, 3.0], 1.0, [2.0, 1.5], 5).is_ok());
    assert!(levy_simply_supported(&p, [2.0, 3.0], 1.0, [1.0, 1.6], 5).is_err());
}

fn close(actual: f64, expected: f64, scale: f64, tolerance: f64) {
    assert!(actual.is_finite() && expected.is_finite());
    assert!(
        (actual - expected).abs() <= tolerance * scale,
        "got {actual:e}, expected {expected:e}, scale {scale:e}, tolerance {tolerance:e}"
    );
}

fn load_indices(function: &str) -> Vec<usize> {
    match function {
        "circular_uniform" | "circular_point" | "circular_patch" => vec![4],
        "cylinder_edge" => vec![4, 5],
        "annular_uniform"
        | "annular_inner_load"
        | "navier_uniform"
        | "navier_patch"
        | "navier_point"
        | "levy_simply_supported"
        | "levy_clamped" => vec![5],
        _ => vec![0],
    }
}

fn load_properties<T: Float>(ty: &str) {
    // Given each fresh load, when doubled or zeroed, then every component scales (D4.1,
    // D4.22). Use the row's cancellation scale and bound, not relative error near zero.
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let mut functions = std::collections::BTreeSet::new();
    for line in text.lines().filter(|l| l.starts_with(ty)) {
        let f: Vec<_> = line.split('\t').collect();
        if f[1] == "plate" || f[4] != "0" {
            continue;
        }
        functions.insert(f[1]);
        let args: Vec<f64> = f[3].split(',').map(|v| v.parse().unwrap()).collect();
        let edge = if f[2] == "ss" {
            Edge::SimplySupported
        } else {
            Edge::Clamped
        };
        let original = call::<T>(f[1], edge, &args).unwrap();
        let mut doubled = args.clone();
        let mut zero = args.clone();
        for i in load_indices(f[1]) {
            doubled[i] *= 2.0;
            zero[i] = 0.0;
        }
        let twice = call::<T>(f[1], edge, &doubled).unwrap();
        let none = call::<T>(f[1], edge, &zero).unwrap();
        for ((a, b), z) in original.iter().zip(&twice).zip(&none) {
            // Powers of two commute with the linear operations, including cancellation.
            close(
                b.to_f64(),
                2.0 * a.to_f64(),
                a.to_f64().abs(),
                16.0 * T::EPSILON.to_f64(),
            );
            assert_eq!(z.to_f64(), 0.0, "{} {args:?}", f[1]);
        }
        // D4.2: positive transverse loads give nonnegative deflection.
        if f[1].starts_with("circular_")
            || f[1].starts_with("annular_")
            || f[1].starts_with("navier_")
            || f[1].starts_with("levy_")
        {
            let load = args[load_indices(f[1])[0]];
            assert!(original[0].to_f64() * load >= 0.0, "{} {args:?}", f[1]);
        }
    }
    assert_eq!(functions.len(), 19);
}

#[test]
fn every_function_is_linear_in_load_and_zero_load_vanishes() {
    load_properties::<f64>("f64");
    load_properties::<f32>("f32");
}

#[test]
fn circular_centre_ratio_edges_and_shear() {
    // Given both supports, when centre and rim are evaluated, then D4.3--D4.5 hold.
    for nu in [-0.3, 0.0, 0.3, 0.49] {
        let p = Plate::new(12.0, 1.0, nu).unwrap();
        let ss = circular_uniform(&p, Edge::SimplySupported, 2.0, 3.0, 0.0).unwrap();
        let cl = circular_uniform(&p, Edge::Clamped, 2.0, 3.0, 0.0).unwrap();
        close(
            ss[0] / cl[0],
            (5.0 + nu) / (1.0 + nu),
            8.0,
            32.0 * f64::EPSILON,
        );
        for edge in [Edge::SimplySupported, Edge::Clamped] {
            for rim in [
                circular_uniform(&p, edge, 2.0, 3.0, 2.0).unwrap(),
                circular_point(&p, edge, 2.0, 3.0, 2.0).unwrap(),
                circular_patch(&p, edge, 2.0, 3.0, 0.7, 2.0).unwrap(),
                annular_uniform(&p, edge, 2.0, 0.4, 3.0, 2.0).unwrap(),
                annular_inner_load(&p, edge, 2.0, 0.4, 3.0, 2.0).unwrap(),
            ] {
                close(rim[0], 0.0, 3.0 * 16.0 / p.d, 64.0 * f64::EPSILON);
                if edge == Edge::Clamped {
                    close(rim[1], 0.0, 3.0 * 8.0 / p.d, 64.0 * f64::EPSILON);
                }
            }
            for r in [0.0, 0.4, 1.3, 2.0] {
                let qr = circular_uniform(&p, edge, 2.0, 3.0, r).unwrap()[4];
                close(
                    2.0 * core::f64::consts::PI * r * qr,
                    -3.0 * core::f64::consts::PI * r * r,
                    40.0,
                    16.0 * f64::EPSILON,
                );
            }
        }
    }
}

#[test]
fn annular_free_edge_and_small_hole_limit() {
    // D4.6--D4.7: the inner edge carries no moment; shear balances the applied load.
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        for b in [0.01, 0.4, 0.99] {
            let uniform = annular_uniform(&p, edge, 1.0, b, 3.0, b).unwrap();
            let inner = annular_inner_load(&p, edge, 1.0, b, 3.0, b).unwrap();
            close(uniform[2], 0.0, 3.0, 256.0 * f64::EPSILON);
            close(inner[2], 0.0, 3.0, 256.0 * f64::EPSILON);
            close(uniform[4], 0.0, 3.0, 16.0 * f64::EPSILON);
            close(
                inner[4],
                -3.0 / (2.0 * core::f64::consts::PI * b),
                3.0 / b,
                32.0 * f64::EPSILON,
            );
        }
        let solid = circular_uniform(&p, edge, 1.0, 3.0, 0.6).unwrap();
        let mut previous = f64::INFINITY;
        for b in [0.1, 0.01, 0.001, 0.0001] {
            let hole = annular_uniform(&p, edge, 1.0, b, 3.0, 0.6).unwrap();
            let error = (hole[0] - solid[0]).abs();
            assert!(error < previous);
            previous = error;
        }
        close(previous, 0.0, solid[0].abs(), 1e-5);
    }
}

#[test]
fn shrinking_patch_approaches_point_load() {
    // D4.8: keep total force fixed as the loaded disk shrinks, away from the centre.
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        let point = circular_point(&p, edge, 1.0, 3.0, 0.6).unwrap();
        let mut previous = [f64::INFINITY; 4];
        for c in [0.1, 0.01, 0.001] {
            let q = 3.0 / (core::f64::consts::PI * c * c);
            let patch = circular_patch(&p, edge, 1.0, q, c, 0.6).unwrap();
            for i in 0..4 {
                let error = (patch[i] - point[i]).abs();
                assert!(error < previous[i]);
                previous[i] = error;
            }
            close(patch[4], point[4], point[4].abs(), 32.0 * f64::EPSILON);
        }
        for i in 0..4 {
            close(previous[i], 0.0, point[i].abs(), 1e-5);
        }
    }
}

#[test]
fn navier_symmetry_full_patch_and_point_edge_moments() {
    // Given a square, when reflected/transposed or loaded over its whole area,
    // then the equivalent sums agree (D4.9--D4.10, D4.14, D4.30).
    for nu in [0.0, 0.3] {
        let p = Plate::new(12.0, 1.0, nu).unwrap();
        for terms in [6, 25] {
            let a = navier_uniform(&p, [2.0, 2.0], 3.0, [0.6, 0.8], terms).unwrap();
            let t = navier_uniform(&p, [2.0, 2.0], 3.0, [0.8, 0.6], terms).unwrap();
            let r = navier_uniform(&p, [2.0, 2.0], 3.0, [1.4, 0.8], terms).unwrap();
            let patch =
                navier_patch(&p, [2.0, 2.0], 3.0, [1.0, 1.0, 2.0, 2.0], [0.6, 0.8], terms).unwrap();
            for i in 0..4 {
                close(a[i], patch[i], 12.0, 128.0 * f64::EPSILON);
                close(
                    a[i],
                    if i == 3 { -r[i] } else { r[i] },
                    12.0,
                    128.0 * f64::EPSILON,
                );
            }
            for (i, j) in [(0, 0), (1, 2), (2, 1), (3, 3)] {
                close(a[i], t[j], 12.0, 128.0 * f64::EPSILON);
            }
            let centre = navier_uniform(&p, [2.0, 2.0], 3.0, [1.0, 1.0], terms).unwrap();
            close(centre[1], centre[2], 12.0, 128.0 * f64::EPSILON);
            for v in [0.0, 2.0] {
                let x = navier_point(&p, [2.0, 2.0], 3.0, [0.7, 0.9], [v, 0.8], terms).unwrap();
                let y = navier_point(&p, [2.0, 2.0], 3.0, [0.7, 0.9], [0.6, v], terms).unwrap();
                close(x[1], 0.0, 3.0, 256.0 * f64::EPSILON);
                close(y[2], 0.0, 3.0, 256.0 * f64::EPSILON);
            }
        }
    }
}

#[test]
fn navier_2001_terms_agrees_with_levy_and_converges() {
    // D4.11, D4.13. Levy's y is measured from the midline, Navier's from an edge.
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    for b in [1.0, 2.0] {
        for at in [[0.5, b / 2.0], [0.3, 0.4 * b]] {
            let reference =
                levy_simply_supported(&p, [1.0, b], 3.0, [at[0], at[1] - b / 2.0], 2001).unwrap();
            let fine = navier_uniform(&p, [1.0, b], 3.0, at, 2001).unwrap();
            close(fine[0], reference[0], reference[0].abs(), 1e-6);
            // Moment convergence is slower: here the 2001-term tail is below 1e-6.
            close(fine[1], reference[1], reference[1].abs(), 1e-6);
            let mut previous = [f64::INFINITY; 2];
            for terms in [5, 10, 20, 40] {
                let sum = navier_uniform(&p, [1.0, b], 3.0, at, terms).unwrap();
                let errors = [
                    (sum[0] - fine[0]).abs() / fine[0].abs(),
                    (sum[1] - fine[1]).abs() / fine[1].abs(),
                ];
                assert!(errors[0] < errors[1]);
                if at[0] > 0.4 {
                    assert!(
                        errors[0] < previous[0] && errors[1] < previous[1],
                        "{b} {terms} {errors:?} {previous:?}"
                    );
                }
                previous = errors;
            }
        }
    }
}

#[test]
fn levy_reflection_edges_strip_and_centre_partial_sums() {
    // D4.15--D4.18. At the centre sin(m*pi/2) alternates: lower partial
    // sums increase and upper partial sums decrease, bracketing the limit.
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    for solve in [levy_simply_supported, levy_clamped] {
        let a = solve(&p, [1.0, 2.0], 3.0, [0.3, 0.4], 41).unwrap();
        let b = solve(&p, [1.0, 2.0], 3.0, [0.3, -0.4], 41).unwrap();
        for i in 0..4 {
            close(
                a[i],
                if i == 3 { -b[i] } else { b[i] },
                3.0,
                64.0 * f64::EPSILON,
            );
        }
        for y in [-1.0, 1.0] {
            close(
                solve(&p, [1.0, 2.0], 3.0, [0.3, y], 41).unwrap()[0],
                0.0,
                3.0 / p.d,
                128.0 * f64::EPSILON,
            );
        }
        let strip = 5.0 * 3.0 / (384.0 * p.d);
        close(
            solve(&p, [1.0, 20.0], 3.0, [0.5, 0.0], 201).unwrap()[0],
            strip,
            strip,
            1e-6,
        );
        let limit = solve(&p, [1.0, 2.0], 3.0, [0.5, 0.0], 201).unwrap()[0];
        let (mut lower, mut upper) = (0.0, f64::INFINITY);
        for terms in [3, 7, 11, 15] {
            let lo = solve(&p, [1.0, 2.0], 3.0, [0.5, 0.0], terms).unwrap()[0];
            let hi = solve(&p, [1.0, 2.0], 3.0, [0.5, 0.0], terms + 2).unwrap()[0];
            assert!(lower < lo && lo < limit && limit < hi && hi < upper);
            (lower, upper) = (lo, hi);
        }
    }
    let ss = levy_simply_supported(&p, [1.0, 2.0], 3.0, [0.5, 0.0], 41).unwrap()[0];
    let cl = levy_clamped(&p, [1.0, 2.0], 3.0, [0.5, 0.0], 41).unwrap()[0];
    assert!(0.0 < cl && cl < ss);
}

#[test]
fn shells_satisfy_laplace_and_cap_equilibrium() {
    // D4.20--D4.21: radii from meridian geometry, pressure resultant from projected area.
    let pi = core::f64::consts::PI;
    let pressure = 3.0;
    for (a, b) in [(2.0_f64, 1.0_f64), (1.0, 2.0)] {
        for phi in [0.3_f64, 0.8, 1.3] {
            let g = ((a * phi.sin()).powi(2) + (b * phi.cos()).powi(2)).sqrt();
            let r = a * a * phi.sin() / g;
            let r1 = a * a * b * b / g.powi(3);
            let r2 = r / phi.sin();
            let n = ellipsoid_pressure(pressure, a, b, phi).unwrap();
            close(
                n[0] / r1 + n[1] / r2,
                pressure,
                pressure,
                64.0 * f64::EPSILON,
            );
            close(
                2.0 * pi * r * n[0] * phi.sin(),
                pressure * pi * r * r,
                pressure * pi * r * r,
                64.0 * f64::EPSILON,
            );
        }
    }
    for phi in [0.3_f64, 0.8, 1.3] {
        let (a, r0) = (1.0, 3.0);
        let r = r0 + a * phi.sin();
        let n = torus_pressure(pressure, a, r0, phi).unwrap();
        close(
            n[0] / a + n[1] * phi.sin() / r,
            pressure,
            pressure,
            64.0 * f64::EPSILON,
        );
        close(
            2.0 * pi * r * n[0] * phi.sin(),
            pressure * pi * (r - r0) * (r + r0),
            pressure * pi * r * r,
            64.0 * f64::EPSILON,
        );
    }
}

#[test]
fn dome_cap_weight_snow_and_roof_distance() {
    // D4.23--D4.25: gravity balances cap area; snow has constant meridian force.
    let (g, radius) = (3.0, 2.0);
    for phi in [0.1_f64, 0.7, 1.4, 2.8] {
        let n = spherical_dome_weight(g, radius, phi).unwrap();
        let area = 2.0 * core::f64::consts::PI * radius * radius * (1.0 - phi.cos());
        close(
            2.0 * core::f64::consts::PI * radius * phi.sin().powi(2) * n[0],
            -g * area,
            g * area,
            128.0 * f64::EPSILON,
        );
    }
    for phi in [0.0_f64, 0.7, core::f64::consts::FRAC_PI_2] {
        let snow = spherical_dome_snow(g, radius, phi).unwrap();
        close(snow[0], -g * radius / 2.0, g * radius, 32.0 * f64::EPSILON);
        close(
            snow[1],
            -g * radius * (2.0 * phi).cos() / 2.0,
            g * radius,
            32.0 * f64::EPSILON,
        );
    }
    let zero = conical_roof_weight(g, 0.4, 0.0).unwrap();
    assert!(zero.iter().all(|v| *v == 0.0));
    let a = conical_roof_weight(g, 0.4, 0.7).unwrap();
    let b = conical_roof_weight(g, 0.4, 1.4).unwrap();
    for i in 0..2 {
        close(b[i], 2.0 * a[i], a[i].abs(), 32.0 * f64::EPSILON);
    }
}

#[test]
fn cylinder_edge_boundary_decay_and_superposition() {
    // D4.26--D4.28: boundary resultants, periodic exponential envelope, two-load sum.
    let p = Plate::new(12.0, 0.2, 0.3).unwrap();
    let radius = 2.0;
    let beta = (3.0 * (1.0 - p.nu * p.nu) / (radius * radius * p.h * p.h))
        .sqrt()
        .sqrt();
    let period = 2.0 * core::f64::consts::PI / beta;
    let decay = (-2.0 * core::f64::consts::PI).exp();
    for loads in [[2.0, 0.0], [0.0, 3.0], [2.0, 3.0], [-2.0, 3.0]] {
        let edge = cylinder_edge(&p, radius, loads, 0.0).unwrap();
        close(edge[2], loads[0], 5.0, 32.0 * f64::EPSILON);
        close(edge[3], loads[1], 5.0, 32.0 * f64::EPSILON);
        for x in [0.1, 0.3, 0.9] {
            let base = cylinder_edge(&p, radius, loads, x).unwrap();
            let next = cylinder_edge(&p, radius, loads, x + period).unwrap();
            let moment = cylinder_edge(&p, radius, [loads[0], 0.0], x).unwrap();
            let shear = cylinder_edge(&p, radius, [0.0, loads[1]], x).unwrap();
            for i in 0..4 {
                close(next[i], decay * base[i], decay * base[i].abs(), 1e-11);
                close(
                    base[i],
                    moment[i] + shear[i],
                    moment[i].abs() + shear[i].abs(),
                    128.0 * f64::EPSILON,
                );
            }
        }
    }
}

fn scaled_geometry(function: &str, args: &[f64], s: f64) -> Vec<f64> {
    let mut a = args.to_vec();
    a[1] *= s; // h; E and nu unchanged, hence D scales as s^3.
    match function {
        "circular_uniform" | "circular_point" | "circular_patch" => {
            a[3] *= s;
            for v in &mut a[5..] {
                *v *= s;
            }
            if function == "circular_point" {
                a[4] *= s * s;
            }
        }
        "annular_uniform" | "annular_inner_load" => {
            for i in [3, 4, 6] {
                a[i] *= s;
            }
            if function == "annular_inner_load" {
                a[5] *= s * s;
            }
        }
        _ => {
            for i in [3, 4] {
                a[i] *= s;
            }
            let end = a.len() - 1;
            for v in &mut a[6..end] {
                *v *= s;
            }
            if function == "navier_point" {
                a[5] *= s * s;
            }
        }
    }
    a
}

#[test]
fn plate_functions_obey_length_dimensions() {
    // D4.29: geometrically similar plates, unchanged pressure and E, lengths doubled:
    // w -> 2w, slope unchanged, M -> 4M, Q -> 2Q. Total point forces scale by 4.
    let mut functions = std::collections::BTreeSet::new();
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|l| l.starts_with("f64"))
    {
        let f: Vec<_> = line.split('\t').collect();
        if f[4] != "0"
            || !(f[1].starts_with("circular_")
                || f[1].starts_with("annular_")
                || f[1].starts_with("navier_")
                || f[1].starts_with("levy_"))
        {
            continue;
        }
        functions.insert(f[1]);
        let args: Vec<f64> = f[3].split(',').map(|v| v.parse().unwrap()).collect();
        let edge = if f[2] == "ss" {
            Edge::SimplySupported
        } else {
            Edge::Clamped
        };
        let base = call::<f64>(f[1], edge, &args).unwrap();
        let scaled = call::<f64>(f[1], edge, &scaled_geometry(f[1], &args, 2.0)).unwrap();
        let factors: &[f64] = if base.len() == 5 {
            &[2.0, 1.0, 4.0, 4.0, 2.0]
        } else {
            &[2.0, 4.0, 4.0, 4.0]
        };
        for ((a, b), factor) in base.iter().zip(&scaled).zip(factors) {
            close(*b, factor * a, (factor * a).abs(), 128.0 * f64::EPSILON);
        }
    }
    assert_eq!(functions.len(), 10);
}

// Independent boundary-value solve at 60 decimal digits. Decimal is in Python's standard
// library, so this check needs no oracle packages at gate time and writes no fixture.
const ANNULAR_DECIMAL: &str = r"
import decimal
import sys
D = decimal.Decimal
decimal.getcontext().prec = 60

def solve(matrix, rhs):
    rows = [list(row) + [value] for row, value in zip(matrix, rhs)]
    n = len(rows)
    for col in range(n):
        pivot = max(range(col, n), key=lambda i: abs(rows[i][col]))
        rows[col], rows[pivot] = rows[pivot], rows[col]
        divisor = rows[col][col]
        rows[col] = [x / divisor for x in rows[col]]
        for i in range(n):
            if i != col:
                factor = rows[i][col]
                rows[i] = [x - factor*y for x, y in zip(rows[i], rows[col])]
    return [row[-1] for row in rows]

def ops(r, d, nu):
    # Derivatives of 1, r^2, ln(r), r^2 ln(r), r^4.
    log = r.ln()
    w = [D(1), r*r, log, r*r*log, r**4]
    slope = [D(0), 2*r, 1/r, r*(2*log+1), 4*r**3]
    second = [D(0), D(2), -1/r**2, 2*log+3, 12*r*r]
    third = [D(0), D(0), 2/r**3, 2/r, 24*r]
    mr = [-d*(v + nu*u/r) for u, v in zip(slope, second)]
    mt = [-d*(u/r + nu*v) for u, v in zip(slope, second)]
    qr = [-d*(t + v/r - u/r**2) for u, v, t in zip(slope, second, third)]
    return [w, slope, mr, mt, qr]

for line in sys.stdin:
    cells = line.rstrip().split('\t')
    if len(cells) != 9 or cells[1] != 'annular_uniform':
        continue
    e, h, nu, a, b, q, r = [D.from_float(float(v)) for v in cells[3].split(',')]
    d = e*h**3 / (12*(1-nu*nu))
    outer, inner = ops(a, d, nu), ops(b, d, nu)
    conditions = [inner[2], inner[4], outer[0], outer[1 if cells[2] == 'clamped' else 2]]
    particular = q/(64*d)
    constants = solve([v[:4] for v in conditions], [-v[4]*particular for v in conditions])
    result = [sum(v*c for v, c in zip(row, constants)) + row[4]*particular for row in ops(r, d, nu)]
    # Route O is the integrated slope, a separate two-constant solution in rho.
    beta, rho = b/a, r/a
    rhs = [-(3+nu)*beta**2 + 4*beta**2*((1+nu)*beta.ln()+1),
           -D(1) if cells[2] == 'clamped' else -(3+nu)+4*beta**2]
    matrix = [[1+nu, -(1-nu)/beta**2],
              [D(1), D(1)] if cells[2] == 'clamped' else [1+nu, -(1-nu)]]
    c1, c2 = solve(matrix, rhs)
    log, om = rho.ln(), 1-rho*rho
    k = q*a**3/(16*d)
    o = [-a*k*((1-rho**4)/4 + beta**2*om + 2*beta**2*rho**2*log + c1*om/2 - c2*log),
         k*(rho**3 - 4*beta**2*rho*log + c1*rho + c2/rho),
         -q*a*a/16*((3+nu)*rho**2 - 4*beta**2*((1+nu)*log+1) + (1+nu)*c1 - (1-nu)*c2/rho**2),
         -q*a*a/16*((1+3*nu)*rho**2 - 4*beta**2*((1+nu)*log+nu) + (1+nu)*c1 + (1-nu)*c2/rho**2),
         -q*a*(rho*rho-beta*beta)/(2*rho)]
    index = int(cells[4])
    scale = D(cells[6])
    assert abs(o[index]-result[index]) <= D('1e-25')*scale, cells
    eps = D(2)**(-52 if cells[0] == 'f64' else -23)
    assert abs(o[index]-D(cells[5])) <= eps*scale, cells
    print('\t'.join([*cells[:5], str(result[index]), cells[6], cells[7]]))
";

#[test]
fn annular_fresh_route_s_and_route_o_agree_at_sixty_digits() {
    // Given every fresh annular uniform case in both types, when independently solved
    // from the biharmonic basis, then O/S agree to 1e-25 and Rust meets the row bound
    // against S (D2.5, D2.21). The oracle process never calls the crate.
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new("python3")
        .args(["-I", "-c", ANNULAR_DECIMAL])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let input: String = include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|l| l.contains("\tannular_uniform\t"))
        .fold(String::new(), |mut text, line| {
            text.push_str(line);
            text.push('\n');
            text
        });
    let mut stdin = child.stdin.take().unwrap();
    let output = std::thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(input.as_bytes()).unwrap());
        let output = child.wait_with_output().unwrap();
        writer.join().unwrap();
        output
    });
    assert!(output.status.success(), "decimal boundary solve failed");
    let text = String::from_utf8(output.stdout).unwrap();
    let mut rows = 0;
    for line in text.lines() {
        let cells: Vec<_> = line.split('\t').collect();
        let args: Vec<f64> = cells[3].split(',').map(|v| v.parse().unwrap()).collect();
        let edge = if cells[2] == "ss" {
            Edge::SimplySupported
        } else {
            Edge::Clamped
        };
        let index: usize = cells[4].parse().unwrap();
        let (value, eps) = if cells[0] == "f64" {
            (
                call::<f64>(cells[1], edge, &args).unwrap()[index],
                f64::EPSILON,
            )
        } else {
            (
                f64::from(call::<f32>(cells[1], edge, &args).unwrap()[index]),
                f64::from(f32::EPSILON),
            )
        };
        let reference = cells[5].parse().unwrap();
        let scale: f64 = cells[6].parse().unwrap();
        let k: f64 = cells[7].parse().unwrap();
        close(value, reference, scale, k * eps);
        rows += 1;
    }
    assert_eq!(rows, 240);
}

#[test]
fn square_centre_matches_independent_many_term_decimal_sum() {
    // D4.12: compute the 2001-term oracle at 60 digits; no tabulated constant.
    // At the centre sin(m*pi/2) is exactly +/-1, so the oracle needs no trig library.
    let script = r"
from decimal import Decimal as D, getcontext
getcontext().prec = 60

def atan_inverse(n):
    x = D(1)/n
    power, total = x, x
    for k in range(1, 120):
        power *= -x*x
        total += power/(2*k+1)
    return total

pi = 16*atan_inverse(5)-4*atan_inverse(239)
d = D(12)/(12*(1-D.from_float(0.3)**2))
terms = [(D(m), D(m*m), (-1)**((m-1)//2)) for m in range(1, 2002, 2)]
total = D(0)
for i, (m, mm, sm) in enumerate(terms):
    for j in range(i+1):
        n, nn, sn = terms[j]
        total += D(sm*sn*(1 if i == j else 2))/(m*n*(mm+nn)**2)
print(16*3*total/(pi**6*d))
";
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .output()
        .unwrap();
    assert!(output.status.success());
    let reference: f64 = String::from_utf8(output.stdout)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let actual = navier_uniform(&p, [1.0, 1.0], 3.0, [0.5, 0.5], 2001).unwrap()[0];
    // Accumulation of 1,002,001 terms: n*eps bounds worst-case sequential rounding.
    close(
        actual,
        reference,
        reference.abs(),
        1_002_001.0 * f64::EPSILON,
    );
}
