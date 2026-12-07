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
    replay_text::<T>(ty, &text)
}

fn replay_text<T: Float>(ty: &str, text: &str) -> (usize, usize) {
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
            Ok(v) => {
                if idx == 0 && f[1] != "plate" {
                    load_properties::<T>(f[1], edge, &a, &v);
                }
                v[idx].to_f64()
            }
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
    // D3.29, D3.30: public errors expose the argument and a nonempty Display reason.
    let error = sphere_pressure(n, 1.0).unwrap_err();
    match error {
        Error::InvalidInput { name, reason } => {
            assert_ne!(reason, "");
            assert_eq!(error.to_string(), format!("invalid input {name}: {reason}"));
        }
        _ => panic!("unexpected error: {error:?}"),
    }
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
    // D3.20: hoop force changes sign on either side of a = sqrt(2) b.
    let critical = 2.0_f64.sqrt();
    let low = ellipsoid_pressure(1.0, critical - 1e-6, 1.0, core::f64::consts::FRAC_PI_2).unwrap();
    let high = ellipsoid_pressure(1.0, critical + 1e-6, 1.0, core::f64::consts::FRAC_PI_2).unwrap();
    assert!(low[1] > 0.0 && high[1] < 0.0);
    assert!(low.iter().chain(high.iter()).all(|v| v.is_finite()));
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

fn input_cases() -> Vec<(&'static str, Vec<f64>, Vec<&'static str>)> {
    macro_rules! cases {
        ($($f:ident: [$($v:expr),*] => $names:literal;)*) => {
            vec![$((stringify!($f), vec![$($v),*], $names.split_whitespace().collect())),*]
        };
    }
    cases! {
        plate: [12.0, 1.0, 0.3] => "e h nu";
        circular_uniform: [12.0, 1.0, 0.3, 2.0, 1.0, 1.0] => "e h nu a q r";
        circular_point: [12.0, 1.0, 0.3, 2.0, 1.0, 1.0] => "e h nu a p r";
        circular_patch: [12.0, 1.0, 0.3, 2.0, 1.0, 1.0, 1.0] => "e h nu a q c r";
        annular_uniform: [12.0, 1.0, 0.3, 2.0, 0.5, 1.0, 1.0] => "e h nu a b q r";
        annular_inner_load: [12.0, 1.0, 0.3, 2.0, 0.5, 1.0, 1.0] => "e h nu a b p r";
        cylinder_edge: [12.0, 1.0, 0.3, 2.0, 1.0, 1.0, 1.0] => "e h nu radius m0 q0 x";
        navier_uniform: [12.0, 1.0, 0.3, 2.0, 4.0, 1.0, 1.0, 0.5, 1.0] => "e h nu size size q at at";
        levy_simply_supported: [12.0, 1.0, 0.3, 2.0, 4.0, 1.0, 1.0, 0.5, 1.0] => "e h nu size size q at at";
        levy_clamped: [12.0, 1.0, 0.3, 2.0, 4.0, 1.0, 1.0, 0.5, 1.0] => "e h nu size size q at at";
        navier_patch: [12.0, 1.0, 0.3, 2.0, 4.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0]
            => "e h nu size size q patch patch patch patch at at";
        navier_point: [12.0, 1.0, 0.3, 2.0, 4.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0] => "e h nu size size p load load at at";
        sphere_pressure: [1.0, 2.0] => "p radius";
        cylinder_pressure: [1.0, 2.0] => "p radius";
        cone_pressure: [1.0, 0.5, 2.0] => "p alpha r0";
        ellipsoid_pressure: [1.0, 2.0, 1.0, 0.5] => "p a b phi";
        torus_pressure: [1.0, 1.0, 2.0, 0.5] => "p a r0 phi";
        spherical_dome_weight: [1.0, 2.0, 0.5] => "g radius phi";
        spherical_dome_snow: [1.0, 2.0, 0.5] => "s radius phi";
        conical_roof_weight: [1.0, 0.5, 2.0] => "g alpha s";
    }
}
fn invalid_name(error: Error) -> &'static str {
    match error {
        Error::InvalidInput { name, reason } => {
            assert!(!reason.is_empty(), "{name}: missing error reason");
            assert_eq!(error.to_string(), format!("invalid input {name}: {reason}"));
            name
        }
        _ => panic!("expected InvalidInput, got {error:?}"),
    }
}
fn nonfinite_inputs<T: Float>() {
    for (function, valid, names) in input_cases() {
        for edge in [Edge::SimplySupported, Edge::Clamped] {
            assert!(call::<T>(function, edge, &valid).is_ok(), "{function}");
            for (i, name) in names.iter().enumerate() {
                for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                    let check = |args: &[f64]| {
                        assert_eq!(
                            invalid_name(call::<T>(function, edge, args).unwrap_err()),
                            *name,
           
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 9296 bytes)

// The gate also runs the existing D4 tests in circular, circular_load, annular,
// navier, levy, dome and cylinder_edge; keep only the missing properties here.
use core::f64::consts::{FRAC_PI_2 as HALF_PI, PI};
const EDGES: [Edge; 2] = [Edge::SimplySupported, Edge::Clamped];

// Tolerances below one are relative; larger values count f64 epsilon multiples.
fn close(actual: f64, expected: f64, scale: f64, tolerance: f64) {
    let eps = if tolerance >= 1.0 { f64::EPSILON } else { 1.0 };
    let bound = scale * tolerance * eps;
    assert!(actual.is_finite() && expected.is_finite());
    assert!(
        (actual - expected).abs() <= bound,
        "got {actual:e}, expected {expected:e}, bound {bound:e}"
    );
}

fn load_indices(f: &str) -> &[usize] {
    match f {
        "cylinder_edge" => &[4, 5],
        f if f.starts_with("circular_") => &[4],
        f if is_plate(f) => &[5],
        _ => &[0],
    }
}

fn is_plate(f: &str) -> bool {
    ["circular_", "annular_", "navier_", "levy_"]
        .iter()
        .any(|p| f.starts_with(p))
}

fn load_properties<T: Float>(f: &str, edge: Edge, args: &[f64], original: &[T]) {
    // D4.1--D4.2, D4.22, D4.29, using every fresh case in both types.
    let eps = T::EPSILON.to_f64();
    for factor in [0.0, 2.0] {
        let mut args = args.to_vec();
        for &i in load_indices(f) {
            args[i] *= factor;
        }
        let values = call::<T>(f, edge, &args).unwrap();
        for (a, b) in original.iter().zip(values) {
            close(
                b.to_f64(),
                factor * a.to_f64(),
                a.to_f64().abs(),
                16.0 * eps,
            );
            if factor == 0.0 {
                assert_eq!(b.to_f64(), 0.0, "{f} {args:?}");
            }
        }
    }
    if is_plate(f) {
        // D4.2, D4.29: load sign and dimensions of geometrically similar plates.
        assert!(original[0].to_f64() * args[load_indices(f)[0]] >= 0.0);
        let scaled = call::<T>(f, edge, &scaled_geometry(f, args, 2.0)).unwrap();
        let factors = if original.len() == 5 {
            &[2.0, 1.0, 4.0, 4.0, 2.0][..]
        } else {
            &[2.0, 4.0, 4.0, 4.0][..]
        };
        for ((a, b), factor) in original.iter().zip(scaled).zip(factors) {
            let expected = factor * a.to_f64();
            close(b.to_f64(), expected, expected.abs(), 128.0 * eps);
        }
    }
}

fn centre_support_ratio<T: Float>() {
    // Given both supports, when centre deflections are compared, then D4.3 holds.
    let v = T::from_f64;
    for nu in [-0.99, -0.3, 0.0, 0.3, 0.49, 0.5] {
        let p = Plate::new(v(12.0), v(1.0), v(nu)).unwrap();
        let nu = p.nu.to_f64();
        let expected = (5.0 + nu) / (1.0 + nu);
        for q in [-3.0, 0.125, 3.0] {
            let centre = |e| circular_uniform(&p, e, v(2.0), v(q), v(0.0)).unwrap()[0];
            let ratio = (centre(EDGES[0]) / centre(EDGES[1])).to_f64();
            close(ratio, expected, expected.abs(), 32.0 * T::EPSILON.to_f64());
        }
    }
}

#[test]
fn circular_centre_deflection_support_ratio() {
    centre_support_ratio::<f64>();
    centre_support_ratio::<f32>();
}

#[test]
fn shrinking_patch_approaches_point_load() {
    // D4.8: fixed force; every component approaches the point-load limit as c shrinks.
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 10868 bytes)
