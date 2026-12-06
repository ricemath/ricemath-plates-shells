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
        "annular_uniform" | "annular_inner_load" | "navier_uniform" | "navier_patch"
        | "navier_point" | "levy_simply_supported" | "levy_clamped" => vec![5],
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
        let edge = if f[2] == "ss" { Edge::SimplySupported } else { Edge::Clamped };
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
            close(b.to_f64(), 2.0 * a.to_f64(), a.to_f64().abs(), 16.0 * T::EPSILON.to_f64());
            assert_eq!(z.to_f64(), 0.0, "{} {args:?}", f[1]);
        }
        // D4.2: positive transverse loads give nonnegative deflection.
        if f[1].starts_with("circular_") || f[1].starts_with("annular_")
            || f[1].starts_with("navier_") || f[1].starts_with("levy_") {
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
        close(ss[0] / cl[0], (5.0 + nu) / (1.0 + nu), 8.0, 32.0 * f64::EPSILON);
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
                close(2.0 * core::f64::consts::PI * r * qr,
                    -3.0 * core::f64::consts::PI * r * r, 40.0, 16.0 * f64::EPSILON);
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
            close(inner[4], -3.0 / (2.0 * core::f64::consts::PI * b), 3.0 / b, 32.0 * f64::EPSILON);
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
            let patch = navier_patch(&p, [2.0, 2.0], 3.0, [1.0, 1.0, 1.0, 1.0], [0.6, 0.8], terms).unwrap();
            for i in 0..4 {
                close(a[i], patch[i], 12.0, 128.0 * f64::EPSILON);
                close(a[i], if i == 3 { -r[i] } else { r[i] }, 12.0, 128.0 * f64::EPSILON);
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
            let reference = levy_simply_supported(&p, [1.0, b], 3.0, [at[0], at[1] - b / 2.0], 2001).unwrap();
            let fine = navier_uniform(&p, [1.0, b], 3.0, at, 2001).unwrap();
            close(fine[0], reference[0], reference[0].abs(), 1e-6);
            // Moment convergence is slower: here the 2001-term tail is below 1e-6.
            close(fine[1], reference[1], reference[1].abs(), 1e-6);
            let mut previous = [f64::INFINITY; 2];
            for terms in [5, 10, 20, 40] {
                let sum = navier_uniform(&p, [1.0, b], 3.0, at, terms).unwrap();
                let errors = [(sum[0] - fine[0]).abs() / fine[0].abs(),
                    (sum[1] - fine[1]).abs() / fine[1].abs()];
                assert!(errors[0] < errors[1]);
                assert!(errors[0] < previous[0] && errors[1] < previous[1]);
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
            close(a[i], if i == 3 { -b[i] } else { b[i] }, 3.0, 64.0 * f64::EPSILON);
        }
        for y in [-1.0, 1.0] {
            close(solve(&p, [1.0, 2.0], 3.0, [0.3, y], 41).unwrap()[0], 0.0, 3.0 / p.d, 128.0 * f64::EPSILON);
        }
        let strip = 5.0 * 3.0 / (384.0 * p.d);
        close(solve(&p, [1.0, 20.0], 3.0, [0.5, 0.0], 201).unwrap()[0], strip, strip, 1e-6);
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
