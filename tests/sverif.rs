//! SVERIF 2: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`) and the checks of
//! `docs/sverif/dod.md` that had no test. Route O bound: `k * eps * scale`, the columns of the row.
mod common;
mod tool_present;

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
                            "{function} input {i}: {args:?}"
                        );
                    };
                    let mut args = valid.clone();
                    args[i] = bad;
                    check(&args);
                    for j in i + 1..names.len() {
                        for second in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                            args[j] = second;
                            check(&args);
                        }
                        args[j] = valid[j];
                    }
                }
            }
        }
    }
}
fn boundary<T: Float>(function: &str, index: usize, samples: &[(f64, bool)]) {
    let (_, valid, names) = input_cases().into_iter().find(|c| c.0 == function).unwrap();
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        for &(value, accepted) in samples {
            let mut args = valid.clone();
            args[index] = value;
            let result = call::<T>(function, edge, &args);
            let expected = (!accepted).then(|| names.get(index).copied().unwrap_or("terms"));
            assert_eq!(
                result.err().map(invalid_name),
                expected,
                "{function} input {index} = {value}"
            );
        }
    }
}
fn endpoint<T: Float>(function: &str, index: usize, end: f64, accepted: [bool; 3]) {
    let delta = 1.0 / 65_536.0;
    let samples = [
        (end - delta, accepted[0]),
        (end, accepted[1]),
        (end + delta, accepted[2]),
    ];
    boundary::<T>(function, index, &samples);
}
fn positive_dimensions<T: Float>() {
    for (function, mut valid, names) in input_cases() {
        for (i, name) in names.iter().enumerate() {
            if matches!(*name, "e" | "h" | "radius" | "size" | "a" | "b" | "r0") {
                if function.starts_with("annular") && matches!(*name, "a" | "b")
                    || function == "torus_pressure" && *name == "r0"
                {
                    continue;
                }
                if matches!(*name, "size" | "a") && names.contains(&"e") {
                    boundary::<T>(function, i, &[(-1.0 / 65_536.0, false), (0.0, false)]);
                } else {
                    endpoint::<T>(function, i, 0.0, [false, false, true]);
                }
            }
        }
        if names.contains(&"e") && function != "plate" {
            for (arg, name) in valid.iter_mut().zip(&names).skip(3) {
                if matches!(
                    *name,
                    "a" | "b" | "r" | "c" | "size" | "at" | "load" | "patch" | "radius" | "x"
                ) {
                    *arg /= 65_536.0;
                }
            }
            for edge in [Edge::SimplySupported, Edge::Clamped] {
                assert!(call::<T>(function, edge, &valid).is_ok(), "{function}");
            }
        }
    }
}
fn spec_boundaries<T: Float>() {
    positive_dimensions::<T>();
    endpoint::<T>("plate", 2, -1.0, [false, false, true]);
    endpoint::<T>("plate", 2, 0.5, [true, true, false]);
    for function in ["circular_uniform", "circular_patch", "circular_point"] {
        let r = if function == "circular_patch" { 6 } else { 5 };
        endpoint::<T>(
            function,
            r,
            0.0,
            [false, function != "circular_point", true],
        );
        endpoint::<T>(function, r, 2.0, [true, true, false]);
    }
    endpoint::<T>("circular_patch", 5, 0.0, [false, false, true]);
    endpoint::<T>("circular_patch", 5, 2.0, [true, true, false]);
    for function in ["annular_uniform", "annular_inner_load"] {
        boundary::<T>(function, 3, &[(0.0, false), (-1.0, false)]);
        endpoint::<T>(function, 4, 0.0, [false, false, true]);
        for (a, b, accepted) in [
            (2.0, 2.0 - 1.0 / 65_536.0, true),
            (2.0, 2.0, false),
            (2.0, 2.0 + 1.0 / 65_536.0, false),
            (0.5 - 1.0 / 65_536.0, 0.5, false),
            (0.5, 0.5, false),
            (0.5 + 1.0 / 65_536.0, 0.5, true),
        ] {
            for edge in [Edge::SimplySupported, Edge::Clamped] {
                let args = [12.0, 1.0, 0.0, a, b, 1.0, a];
                let result = call::<T>(function, edge, &args);
                assert_eq!(
                    result.err().map(invalid_name),
                    (!accepted).then_some("b"),
                    "{function} {edge:?}: {args:?}"
                );
            }
        }
        endpoint::<T>(function, 6, 0.5, [false, true, true]);
        endpoint::<T>(function, 6, 2.0, [true, true, false]);
    }
    for function in ["cone_pressure", "conical_roof_weight"] {
        endpoint::<T>(function, 1, 0.0, [false, true, true]);
        endpoint::<T>(function, 1, T::PI.to_f64() / 2.0, [true, false, false]);
    }
    for (function, i, end, closed) in [
        ("ellipsoid_pressure", 3, T::PI.to_f64(), true),
        ("spherical_dome_weight", 2, T::PI.to_f64(), false),
        ("spherical_dome_snow", 2, T::PI.to_f64() / 2.0, true),
    ] {
        endpoint::<T>(function, i, 0.0, [false, true, true]);
        endpoint::<T>(function, i, end, [true, closed, false]);
    }
    endpoint::<T>("torus_pressure", 2, 1.0, [false, false, true]);
    endpoint::<T>("conical_roof_weight", 2, 0.0, [false, true, true]);
    endpoint::<T>("cylinder_edge", 6, 0.0, [false, true, true]);
    rectangular_boundaries::<T>();
}
fn rectangular_boundaries<T: Float>() {
    for (function, valid, _) in input_cases()
        .into_iter()
        .filter(|c| c.0.starts_with("navier") || c.0.starts_with("levy"))
    {
        let n = valid.len();
        boundary::<T>(function, n - 1, &[(0.0, false), (1.0, true), (2.0, true)]);
        endpoint::<T>(function, n - 3, 0.0, [false, true, true]);
        endpoint::<T>(function, n - 3, 2.0, [true, true, false]);
        let (lo, hi) = if function.starts_with("levy") {
            (-2.0, 2.0)
        } else {
            (0.0, 4.0)
        };
        endpoint::<T>(function, n - 2, lo, [false, true, true]);
        endpoint::<T>(function, n - 2, hi, [true, true, false]);
    }
    for (i, end) in [(6, 2.0), (7, 4.0)] {
        endpoint::<T>("navier_point", i, 0.0, [false, true, true]);
        endpoint::<T>("navier_point", i, end, [true, true, false]);
    }
    for (i, lo, hi) in [(6, 0.5, 1.5), (7, 0.5, 3.5), (8, 0.0, 2.0), (9, 0.0, 4.0)] {
        endpoint::<T>("navier_patch", i, lo, [false, i < 8, true]);
        endpoint::<T>("navier_patch", i, hi, [true, true, false]);
    }
}
#[test]
fn levy_exponential_ratios_stay_finite_for_both_types() {
    for function in ["levy_simply_supported", "levy_clamped"] {
        for (b, terms, ys) in [
            (4.0, 401.0, vec![-2.0, -1.999, 0.0, 1.999, 2.0]),
            (64.0, 1.0, vec![-32.0, -31.0, 0.0, 31.0, 32.0]),
        ] {
            for y in ys {
                for x in [0.0, 0.4, 1.0] {
                    let args = [12.0, 1.0, 0.3, 1.0, b, 1.0, x, y, terms];
                    let double = call::<f64>(function, Edge::Clamped, &args).unwrap();
                    let single = call::<f32>(function, Edge::Clamped, &args).unwrap();
                    assert!(double.iter().all(|v| v.is_finite()), "{function} {args:?}");
                    assert!(single.iter().all(|v| v.is_finite()), "{function} {args:?}");
                }
            }
        }
    }
}
#[test]
fn circular_overflow_is_an_error_in_f32() {
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        let args = [12.0, 1.0, 0.0, 3e10, 1.0, 0.0];
        assert!(
            call::<f64>("circular_uniform", edge, &args)
                .unwrap()
                .iter()
                .all(|v| v.is_finite())
        );
        assert!(call::<f32>("circular_uniform", edge, &args).is_err());
        let huge = [12.0, 1.0, 0.0, 1e160, 1.0, 0.0];
        assert!(call::<f64>("circular_uniform", edge, &huge).is_err());
    }
}
#[test]
fn cylinder_far_field_decays_without_nan() {
    let p = Plate::new(12.0_f64, 1.0, 0.0).unwrap();
    let beta = (p.e * p.h / (4.0 * p.d)).sqrt().sqrt();
    for factor in [701.0, 1000.0] {
        let values = cylinder_edge(&p, 1.0, [1.0, 1.0], factor / beta).unwrap();
        assert!(values.iter().all(|v| v.is_finite() && v.abs() < 1e-300));
    }
}
fn circular_near_edge<T: Float>() {
    let p = Plate::new(T::from_f64(12.0), T::ONE, T::ZERO).unwrap();
    let radius = 1.0 - 1.0 / 1_048_576.0;
    let s = (1.0 - radius) * (1.0 + radius);
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        let values = circular_uniform(&p, edge, T::ONE, T::ONE, T::from_f64(radius)).unwrap();
        let expected = if edge == Edge::Clamped {
            s * s / 64.0
        } else {
            s * (4.0 + s) / 64.0
        };
        assert!((values[0].to_f64() - expected).abs() <= 64.0 * T::EPSILON.to_f64() * expected);
        let at_edge = circular_uniform(&p, edge, T::ONE, T::ONE, T::ONE).unwrap();
        assert_eq!(at_edge[0].to_f64().to_bits(), 0.0_f64.to_bits());
    }
}
#[test]
fn nonfinite_inputs_name_the_first_argument_in_both_types() {
    nonfinite_inputs::<f64>();
    nonfinite_inputs::<f32>();
}
#[test]
fn spec_ranges_and_continuity_for_both_types() {
    spec_boundaries::<f64>();
    spec_boundaries::<f32>();
    circular_near_edge::<f64>();
    circular_near_edge::<f32>();
}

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
    for edge in EDGES {
        let point = circular_point(&p, edge, 1.0, 3.0, 0.6).unwrap();
        let mut previous = [f64::INFINITY; 4];
        for c in [0.1, 0.01, 0.001] {
            let patch = circular_patch(&p, edge, 1.0, 3.0 / (PI * c * c), c, 0.6).unwrap();
            for i in 0..4 {
                let error = (patch[i] - point[i]).abs();
                assert!(error < previous[i]);
                previous[i] = error;
            }
            close(patch[4], point[4], point[4].abs(), 32.0);
        }
        for (error, value) in previous.into_iter().zip(point) {
            close(error, 0.0, value.abs(), 1e-5);
        }
    }
}

#[test]
fn navier_symmetry_and_point_edge_moments() {
    // D4.9--D4.10, D4.14, D4.30, with even/odd truncations and nu = 0.
    for nu in [0.0, 0.3] {
        let p = Plate::new(12.0, 1.0, nu).unwrap();
        for terms in [6, 25] {
            let sum = |at| navier_uniform(&p, [2.0, 2.0], 3.0, at, terms).unwrap();
            let [a, t, r, c] = [[0.6, 0.8], [0.8, 0.6], [1.4, 0.8], [1.0, 1.0]].map(sum);
            for i in 0..4 {
                close(a[i], if i == 3 { -r[i] } else { r[i] }, 12.0, 128.0);
                close(a[i], t[[0, 2, 1, 3][i]], 12.0, 128.0);
            }
            close(c[1], c[2], 12.0, 128.0);
            for v in [0.0, 2.0] {
                for (at, i) in [([v, 0.8], 1), ([0.6, v], 2)] {
                    let n = navier_point(&p, [2.0, 2.0], 3.0, [0.7, 0.9], at, terms).unwrap();
                    close(n[i], 0.0, 3.0, 256.0);
                }
            }
        }
    }
}

#[test]
fn navier_2001_terms_agrees_with_levy_and_converges() {
    // D4.11, D4.13: Levy y is relative to the midline, Navier y to an edge.
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    for b in [1.0, 2.0] {
        for at in [[0.5, b / 2.0], [0.3, 0.4 * b]] {
            let sum = |n| navier_uniform(&p, [1.0, b], 3.0, at, n).unwrap();
            let reference =
                levy_simply_supported(&p, [1.0, b], 3.0, [at[0], at[1] - b / 2.0], 2001).unwrap();
            let fine = sum(2001);
            for i in 0..2 {
                close(fine[i], reference[i], reference[i].abs(), 1e-6);
            }
            let mut previous = [f64::INFINITY; 2];
            for n in [5, 10, 20, 40] {
                let s = sum(n);
                let errors = [0, 1].map(|i| (s[i] - fine[i]).abs() / fine[i].abs());
                assert!(errors[0] < errors[1]);
                if at[0] > 0.4 {
                    assert!(errors.iter().zip(previous).all(|(a, b)| *a < b));
                }
                previous = errors;
            }
        }
    }
}

#[test]
fn levy_centre_partial_sums_and_support_comparison() {
    // D4.16, D4.18: centre terms alternate; subsequences bracket the limit.
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    for solve in [levy_simply_supported, levy_clamped] {
        let sum = |b, at, n| solve(&p, [1.0, b], 3.0, at, n).unwrap();
        let limit = sum(2.0, [0.5, 0.0], 201)[0];
        let (mut lower, mut upper) = (0.0, f64::INFINITY);
        for n in [3, 7, 11, 15] {
            let (lo, hi) = (sum(2.0, [0.5, 0.0], n)[0], sum(2.0, [0.5, 0.0], n + 2)[0]);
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
    // D4.20--D4.21: geometry radii and projected pressure resultant.
    for phi in [0.3_f64, 0.8, 1.3] {
        for (a, b) in [(2.0_f64, 1.0_f64), (1.0, 2.0)] {
            let g = ((a * phi.sin()).powi(2) + (b * phi.cos()).powi(2)).sqrt();
            let r = a * a * phi.sin() / g;
            let n = ellipsoid_pressure(3.0, a, b, phi).unwrap();
            let pressure = n[0] * g.powi(3) / (a * a * b * b) + n[1] * phi.sin() / r;
            close(pressure, 3.0, 3.0, 64.0);
            let cap_load = 3.0 * PI * r * r;
            close(2.0 * PI * r * n[0] * phi.sin(), cap_load, cap_load, 64.0);
        }
        let r = 3.0 + phi.sin();
        let n = torus_pressure(3.0, 1.0, 3.0, phi).unwrap();
        close(n[0] + n[1] * phi.sin() / r, 3.0, 3.0, 64.0);
        let cap_load = 3.0 * PI * (r - 3.0) * (r + 3.0);
        close(
            2.0 * PI * r * n[0] * phi.sin(),
            cap_load,
            3.0 * PI * r * r,
            64.0,
        );
    }
}

#[test]
fn dome_snow_and_roof_distance() {
    // D4.24--D4.25: constant snow meridian and roof distance scaling.
    for phi in [0.0_f64, 0.7, HALF_PI] {
        let n = spherical_dome_snow(3.0, 2.0, phi).unwrap();
        close(n[0], -3.0, 6.0, 32.0);
        close(n[1], -3.0 * (2.0 * phi).cos(), 6.0, 32.0);
    }
    let a = conical_roof_weight(3.0, 0.4, 0.7).unwrap();
    let b = conical_roof_weight(3.0, 0.4, 1.4).unwrap();
    for i in 0..2 {
        close(b[i], 2.0 * a[i], a[i].abs(), 32.0);
    }
}

#[test]
fn cylinder_edge_periodic_envelope_decay() {
    // D4.27: all components follow the periodic exponential decay envelope.
    let p = Plate::new(12.0, 0.2, 0.3).unwrap();
    let beta = (3.0 * (1.0 - p.nu * p.nu) / (4.0 * p.h * p.h))
        .sqrt()
        .sqrt();
    let decay = (-2.0 * PI).exp();
    for loads in [[2.0, 0.0], [0.0, 3.0], [2.0, 3.0], [-2.0, 3.0]] {
        let solve = |l, x| cylinder_edge(&p, 2.0, l, x).unwrap();
        for x in [0.1, 0.3, 0.9] {
            let (a, b) = (solve(loads, x), solve(loads, x + 2.0 * PI / beta));
            for i in 0..4 {
                close(b[i], decay * a[i], decay * a[i].abs(), 1e-11);
            }
        }
    }
}

fn scaled_geometry(f: &str, args: &[f64], s: f64) -> Vec<f64> {
    let load = load_indices(f)[0];
    let end = args.len() - usize::from(f.starts_with("navier_") || f.starts_with("levy_"));
    args.iter()
        .enumerate()
        .map(|(i, v)| {
            if i == load && (f.ends_with("point") || f == "annular_inner_load") {
                v * s * s
            } else if i == 1 || (i >= 3 && i < end && i != load) {
                v * s
            } else {
                *v
            }
        })
        .collect()
}

// Independent 60-digit decimal oracles; standard library only, no fixture writes.
const ANNULAR_DECIMAL: &str = r"
import decimal
import pathlib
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

print('# independent decimal boundary solve')
print('type\tfunction\tedge\targs\tindex\toracle\tscale\tk\tx')
for line in pathlib.Path(sys.argv[1]).read_text().splitlines():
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
    print('\t'.join([*cells[:5], str(result[index]), cells[6], cells[7], '-']))

# D4.12: independent many-term centre sum, where sines are exactly +/-1.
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
reference = 16*3*total/(pi**6*d)
print('\t'.join(['f64', 'navier_uniform', '-', '12,1,0.3,1,1,3,0.5,0.5,2001', '0',
                 str(reference), str(abs(reference)), '1002001', '-']))
";

#[test]
fn independent_annular_routes_and_square_centre_at_sixty_digits() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    // D2.5, D2.21: independent biharmonic solve; O/S agree to 1e-25 at fresh points.
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", ANNULAR_DECIMAL])
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/sverif/generated/fresh_points.tsv"
        ))
        .output()
        .unwrap();
    assert!(output.status.success(), "decimal boundary solve failed");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(replay_text::<f64>("f64", &text), (121, 0));
    assert_eq!(replay_text::<f32>("f32", &text), (120, 0));
}

// Fresh points (F9): each binding computes every distinct fresh call; its bits must equal Rust.
/// Function, parameter tokens (argument column order), result struct suffix.
const BINDING_CALLS: [(&str, &str, &str); 19] = [
    ("circular_uniform", "plate edge a q r", "5"),
    ("annular_uniform", "plate edge a b q r", "5"),
    ("annular_inner_load", "plate edge a b p r", "5"),
    ("circular_point", "plate edge a p r", "5"),
    ("circular_patch", "plate edge a q c r", "5"),
    ("cylinder_edge", "plate radius loads x", "4"),
    ("spherical_dome_weight", "g radius phi", "2"),
    ("spherical_dome_snow", "s radius phi", "2"),
    ("conical_roof_weight", "g alpha s", "2"),
    ("levy_simply_supported", "plate size q at terms", "Moments"),
    ("levy_clamped", "plate size q at terms", "Moments"),
    ("sphere_pressure", "p radius", "2"),
    ("cylinder_pressure", "p radius", "2"),
    ("cone_pressure", "p alpha r0", "2"),
    ("ellipsoid_pressure", "p a b phi", "2"),
    ("torus_pressure", "p a r0 phi", "2"),
    ("navier_uniform", "plate size q at terms", "Moments"),
    ("navier_patch", "plate size q patch at terms", "Moments"),
    ("navier_point", "plate size p load at terms", "Moments"),
];

/// Number of arguments a parameter token takes in the argument columns.
fn width(token: &str) -> usize {
    match token {
        "plate" => 3,
        "edge" => 0,
        "loads" | "size" | "at" | "load" => 2,
        "patch" => 4,
        _ => 1,
    }
}

/// One distinct fresh call: its `calls.tsv` line (precision, function, edge, arguments) and the
/// Rust result bits (16 hex digits per f64, 8 per f32).
type BindingCase = (String, Vec<String>);

fn rust_bits<T: Float>(f: &str, edge: Edge, a: &[f64]) -> Vec<String> {
    let f32 = T::EPSILON.to_f64() > 1e-10;
    let bits = |v: T| {
        if f32 {
            format!("{:08x}", <f32 as Float>::from_f64(v.to_f64()).to_bits())
        } else {
            format!("{:016x}", v.to_f64().to_bits())
        }
    };
    call::<T>(f, edge, a)
        .unwrap()
        .into_iter()
        .map(bits)
        .collect()
}

fn binding_cases() -> Vec<BindingCase> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for l in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        if f[1] == "plate" || !seen.insert((f[0], f[1], f[2], f[3])) {
            continue;
        }
        let a: Vec<f64> = f[3].split(',').map(|s| s.parse().unwrap()).collect();
        let ss = f[2] == "ss";
        let edge = [Edge::Clamped, Edge::SimplySupported][usize::from(ss)];
        let bits = if f[0] == "f32" {
            rust_bits::<f32>(f[1], edge, &a)
        } else {
            rust_bits::<f64>(f[1], edge, &a)
        };
        let line = format!("{}\t{}\t{}\t{}", f[0], f[1], i32::from(!ss), f[3]);
        out.push((line, bits));
    }
    let names: std::collections::BTreeSet<_> = out
        .iter()
        .map(|c| &c.0[4..])
        .map(|l| l.split('\t').next())
        .collect();
    assert!(out.len() > 100 && names.len() == 19, "all 19 functions");
    out
}

fn binding_dir(name: &str) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/sverif-bindings")
        .join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let lines: Vec<String> = binding_cases().into_iter().map(|c| c.0).collect();
    std::fs::write(dir.join("calls.tsv"), lines.join("\n") + "\n").unwrap();
    dir
}

fn run(cmd: &mut std::process::Command) -> String {
    let o = cmd.output().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    assert!(
        o.status.success(),
        "{cmd:?} failed:\n{out}{}",
        String::from_utf8_lossy(&o.stderr)
    );
    out
}

fn cargo_build(args: &[&str]) {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut cmd = std::process::Command::new(cargo);
    run(cmd
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["build", "--offline", "--locked"])
        .args(args));
}

fn bits_value(hex: &str) -> Option<f64> {
    match hex.len() {
        8 => u32::from_str_radix(hex, 16)
            .ok()
            .map(|u| f64::from(f32::from_bits(u))),
        _ => u64::from_str_radix(hex, 16).ok().map(f64::from_bits),
    }
}

/// True when every hex part of `line` equals the Rust bits, or (`factor` > 0) is within `factor * eps * scale`.
fn matches_rust(line: &str, rust: &[String], factor: f64) -> bool {
    let got: Vec<&str> = line.split(',').collect();
    let eps = [f64::EPSILON, f64::from(f32::EPSILON)][usize::from(rust[0].len() == 8)];
    let scale = rust
        .iter()
        .filter_map(|r| bits_value(r))
        .fold(0.0_f64, |m, v| m.max(v.abs()));
    got.len() == rust.len()
        && got.iter().zip(rust).all(|(g, r)| {
            g == r
                || matches!((bits_value(g), bits_value(r)), (Some(x), Some(y))
                    if factor > 0.0 && (x - y).abs() <= factor * eps * scale)
        })
}

fn compare_bindings(binding: &str, output: &str, factor: f64) {
    let cases = binding_cases();
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), cases.len(), "{binding}: line count");
    let bad: Vec<String> = (cases.iter().zip(&lines))
        .filter(|(c, l)| !matches_rust(l, &c.1, factor))
        .map(|(c, l)| format!("{}: {binding} {l} rust {}", c.0, c.1.join(",")))
        .collect();
    assert!(
        bad.is_empty(),
        "{binding}: {} calls differ from Rust:\n{}",
        bad.len(),
        bad[..bad.len().min(20)].join("\n")
    );
}

/// Runs `program args calls.tsv` in the work folder; compares its hex output lines with Rust.
fn check(binding: &str, program: &str, args: &[&str], envs: &[(&str, &str)], factor: f64) {
    let dir = binding_dir(binding);
    let mut cmd = std::process::Command::new(program);
    cmd.current_dir(&dir)
        .envs(envs.iter().copied())
        .args(args)
        .arg(dir.join("calls.tsv"));
    compare_bindings(binding, &run(&mut cmd), factor);
}

/// C source of the runner: reads `calls.tsv`, calls `rm_platesshells_*`, prints the result bits.
fn c_runner() -> String {
    use core::fmt::Write as _;
    let mut cases = String::new();
    for (name, params, result) in BINDING_CALLS {
        for (suffix, ty) in [("", "double"), ("_f32", "float")] {
            let (mut args, mut i) = (Vec::new(), 0);
            for t in params.split(' ') {
                let n = width(t);
                let elems: Vec<String> = (i..i + n).map(|j| format!("({ty})a[{j}]")).collect();
                let elems = elems.join(", ");
                args.push(match t {
                    "plate" => format!("&(RmPlatesshellsPlate{suffix}){{{elems}}}"),
                    "edge" => "edge".to_string(),
                    "terms" => format!("(uint32_t)a[{i}]"),
                    _ if n > 1 => format!("({ty}[]){{{elems}}}"),
                    _ => elems,
                });
                i += n;
            }
            writeln!(
                cases,
                "if (!strcmp(fn, \"{name}\") && is32 == {}) {{ static RmPlatesshellsResult{result}{suffix} out; \
                 rc = rm_platesshells_{name}{suffix}({}, &out, &det); res = &out; count = sizeof out / sizeof({ty}); }}",
                i32::from(!suffix.is_empty()),
                args.join(", ")
            )
            .unwrap();
        }
    }
    C_RUNNER.replace("@CASES@", &cases)
}

const C_RUNNER: &str = r#"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include "ricemath_platesshells.h"
int main(int argc, char **argv) {
  FILE *f = fopen(argv[1], "r"); char line[4096];
  while (fgets(line, sizeof line, f)) {
    char *p = strtok(line, "\t"); int is32 = !strcmp(p, "f32"), n = 0, sz = is32 ? 4 : 8;
    char *fn = strtok(NULL, "\t"); int edge = atoi(strtok(NULL, "\t")); char *rest = strtok(NULL, "\n");
    double a[16]; uint64_t u; while (rest && *rest) { char *e; a[n++] = strtod(rest, &e); rest = *e == ',' ? e + 1 : e; }
    int32_t rc = -1; int count = 0; const void *res = NULL; RmPlatesshellsErrorDetail det;
    @CASES@
    if (rc != 0 || !res) { printf("error %d\n", (int)rc); continue; }
    for (int k = 0; k < count; k++) { u = 0; memcpy(&u, (const char *)res + k * sz, sz); printf(is32 ? "%s%08x" : "%s%016llx", k ? "," : "", (unsigned long long)u); }
    printf("\n");
  }
  return 0;
}
"#;

#[test]
#[cfg(unix)]
fn fresh_points_c_binding_bits_equal_rust() {
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let (dir, root) = (binding_dir("c"), env!("CARGO_MANIFEST_DIR"));
    cargo_build(&["-p", "ricemath-plates-shells-capi"]);
    std::fs::write(dir.join("runner.c"), c_runner()).unwrap();
    run(std::process::Command::new("cc")
        .current_dir(&dir)
        .args([
            "-std=c99",
            "-I",
            &format!("{root}/capi/include"),
            "runner.c",
        ])
        .arg(format!(
            "{root}/target/debug/libricemath_plates_shells_capi.a"
        ))
        .args(["-ldl", "-lpthread", "-lm", "-o", "runner"]));
    check("c", dir.join("runner").to_str().unwrap(), &[], &[], 0.0);
}

const PYTHON_RUNNER: &str = r#"
import struct, sys
import pyrmathplatesshells as rps
from pyrmathplatesshells import Edge, Plate, _native
TOKENS = {name: params.split() for name, params, _ in _native.CALLS}
WIDTH = {"plate": 3, "loads": 2, "size": 2, "at": 2, "load": 2, "patch": 4, "edge": 0}
for line in open(sys.argv[1]):
    precision, name, edge, hexes = line.rstrip("\n").split("\t")
    a = [float(h) for h in hexes.split(",")]
    values, i = [], 0
    for t in TOKENS[name]:
        n = WIDTH.get(t, 1)
        values.append(Edge(int(edge)) if t == "edge" else Plate(*a[i:i + 3]) if t == "plate" else
                      int(a[i]) if t == "terms" else tuple(a[i:i + n]) if n > 1 else a[i])
        i += n
    f32 = precision == "f32"; r = getattr(rps, name + ("_f32" if f32 else ""))(*values)
    print(",".join(struct.pack(">f" if f32 else ">d", getattr(r, k)).hex() for k in r.__dataclass_fields__))
"#;

#[test]
fn fresh_points_python_binding_bits_equal_rust() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (dir, root) = (binding_dir("python"), env!("CARGO_MANIFEST_DIR"));
    cargo_build(&["-p", "ricemath-plates-shells-capi"]);
    std::fs::write(dir.join("runner.py"), PYTHON_RUNNER).unwrap();
    let (lib, path) = (
        format!("{root}/target/debug/libricemath_plates_shells_capi.so"),
        format!("{root}/python"),
    );
    let envs = [
        ("PYTHONPATH", &*path),
        ("RICEMATH_PLATES_SHELLS_LIB", &*lib),
    ];
    check("python", "python3", &["runner.py"], &envs, 0.0);
}

const NODE_RUNNER: &str = r"
import {readFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
const [, , glue, wasm, calls] = process.argv;
const m = await (await import(pathToFileURL(glue).href)).load(readFileSync(wasm));
const view = new DataView(new ArrayBuffer(8));
const bits = (v, f32) => f32 ? (view.setFloat32(0, v), view.getUint32(0).toString(16).padStart(8, '0')) : (view.setFloat64(0, v), view.getBigUint64(0).toString(16).padStart(16, '0'));
console.log(readFileSync(calls, 'utf8').trimEnd().split('\n').map(line => {
  const [precision, name, edge, hexes] = line.split('\t');
  const args = hexes.split(',').map(Number);
  if (name.startsWith('circular_') || name.startsWith('annular_')) args.splice(3, 0, Number(edge));
  return Object.values(m[precision].call(name, args)).map(v => bits(v, precision === 'f32')).join(',');
}).join('\n'));
";

#[test]
fn fresh_points_wasm_binding_bits_equal_rust() {
    if !tool_present::tool_present("node", "--version") {
        return;
    }
    let (dir, root) = (binding_dir("wasm"), env!("CARGO_MANIFEST_DIR"));
    cargo_build(&[
        "--target",
        "wasm32-unknown-unknown",
        "-p",
        "ricemath-plates-shells-wasm",
    ]);
    std::fs::write(dir.join("runner.mjs"), NODE_RUNNER).unwrap();
    let wasm =
        format!("{root}/target/wasm32-unknown-unknown/debug/ricemath_plates_shells_wasm.wasm");
    let glue = format!("{root}/wasm/js/plates-shells.js");
    check("wasm", "node", &["runner.mjs", &glue, &wasm], &[], 0.0);
}

/// Go source of the runner: generic over the float type, one `case` per function.
fn go_runner() -> String {
    use core::fmt::Write as _;
    let mut cases = String::new();
    for (name, params, _) in BINDING_CALLS {
        let (mut pre, mut args) = (String::new(), Vec::new());
        let mut i = 0;
        for t in params.split(' ') {
            let n = width(t);
            i += n;
            let i = i - n;
            let elems: Vec<String> = (i..i + n).map(|j| format!("v({j})")).collect();
            let elems = elems.join(", ");
            match t {
                "plate" => {
                    pre = format!(
                        "\t\tpl, err := ps.NewPlate({elems})\n\t\tif err != nil {{ return \"error \" + err.Error() }}\n"
                    );
                    args.push("pl".to_string());
                }
                "edge" => args.push("edge".into()),
                "terms" => args.push(format!("uint32(a[{i}])")),
                _ if n > 1 => args.push(format!("[{n}]T{{{elems}}}")),
                _ => args.push(format!("v({i})")),
            }
        }
        let go_name = name
            .split('_')
            .map(|w| w[..1].to_uppercase() + &w[1..])
            .collect::<String>();
        writeln!(
            cases,
            "\tcase \"{name}\":\n{pre}\t\tr, err := ps.{go_name}({})\n\t\tif err != nil {{ return \"error \" + err.Error() }}\n\t\treturn join(r[:], f32)",
            args.join(", ")
        )
        .unwrap();
    }
    GO_RUNNER.replace("@CASES@", &cases)
}

const GO_RUNNER: &str = r#"package main
import ("fmt"; "math"; "os"; "strconv"; "strings"
	ps "ricemath.com/plates-shells")
func join[T ps.Float](v []T, f32 bool) string {
	p := make([]string, len(v))
	for i, x := range v {
		if f32 { p[i] = fmt.Sprintf("%08x", math.Float32bits(float32(x))) } else { p[i] = fmt.Sprintf("%016x", math.Float64bits(float64(x))) }
	}
	return strings.Join(p, ",")
}
func run[T ps.Float](name string, edge ps.Edge, a []float64, f32 bool) string {
	v := func(i int) T { return T(a[i]) }
	switch name {
@CASES@	}
	return "unknown " + name
}
func main() {
	data, _ := os.ReadFile(os.Args[1])
	for _, l := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		p := strings.Split(l, "\t"); var a []float64
		for _, h := range strings.Split(p[3], ",") { x, _ := strconv.ParseFloat(h, 64); a = append(a, x) }
		edge := ps.EdgeSimplySupported
		if p[2] == "1" { edge = ps.EdgeClamped }
		if p[0] == "f32" { fmt.Println(run[float32](p[1], edge, a, true)) } else { fmt.Println(run[float64](p[1], edge, a, false)) }
	}
}
"#;

/// Writes the Go runner module into the work folder `name`.
fn go_setup(name: &str) -> std::path::PathBuf {
    let (dir, root) = (binding_dir(name), env!("CARGO_MANIFEST_DIR"));
    let module = "ricemath.com/plates-shells";
    std::fs::write(dir.join("runner.go"), go_runner()).unwrap();
    let gomod = format!(
        "module sverifrunner\ngo 1.24\nrequire {module} v0.0.0\nreplace {module} => {root}/go\n"
    );
    std::fs::write(dir.join("go.mod"), gomod).unwrap();
    dir
}

const GO_ENVS: [(&str, &str); 3] = [
    ("GOFLAGS", "-mod=mod"),
    ("GOPROXY", "off"),
    ("GOSUMDB", "off"),
];

/// Go needs a build cache and a `GOPATH`; a runner without `HOME` gets them under `target/`.
fn go_envs() -> Vec<(String, String)> {
    go_envs_for(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

/// Select defaults from the environment that the Go child will actually receive.
fn go_envs_for(set: impl Fn(&str) -> bool) -> Vec<(String, String)> {
    let mut envs: Vec<(String, String)> = GO_ENVS
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
    envs.push(("GOTOOLCHAIN".into(), "local".into()));
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/sverif-go-home");
    if !set("GOCACHE") && !set("HOME") && !set("XDG_CACHE_HOME") {
        envs.push(("GOCACHE".into(), root.join("cache").display().to_string()));
    }
    if !set("GOPATH") && !set("HOME") {
        envs.push(("GOPATH".into(), root.join("path").display().to_string()));
    }
    envs
}

#[test]
fn go_environment_reports_directories() {
    if !tool_present::tool_present("go", "version") {
        return;
    }
    let mut go = std::process::Command::new("go");
    let output = run(go.envs(go_envs()).args(["env", "GOCACHE", "GOPATH"]));
    let paths: Vec<_> = output.lines().collect();
    assert_eq!(paths.len(), 2, "Go cache and workspace directories");
    for path in paths {
        assert!(
            std::path::Path::new(path).is_absolute(),
            "Go needs an absolute directory, got {path:?}"
        );
    }
}

/// Remove variables only from the Go child so parallel tests keep their environment.
#[test]
fn go_environment_without_home() {
    if !tool_present::tool_present("go", "version") {
        return;
    }
    let mut child = std::process::Command::new("go");
    child.args(["env", "GOCACHE", "GOPATH"]);
    let removed = ["HOME", "XDG_CACHE_HOME", "GOCACHE", "GOPATH", "GOMODCACHE"];
    for name in removed {
        child.env_remove(name);
    }
    child.env("GOENV", "off").env("GOWORK", "off");
    child.envs(go_envs_for(|name| {
        !removed.contains(&name) && std::env::var_os(name).is_some_and(|value| !value.is_empty())
    }));
    let output = run(&mut child);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/sverif-go-home");
    assert_eq!(
        output.lines().collect::<Vec<_>>(),
        [
            root.join("cache").display().to_string(),
            root.join("path").display().to_string()
        ]
    );
}

#[test]
fn go_environment_preserves_configured_directories() {
    for present in [
        vec!["HOME"],
        vec!["GOCACHE", "GOPATH"],
        vec!["XDG_CACHE_HOME", "GOPATH"],
    ] {
        let envs = go_envs_for(|name| present.contains(&name));
        assert!(
            envs.iter()
                .all(|(name, _)| name != "GOCACHE" && name != "GOPATH")
        );
    }
    let envs = go_envs_for(|name| name == "XDG_CACHE_HOME");
    assert!(envs.iter().any(|(name, _)| name == "GOPATH"));
    assert!(envs.iter().all(|(name, _)| name != "GOCACHE"));
}

/// D5.13 as written: every fresh row of Go is within the row bound `k * eps * scale` of Rust.
#[test]
fn fresh_points_go_binding_within_row_bound_of_rust() {
    if !tool_present::tool_present("go", "version") {
        return;
    }
    let dir = go_setup("go-row-bound");
    let mut go = std::process::Command::new("go");
    go.current_dir(&dir)
        .envs(go_envs())
        .args(["run", "runner.go"])
        .arg(dir.join("calls.tsv"));
    let output = run(&mut go);
    let cases = binding_cases();
    assert_eq!(output.lines().count(), cases.len(), "go: line count");
    let results: std::collections::BTreeMap<&str, (&str, &Vec<String>)> = (cases.iter())
        .zip(output.lines())
        .map(|(c, l)| (c.0.as_str(), (l, &c.1)))
        .collect();
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let (mut rows, mut bad) = (0, Vec::new());
    for l in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        if f[1] == "plate" {
            continue;
        }
        let edge = i32::from(f[2] != "ss");
        let key = format!("{}\t{}\t{edge}\t{}", f[0], f[1], f[3]);
        let (line, rust) = results[key.as_str()];
        let index: usize = f[4].parse().unwrap();
        let go_value = line.split(',').nth(index).and_then(bits_value).unwrap();
        let rust_value = bits_value(&rust[index]).unwrap();
        let eps = [f64::EPSILON, f64::from(f32::EPSILON)][usize::from(f[0] == "f32")];
        let bound = f[7].parse::<f64>().unwrap() * eps * f[6].parse::<f64>().unwrap();
        rows += 1;
        let difference = (go_value - rust_value).abs();
        if go_value.is_nan() || difference > bound {
            let ratio = difference / bound;
            bad.push(format!("{} {} i{index}: {ratio:.1} x bound", f[0], f[1]));
        }
    }
    assert!(rows > 3000, "fresh rows compared: {rows}");
    assert!(
        bad.is_empty(),
        "{} of {rows} rows outside the bound:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

// D5.8 and D5.19: live Wasm statuses and the negative-radius matrix of the four bindings.
// Each binding is built or run by the test itself; sphere_pressure(1, -1) is the common probe.
mod bindings {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const ROOT: &str = env!("CARGO_MANIFEST_DIR");
    const REJECTED: &str = "513 invalid_input radius\n513 invalid_input radius\n";

    fn scratch() -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sverif-bindings");
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn run(mut command: Command) -> String {
        let output = command
            .output()
            .unwrap_or_else(|e| panic!("cannot start {command:?}: {e}"));
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        // The child's error goes first: the command line with its environment is long, and a
        // report that keeps only the start of the message must still show the reason.
        assert!(
            output.status.success(),
            "child failed: {}{text}\ncommand: {command:?}",
            String::from_utf8_lossy(&output.stderr)
        );
        text
    }

    #[test]
    fn failed_child_message_starts_with_its_stderr() {
        if !super::tool_present::tool_present("python3", "--version") {
            return;
        }
        let failure = std::panic::catch_unwind(|| {
            let mut command = Command::new("python3");
            command.args(["-I", "-c", "raise SystemExit('reason-from-stderr')"]);
            run(command)
        })
        .expect_err("child must fail");
        let message = failure.downcast_ref::<String>().expect("panic message");
        assert!(message.starts_with("child failed: reason-from-stderr"));
    }

    fn build(args: &[&str]) {
        let target = scratch().join("target");
        let mut command = Command::new("cargo");
        command.args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "--target-dir",
        ]);
        command.arg(&target).args(args).current_dir(ROOT);
        run(command);
    }

    fn wasm_path() -> PathBuf {
        build(&[
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            "ricemath-plates-shells-wasm",
        ]);
        scratch().join("target/wasm32-unknown-unknown/release/ricemath_plates_shells_wasm.wasm")
    }

    fn node(script: &str) -> String {
        let wrapper = format!("file://{ROOT}/wasm/js/plates-shells.js");
        let mut command = Command::new("node");
        command
            .args(["--input-type=module", "-e", script])
            .arg(wasm_path())
            .arg(wrapper);
        run(command)
    }

    const WASM_KINDS: &str = r"
import { readFileSync } from 'node:fs';
const [wasm, wrapper] = process.argv.slice(1);
const { load, STATUS, PlatesShellsError } = await import(wrapper);
const m = await load(readFileSync(wasm));
const name = (status) => {
  const p = m.exports.rm_platesshells_wasm_status_name(status) >>> 0;
  const bytes = new Uint8Array(m.exports.memory.buffer, p);
  return new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
};
const out = [];
for (const [k, n] of [[0, 'ok'], [1, 'invalid_input'], [2, 'null_pointer'], [3, 'panic'],
  [4, 'unknown_error'], [100, 'bad_call'], [2 + 256 * 3, 'null_pointer'], [77, 'unknown']]) {
  if (name(k) !== n) throw new Error(`status ${k}: ${name(k)} != ${n}`);
  out.push(`${k}=${n}`);
}
if (STATUS.NULL_POINTER !== 2 || STATUS.PANIC !== 3 || STATUS.UNKNOWN_ERROR !== 4) throw new Error('STATUS');
for (const [precision, f] of [['f64', m.f64], ['f32', m.f32]]) {
  for (const probe of [() => f.spherePressure(1, -1), () => f.call('nope', [1, 2])]) {
    try { probe(); throw new Error('no error'); } catch (e) {
      if (!(e instanceof PlatesShellsError)) throw e;
      out.push(`${precision} ${e.status} ${e.code} ${e.input}`);
    }
  }
}
m.exports.rm_platesshells_wasm_args(0);
if (m.exports.rm_platesshells_wasm_call(19) !== 100) throw new Error('raw bad call');
console.log(out.join('\n'));
";

    const WASM_RADIUS: &str = r"
import { readFileSync } from 'node:fs';
const [wasm, wrapper] = process.argv.slice(1);
const { load } = await import(wrapper);
const m = await load(readFileSync(wasm));
for (const f of [m.f64, m.f32]) {
  try { f.spherePressure(1, -1); } catch (e) { console.log(e.status, e.code, e.input); }
}
";

    #[test]
    fn live_wasm_status_kinds_and_failures() {
        if !super::tool_present::tool_present("node", "--version") {
            return;
        }
        let text = node(WASM_KINDS);
        for expected in [
            "2=null_pointer",
            "3=panic",
            "4=unknown_error",
            "100=bad_call",
            "f64 513 invalid_input radius",
            "f32 513 invalid_input radius",
            "f64 100 bad_call ",
            "f32 100 bad_call ",
        ] {
            assert!(
                text.lines().any(|l| l == expected),
                "missing {expected:?} in {text}"
            );
        }
    }

    const PYTHON: &str = r"
import os, sys
os.environ['RICEMATH_PLATES_SHELLS_LIB'] = sys.argv[1]
sys.path.insert(0, sys.argv[2])
import pyrmathplatesshells as p
for f in (p.sphere_pressure, p.sphere_pressure_f32):
    try:
        f(1.0, -1.0)
    except p.InvalidInputError as e:
        print(e.status, e.kind_name, e.name)
    else:
        raise SystemExit('accepted')
";

    const C_SOURCE: &str = r#"
#include "ricemath_platesshells.h"
#include <stdio.h>
int main(void) {
    RmPlatesshellsResult2 a; RmPlatesshellsResult2_f32 b; RmPlatesshellsErrorDetail d;
    int32_t c = rm_platesshells_sphere_pressure(1.0, -1.0, &a, &d);
    printf("%d %s %s\n", (int)c, rm_platesshells_error_kind_name(c), d.field);
    c = rm_platesshells_sphere_pressure_f32(1.0F, -1.0F, &b, &d);
    printf("%d %s %s\n", (int)c, rm_platesshells_error_kind_name(c), d.field);
    return 0;
}
"#;

    const GO_SOURCE: &str = r#"package main

import (
	"errors"
	"fmt"
	"os"

	ps "ricemath.com/plates-shells"
)

func main() {
	_, e64 := ps.SpherePressure[float64](1, -1)
	_, e32 := ps.SpherePressure[float32](1, -1)
	for _, e := range []error{e64, e32} {
		var in *ps.InvalidInputError
		if !errors.Is(e, ps.ErrInvalidInput) || !errors.As(e, &in) {
			fmt.Println("accepted or wrong kind:", e)
			os.Exit(1)
		}
		fmt.Println("invalid_input", in.Name)
	}
}
"#;

    #[test]
    fn negative_radius_is_rejected_by_all_four_bindings() {
        // Rust core: the reference outcome.
        let core = ricemath_plates_shells::sphere_pressure(1.0_f64, -1.0).unwrap_err();
        assert_eq!(super::name_of(core), "radius");
        let dir = scratch();
        build(&["-p", "ricemath-plates-shells-capi"]);
        let release = dir.join("target/release");
        // C: header and static library, as the gate smoke test builds them.
        let c_file = dir.join("neg_radius.c");
        std::fs::write(&c_file, C_SOURCE).unwrap();
        if !super::tool_present::tool_present("cc", "--version") {
            return;
        }
        let mut cc = Command::new("cc");
        cc.args(["-std=c99", "-I"])
            .arg(Path::new(ROOT).join("capi/include"))
            .arg(&c_file);
        cc.arg(release.join("libricemath_plates_shells_capi.a"));
        cc.args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(dir.join("neg_radius"));
        run(cc);
        assert_eq!(run(Command::new(dir.join("neg_radius"))), REJECTED, "C");
        // Python over the same C library.
        if !super::tool_present::tool_present("python3", "--version") {
            return;
        }
        let mut python = Command::new("python3");
        python.args(["-I", "-c", PYTHON]);
        python.arg(release.join("libricemath_plates_shells_capi.so"));
        python.arg(Path::new(ROOT).join("python"));
        assert_eq!(run(python), REJECTED, "Python");
        // Wasm: the live module through its JavaScript wrapper.
        assert_eq!(node(WASM_RADIUS), REJECTED, "Wasm");
        // Go: a probe program in its own module that replaces the repository module.
        assert_eq!(go_probe(&[]), GO_REJECTED, "Go");
    }

    const GO_REJECTED: &str = "invalid_input radius\ninvalid_input radius\n";

    /// Runs the Go probe with the variables in `removed` taken out of its environment.
    fn go_probe(removed: &[&str]) -> String {
        let probe = if removed.is_empty() {
            "go-probe"
        } else {
            "go-probe-bare"
        };
        let go_dir = scratch().join(probe);
        std::fs::create_dir_all(&go_dir).unwrap();
        let module = "ricemath.com/plates-shells";
        let go_mod = format!(
            "module probe\n\ngo 1.24\n\nrequire {module} v0.0.0\n\nreplace {module} => {ROOT}/go\n"
        );
        std::fs::write(go_dir.join("go.mod"), go_mod).unwrap();
        std::fs::write(go_dir.join("main.go"), GO_SOURCE).unwrap();
        let mut go = Command::new("go");
        go.args(["run", "."])
            .current_dir(&go_dir)
            .env("GOFLAGS", "-mod=mod")
            .env("GOTOOLCHAIN", "local")
            .env("GOPROXY", "off");
        for name in removed {
            go.env_remove(name);
        }
        go_home_defaults(&mut go, removed);
        run(go)
    }

    /// A test runner with a reduced environment (no `HOME` and no `XDG_CACHE_HOME`) makes the
    /// go command stop, because it derives its build cache and `GOPATH` from those variables.
    /// When the probe environment cannot supply them, point them into the scratch folder.
    fn go_home_defaults(go: &mut Command, removed: &[&str]) {
        let has = |name: &str| {
            !removed.contains(&name) && std::env::var_os(name).is_some_and(|v| !v.is_empty())
        };
        let go_root = scratch().join("go-home");
        if !has("GOCACHE") && !has("HOME") && !has("XDG_CACHE_HOME") {
            go.env("GOCACHE", go_root.join("cache"));
        }
        if !has("GOPATH") && !has("HOME") {
            go.env("GOPATH", go_root.join("path"));
        }
    }

    #[test]
    fn go_probe_runs_without_home_in_the_environment() {
        if !super::tool_present::tool_present("go", "version") {
            return;
        }
        let removed = ["HOME", "XDG_CACHE_HOME", "GOCACHE", "GOPATH", "GOMODCACHE"];
        assert_eq!(go_probe(&removed), GO_REJECTED, "Go without HOME");
    }
}

/// F6: the original twenty functions state their citation limits and arithmetic type.
#[test]
fn scope_docs_state_citation_and_computation_type() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut count = 0;
    for module in [
        "plate",
        "circular",
        "circular_load",
        "annular",
        "navier",
        "levy",
        "membrane",
        "dome",
        "cylinder_edge",
    ] {
        let text = std::fs::read_to_string(root.join(format!("src/{module}.rs"))).unwrap();
        let mut docs = String::new();
        for line in text.lines() {
            let line = line.trim();
            if let Some(doc) = line.strip_prefix("///") {
                docs.push_str(doc);
                docs.push('\n');
            } else {
                if line.starts_with("pub fn ")
                    && (line.contains("<T: Float>") || line.starts_with("pub fn new("))
                {
                    let name = line
                        .split_whitespace()
                        .nth(2)
                        .unwrap()
                        .split('<')
                        .next()
                        .unwrap();
                    if !name.ends_with("_u")
                        && !name.ends_with("_propagate")
                        && name != "new_measured"
                    {
                        assert!(docs.contains("Source:"), "{name}: source");
                        assert!(docs.contains("Locator:"), "{name}: locator");
                        assert!(docs.contains("read:"), "{name}: read status");
                        assert!(
                            docs.contains("Computes in the caller's type"),
                            "{name}: computation type"
                        );
                        count += 1;
                    }
                }
                docs.clear();
            }
        }
    }
    assert_eq!(count, 20);
}

/// F9: exercise statuses which normal mechanics inputs cannot produce.
#[test]
fn wasm_wrapper_raises_each_injected_status_in_both_types() {
    let script = r"
import assert from 'node:assert/strict';
const {load, PlatesShellsError} = await import(process.argv[1]);
const memory = new WebAssembly.Memory({initial: 1});
const put = (offset, value) => new Uint8Array(memory.buffer, offset).set(new TextEncoder().encode(value + '\0'));
put(0, 'stand-in');
put(32, 'sphere_pressure');
put(1024 + 48, 'radius');
put(1024 + 80, 'injected detail');
let status = 0;
const exports = {
  memory,
  rm_platesshells_wasm_version: () => 0,
  rm_platesshells_wasm_function_count: () => 1,
  rm_platesshells_wasm_function_name: () => 32,
  rm_platesshells_wasm_args: () => 512,
  rm_platesshells_wasm_error_ptr: () => 1024,
  rm_platesshells_wasm_status_name: () => 64,
  rm_platesshells_wasm_call: () => status,
  rm_platesshells_wasm_call_f32: () => status,
};
const instantiate = WebAssembly.instantiate;
let module;
try {
  WebAssembly.instantiate = async () => ({exports});
  module = await load(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]));
} finally {
  WebAssembly.instantiate = instantiate;
}
let checked = 0;
for (const [kind, name] of [[2, 'null_pointer'], [3, 'panic'], [4, 'unknown_error']]) {
  put(64, name);
  for (const input of [0, 3]) {
    status = kind + 256 * input;
    for (const f of [module.f64, module.f32]) {
      assert.throws(() => f.spherePressure(1, 2), e => {
        assert.ok(e instanceof PlatesShellsError);
        assert.equal(e.name, 'PlatesShellsError');
        assert.equal(e.status, status);
        assert.equal(e.code, name);
        assert.equal(e.input, 'radius');
        assert.equal(e.reason, 'injected detail');
        return true;
      });
      checked++;
    }
  }
}
console.log(`Wasm injected statuses: ${checked} passed`);
";
    let wrapper = format!(
        "file://{}/wasm/js/plates-shells.js",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut command = std::process::Command::new("node");
    command.args(["--input-type=module", "-e", script, &wrapper]);
    assert_eq!(
        run(&mut command).trim(),
        "Wasm injected statuses: 12 passed"
    );
}

/// F8: convergence tests keep explicit spec bounds and distinguish truncation from rounding.
#[test]
fn convergence_bounds_have_spec_reasons() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for module in ["navier", "levy"] {
        let spec = std::fs::read_to_string(root.join(format!("spec/{module}.yaml"))).unwrap();
        assert!(spec.contains("property_bounds:"));
        assert!(spec.contains("navier_and_levy_agree_at_the_centre"));
        assert!(spec.contains("1e-6") && spec.contains("1e-3"));
        assert!(spec.contains("reason:") && spec.contains("truncation"));
        if module == "levy" {
            assert!(spec.contains("long_plate_centre_approaches_strip_deflection"));
            assert!(spec.contains("10*pi"));
        }
    }
}
