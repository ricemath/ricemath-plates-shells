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

/// Valid inputs and public argument names, flattened only for the test dispatcher.
fn input_cases() -> Vec<(&'static str, Vec<f64>, Vec<&'static str>)> {
    let mut cases = Vec::new();
    let mut add = |function, values: &[f64], names: &'static str| {
        cases.push((
            function,
            values.to_vec(),
            names.split_whitespace().collect(),
        ));
    };
    add("plate", &[12.0, 1.0, 0.3], "e h nu");
    for (function, load) in [("circular_uniform", "q"), ("circular_point", "p")] {
        let names = if load == "q" {
            "e h nu a q r"
        } else {
            "e h nu a p r"
        };
        add(function, &[12.0, 1.0, 0.3, 2.0, 1.0, 1.0], names);
    }
    add(
        "circular_patch",
        &[12.0, 1.0, 0.3, 2.0, 1.0, 1.0, 1.0],
        "e h nu a q c r",
    );
    for (function, names) in [
        ("annular_uniform", "e h nu a b q r"),
        ("annular_inner_load", "e h nu a b p r"),
        ("cylinder_edge", "e h nu radius m0 q0 x"),
    ] {
        let b = if function == "cylinder_edge" {
            1.0
        } else {
            0.5
        };
        add(function, &[12.0, 1.0, 0.3, 2.0, b, 1.0, 1.0], names);
    }
    for function in ["navier_uniform", "levy_simply_supported", "levy_clamped"] {
        add(
            function,
            &[12.0, 1.0, 0.3, 2.0, 4.0, 1.0, 1.0, 0.5, 1.0],
            "e h nu size size q at at",
        );
    }
    add(
        "navier_patch",
        &[
            12.0, 1.0, 0.3, 2.0, 4.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0,
        ],
        "e h nu size size q patch patch patch patch at at",
    );
    add(
        "navier_point",
        &[12.0, 1.0, 0.3, 2.0, 4.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0],
        "e h nu size size p load load at at",
    );
    for function in ["sphere_pressure", "cylinder_pressure"] {
        add(function, &[1.0, 2.0], "p radius");
    }
    add("cone_pressure", &[1.0, 0.5, 2.0], "p alpha r0");
    add("ellipsoid_pressure", &[1.0, 2.0, 1.0, 0.5], "p a b phi");
    add("torus_pressure", &[1.0, 1.0, 2.0, 0.5], "p a r0 phi");
    add("spherical_dome_weight", &[1.0, 2.0, 0.5], "g radius phi");
    add("spherical_dome_snow", &[1.0, 2.0, 0.5], "s radius phi");
    add("conical_roof_weight", &[1.0, 0.5, 2.0], "g alpha s");
    cases
}

fn nonfinite_inputs<T: Float>() {
    // Given valid inputs, when each float (including each array entry) is nonfinite,
    // then InvalidInput names its public argument. Two bad arguments name the first.
    for (function, valid, names) in input_cases() {
        for edge in [Edge::SimplySupported, Edge::Clamped] {
            assert!(call::<T>(function, edge, &valid).is_ok(), "{function}");
            for (i, name) in names.iter().enumerate() {
                for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                    let mut args = valid.clone();
                    args[i] = bad;
                    assert_eq!(
                        name_of(call::<T>(function, edge, &args).unwrap_err()),
                        *name,
                        "{function} input {i} = {bad}"
                    );
                    for j in i + 1..names.len() {
                        args[j] = bad;
                        assert_eq!(
                            name_of(call::<T>(function, edge, &args).unwrap_err()),
                            *name,
                            "{function} inputs {i}, {j} = {bad}"
                        );
                        args[j] = valid[j];
                    }
                }
            }
        }
    }
}

#[test]
fn every_nonfinite_input_and_first_error_f64() {
    nonfinite_inputs::<f64>();
}

#[test]
fn every_nonfinite_input_and_first_error_f32() {
    nonfinite_inputs::<f32>();
}

fn boundary<T: Float>(function: &str, index: usize, samples: &[(f64, bool)]) {
    let (_, valid, names) = input_cases().into_iter().find(|c| c.0 == function).unwrap();
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        for &(value, accepted) in samples {
            let mut args = valid.clone();
            args[index] = value;
            let result = call::<T>(function, edge, &args);
            if accepted {
                assert!(
                    result.is_ok(),
                    "{function} input {index} = {value}: {result:?}"
                );
            } else {
                assert_eq!(
                    name_of(result.unwrap_err()),
                    names.get(index).copied().unwrap_or("terms"),
                    "{function} input {index} = {value}"
                );
            }
        }
    }
}

/// Exercises the endpoint and a distinct neighbour on each side in both float types.
fn endpoint<T: Float>(function: &str, index: usize, end: f64, accepted: [bool; 3]) {
    let delta = 1.0 / 65_536.0;
    let samples: Vec<_> = [-delta, 0.0, delta]
        .into_iter()
        .zip(accepted)
        .map(|(offset, ok)| (end + offset, ok))
        .collect();
    boundary::<T>(function, index, &samples);
}

fn spec_boundaries<T: Float>() {
    // Given each spec interval, when on and beside an endpoint, then its closure is respected.
    for (function, _, names) in input_cases() {
        for (i, name) in names.iter().enumerate() {
            if matches!(*name, "e" | "h" | "radius" | "size" | "a" | "b" | "r0") {
                if function.starts_with("annular") && matches!(*name, "a" | "b")
                    || function == "torus_pressure" && *name == "r0"
                {
                    continue;
                }
                if matches!(*name, "size" | "a") && names.contains(&"e") {
                    // Compatible geometry for the positive side is scaled in a separate test.
                    boundary::<T>(function, i, &[(-1.0 / 65_536.0, false), (0.0, false)]);
                } else {
                    endpoint::<T>(function, i, 0.0, [false, false, true]);
                }
            }
        }
    }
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
        boundary::<T>(function, 4, &[(2.0, false), (2.01, false)]);
        // Keep the evaluation radius within the ring as the hole approaches a.
        for b in [0.02, 1.98, 2.0 - 1.0 / 65_536.0] {
            for edge in [Edge::SimplySupported, Edge::Clamped] {
                let args = [12.0, 1.0, 0.0, 2.0, b, 1.0, 2.0];
                assert!(
                    call::<T>(function, edge, &args)
                        .unwrap()
                        .iter()
                        .all(|v| v.is_finite())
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
fn every_spec_range_endpoint_f64() {
    spec_boundaries::<f64>();
}

#[test]
fn every_spec_range_endpoint_f32() {
    spec_boundaries::<f32>();
}

#[test]
fn levy_exponential_ratios_stay_finite_for_both_types() {
    // Given b/a = 4 with 401 terms, or first-term t > 90, every output stays finite.
    assert!(core::f32::consts::PI * 64.0 / 2.0 > 90.0);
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

fn finite_or_error<T: Float>(result: R<T>, context: &str, bad: &mut Vec<String>) {
    if let Ok(values) = result {
        if !values.iter().all(|v| v.is_finite()) {
            bad.push(format!("{context}: {values:?}"));
        }
    }
}

fn extreme_inputs<T: Float>() {
    // D3.6, D3.7: Given subnormal dimensions and largest finite loads,
    // when evaluated, then success must never silently contain NaN or infinity.
    let tiny = 16.0 * T::MIN_POSITIVE.to_f64() * T::EPSILON.to_f64();
    let mut bad = Vec::new();
    for (function, valid, names) in input_cases() {
        for (i, name) in names.iter().enumerate() {
            if matches!(*name, "q" | "p" | "g" | "m0" | "q0")
                || function == "spherical_dome_snow" && *name == "s"
            {
                for value in [T::MAX.to_f64(), -T::MAX.to_f64()] {
                    let mut args = valid.clone();
                    args[i] = value;
                    for edge in [Edge::SimplySupported, Edge::Clamped] {
                        finite_or_error(
                            call::<T>(function, edge, &args),
                            &format!("{function} {edge:?} {name}={value:e}"),
                            &mut bad,
                        );
                    }
                }
            }
            if matches!(*name, "radius" | "a" | "b" | "r0" | "size") {
                let mut args = valid.clone();
                args[i] = tiny;
                // Scale the whole geometry so coupled range checks do not mask arithmetic.
                if names.contains(&"e") {
                    for (j, other) in names.iter().enumerate().skip(3) {
                        if matches!(
                            *other,
                            "a" | "b" | "r" | "c" | "size" | "at" | "load" | "patch"
                        ) {
                            args[j] *= tiny;
                        }
                    }
                    args[i] = valid[i] * tiny;
                }
                finite_or_error(
                    call::<T>(function, Edge::Clamped, &args),
                    &format!("{function} subnormal {name}"),
                    &mut bad,
                );
            }
        }
    }
    assert!(
        bad.is_empty(),
        "silent nonfinite outputs:\n{}",
        bad.join("\n")
    );
}

#[test]
fn extreme_loads_and_subnormal_dimensions_f64() {
    extreme_inputs::<f64>();
}

#[test]
fn extreme_loads_and_subnormal_dimensions_f32() {
    extreme_inputs::<f32>();
}

#[test]
fn circular_overflow_is_an_error_in_the_affected_type() {
    // D3.8, D3.28: Given finite arguments whose derived scale overflows,
    // when circular_uniform runs, then it returns an error in that type.
    let single = Plate::new(12.0_f32, 1.0, 0.0).unwrap();
    let double = Plate::new(12.0_f64, 1.0, 0.0).unwrap();
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        let wider = circular_uniform(&double, edge, 1e10, 1.0, 0.0).unwrap();
        assert!(wider.iter().all(|v| v.is_finite()));
        assert!(
            circular_uniform(&single, edge, 1e10, 1.0, 0.0).is_err(),
            "f32 q a^4 / D overflow must be rejected: {edge:?}"
        );
        assert!(
            circular_uniform(&single, edge, 1e20, 1.0, 0.0).is_err(),
            "f32 a^2 overflow must be rejected: {edge:?}"
        );
        assert!(
            circular_uniform(&double, edge, 1e160, 1.0, 0.0).is_err(),
            "f64 a^2 overflow must be rejected: {edge:?}"
        );
    }
}

#[test]
fn public_error_display_names_the_argument_and_reason() {
    // D3.29, D3.30: Given a public input error, when formatted,
    // then Display includes the same argument and reason as InvalidInput.
    let error = sphere_pressure(f64::NAN, 1.0).unwrap_err();
    match error {
        Error::InvalidInput { name, reason } => {
            assert_eq!(name, "p");
            assert_ne!(reason, "");
            assert_eq!(error.to_string(), format!("invalid input {name}: {reason}"));
        }
        _ => panic!("unexpected error: {error:?}"),
    }
}

#[test]
fn edge_selection_changes_each_axisymmetric_solution() {
    // D3.25: Given an interior evaluation point, when the edge changes,
    // then each circular and annular function gives a different deflection.
    for (function, args, _) in input_cases() {
        if function.starts_with("circular") || function.starts_with("annular") {
            let ss = call::<f64>(function, Edge::SimplySupported, &args).unwrap();
            let cl = call::<f64>(function, Edge::Clamped, &args).unwrap();
            assert!((ss[0] - cl[0]).abs() > 1e-8, "{function}: {ss:?} {cl:?}");
        }
    }
}

fn logarithm_switches<T: Float>() {
    // D3.27: Given neighbouring radii around r/a = 1/2 (and a/r = 2),
    // when patch and annular functions run, then their outputs remain continuous.
    for (function, mut args, _) in input_cases() {
        if function == "circular_patch" || function.starts_with("annular") {
            let last = args.len() - 1;
            let delta = T::EPSILON.to_f64();
            for edge in [Edge::SimplySupported, Edge::Clamped] {
                args[last] = 1.0;
                let centre = call::<T>(function, edge, &args).unwrap();
                for radius in [1.0 - delta, 1.0 + delta] {
                    args[last] = radius;
                    let beside = call::<T>(function, edge, &args).unwrap();
                    for (a, b) in centre.iter().zip(beside) {
                        let scale = a.to_f64().abs().max(1.0);
                        assert!(
                            (a.to_f64() - b.to_f64()).abs() <= 64.0 * delta * scale,
                            "{function} {edge:?}: {a:?}, {b:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn logarithm_switches_are_continuous_for_both_types() {
    logarithm_switches::<f64>();
    logarithm_switches::<f32>();
}

#[test]
fn cylinder_far_field_decays_without_nan() {
    // D3.24: Given beta*x > 700, when evaluated, then the result is tiny and finite.
    let p = Plate::new(12.0_f64, 1.0, 0.0).unwrap();
    let beta = (p.e * p.h / (4.0 * p.d)).sqrt().sqrt();
    for factor in [701.0, 1000.0] {
        let values = cylinder_edge(&p, 1.0, [1.0, 1.0], factor / beta).unwrap();
        assert!(values.iter().all(|v| v.is_finite() && v.abs() < 1e-300));
    }
    let p = Plate::new(12.0_f32, 1.0, 0.0).unwrap();
    let values = cylinder_edge(&p, 1.0, [1.0, 1.0], 1000.0).unwrap();
    assert!(
        values
            .iter()
            .all(|v| v.is_finite() && v.abs() < f32::MIN_POSITIVE)
    );
}

#[test]
fn plate_rigidity_underflow_is_rejected() {
    // D3.5: Given positive finite e and h, when D rounds to zero,
    // then Plate::new returns InvalidInput naming h.
    assert_eq!(
        name_of(Plate::new(1.0_f32, f32::MIN_POSITIVE, 0.0).unwrap_err()),
        "h"
    );
    assert_eq!(
        name_of(Plate::new(1.0_f64, f64::MIN_POSITIVE, 0.0).unwrap_err()),
        "h"
    );
}

fn circular_near_edge<T: Float>() {
    // D3.12: Given r = (1 - 2^-20) a, when evaluated,
    // then w agrees with the factored form and reaches zero at the edge.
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
fn circular_factored_edge_limit_for_both_types() {
    circular_near_edge::<f64>();
    circular_near_edge::<f32>();
}

#[test]
fn ellipsoid_hoop_force_crosses_zero() {
    // D3.20: Given phi = pi/2 and b = 1, when a crosses sqrt(2),
    // then the hoop force changes sign and remains finite.
    let critical = 2.0_f64.sqrt();
    let low = ellipsoid_pressure(1.0, critical - 1e-6, 1.0, core::f64::consts::FRAC_PI_2).unwrap();
    let high = ellipsoid_pressure(1.0, critical + 1e-6, 1.0, core::f64::consts::FRAC_PI_2).unwrap();
    assert!(low[1] > 0.0 && high[1] < 0.0);
    assert!(low.iter().chain(high.iter()).all(|v| v.is_finite()));
}

#[test]
fn small_positive_plate_dimensions_are_accepted() {
    // Given the positive side of each size/radius lower bound with compatible geometry,
    // when the plate is scaled down, then all functions still accept it.
    for (function, mut args, names) in input_cases() {
        if names.contains(&"e") && function != "plate" {
            for (i, name) in names.iter().enumerate().skip(3) {
                if matches!(
                    *name,
                    "a" | "b" | "r" | "c" | "size" | "at" | "load" | "patch" | "radius" | "x"
                ) {
                    args[i] /= 65_536.0;
                }
            }
            for edge in [Edge::SimplySupported, Edge::Clamped] {
                assert!(call::<f64>(function, edge, &args).is_ok(), "{function}");
                assert!(call::<f32>(function, edge, &args).is_ok(), "{function}");
            }
        }
    }
}
