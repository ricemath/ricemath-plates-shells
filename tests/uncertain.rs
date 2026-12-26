//! Uncertainty contracts, reference derivatives, and independent sampling.
mod common;
use ricemath_plates_shells::uncertain::{Measured, UncertainError};

#[test]
fn given_bad_standard_deviation_when_constructed_then_error_is_explicit() {
    for s in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            Measured::new(1.0, s).map_err(UncertainError::from),
            Err(UncertainError::BadStdDev { input: "" })
        ));
    }
    assert_eq!(Measured::exact(2.0).std_dev(), 0.0);
}

#[test]
fn existing_plain_reference_routes_remain_valid() {
    common::replay::<f64, _>("sphere_pressure", "-", |c| {
        ricemath_plates_shells::sphere_pressure(c.arg(0), c.arg(1)).map(Vec::from)
    });
}

mod uncertain_support;
use ricemath_plates_shells::{Edge, Float, Plate, membrane::sphere_pressure_propagate};
use uncertain_support::{AnyError, plain, propagate, upper};

fn numbers(s: &str) -> Result<Vec<f64>, AnyError> {
    s.split(',')
        .map(|v| v.parse().map_err(Into::into))
        .collect()
}
fn close(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= 1e-9 * expected.abs().max(1e-13),
        "{label}: actual {actual:e}, expected {expected:e}"
    );
}

#[test]
fn given_all_scoped_functions_when_reference_replayed_then_derivatives_and_deviations_agree()
-> Result<(), AnyError> {
    for line in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let row: Vec<_> = line.split('\t').collect();
        let [name, method, args, stds, index, _value, gradient, std_dev]: [&str; 8] =
            row.try_into().map_err(|_| "columns")?;
        let edge = if method == "ss" {
            Edge::SimplySupported
        } else {
            Edge::Clamped
        };
        let x = numbers(args)?;
        let u = numbers(stds)?;
        let i: usize = index.parse()?;
        let results = propagate(name, edge, &x, &u)?;
        let (output, g) = results.get(i).ok_or("output")?;
        for (&actual, expected) in g.iter().zip(numbers(gradient)?) {
            close(actual, expected, name);
        }
        close(output.std_dev, std_dev.parse()?, name);
    }
    Ok(())
}

fn bits_and_exact<T: Float>(name: &str, edge: Edge, x: &[T], u: &[T]) -> Result<(), AnyError> {
    let expected = plain(name, edge, x)?;
    for (out, &value) in upper(name, edge, x, u)?.iter().zip(&expected) {
        assert_eq!(
            out.value.to_f64().to_bits(),
            value.to_f64().to_bits(),
            "{name}"
        );
    }
    let exact = vec![T::ZERO; x.len()];
    for (out, &value) in upper(name, edge, x, &exact)?.iter().zip(&expected) {
        assert_eq!(
            out.value.to_f64().to_bits(),
            value.to_f64().to_bits(),
            "{name}"
        );
        assert_eq!(out.std_dev.to_f64().to_bits(), 0.0_f64.to_bits(), "{name}");
    }
    Ok(())
}
#[test]
fn given_uncertain_and_exact_inputs_when_called_then_plain_bits_and_zero_deviation_are_preserved()
-> Result<(), AnyError> {
    for line in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let row: Vec<_> = line.split('\t').collect();
        let name = row.first().ok_or("name")?;
        let edge = if row.get(1) == Some(&"ss") {
            Edge::SimplySupported
        } else {
            Edge::Clamped
        };
        let x = numbers(row.get(2).ok_or("args")?)?;
        let u = numbers(row.get(3).ok_or("stds")?)?;
        bits_and_exact(name, edge, &x, &u)?;
        bits_and_exact(
            name,
            edge,
            &x.iter().copied().map(f32::from_f64).collect::<Vec<_>>(),
            &u.iter().copied().map(f32::from_f64).collect::<Vec<_>>(),
        )?;
    }
    Ok(())
}

#[test]
fn given_invalid_correlations_when_propagated_then_rejected_and_singular_psd_is_accepted()
-> Result<(), AnyError> {
    for r in [
        [[1.0, 0.2], [0.3, 1.0]],
        [[0.9, 0.0], [0.0, 1.0]],
        [[1.0, 1.01], [1.01, 1.0]],
        [[1.0, f64::NAN], [f64::NAN, 1.0]],
    ] {
        assert!(matches!(
            sphere_pressure_propagate([2.0, 3.0], [0.1, 0.2], Some(r)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    for (rho, expected) in [(1.0, 0.35), (-1.0, 0.05), (0.0, 0.25)] {
        let f = sphere_pressure_propagate([2.0, 3.0], [0.1, 0.2], Some([[1.0, rho], [rho, 1.0]]))?;
        close(
            f.fields.first().copied().ok_or("field")??.output.std_dev,
            expected,
            "correlation",
        );
    }
    let bad = [[1.0, 0.9, 0.9], [0.9, 1.0, -0.9], [0.9, -0.9, 1.0]];
    assert!(matches!(
        Plate::new_propagate([12.0, 1.0, 0.3], [0.0; 3], Some(bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    assert!(matches!(
        sphere_pressure_propagate([2.0, 3.0], [-0.1, 0.2], None),
        Err(UncertainError::BadStdDev { input: "p" })
    ));
    Ok(())
}

#[test]
fn given_each_ranged_input_when_two_sigma_reaches_limit_then_warning_names_input()
-> Result<(), AnyError> {
    for &(name, x, inputs) in LIMIT_CASES {
        for &(i, input, distance) in inputs {
            let mut u = vec![0.0; x.len()];
            *u.get_mut(i).ok_or("input")? = 0.6 * distance;
            let out = upper(name, Edge::Clamped, x, &u)?;
            assert!(out.iter().all(|v| v.warning.is_some()), "{name} {input}");
            // A physical patch corner can be nearer than the input limit.
            if name != "circular_patch" {
                assert!(
                    out.iter()
                        .any(|v| v.warning.is_some_and(|w| w.input == input)),
                    "{name} {input}: {out:?}"
                );
            }
        }
    }
    Ok(())
}

struct Random(u64);
impl Random {
    fn normal(&mut self) -> f64 {
        (0..12)
            .map(|_| {
                self.0 = self
                    .0
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) / 4_294_967_296.0 - 0.5
            })
            .sum()
    }
}
fn monte_carlo(
    name: &str,
    x: &[f64],
    u: &[f64],
    rho: Option<f64>,
    edge: Edge,
) -> Result<Vec<f64>, AnyError> {
    let mut random = Random(8_471_032);
    let mut means = vec![0.0; plain(name, edge, x)?.len()];
    let mut squares = means.clone();
    for sample in 1..=40_000 {
        let mut z: Vec<_> = x.iter().map(|_| random.normal()).collect();
        if let Some(rho) = rho {
            let a = *z.first().ok_or("normal")?;
            let b = z.get_mut(1).ok_or("normal")?;
            *b = rho * a + (1.0 - rho * rho).sqrt() * *b;
        }
        let v: Vec<_> = x
            .iter()
            .zip(u)
            .zip(z)
            .map(|((&x, &u), z)| x + u * z)
            .collect();
        for ((&y, mean), square) in plain(name, edge, &v)?
            .iter()
            .zip(&mut means)
            .zip(&mut squares)
        {
            let delta = y - *mean;
            *mean += delta / f64::from(sample);
            *square += delta * (y - *mean);
        }
    }
    Ok(squares.iter().map(|s| (s / 39_999.0).sqrt()).collect())
}
#[test]
fn given_five_functions_when_fixed_seed_sampled_then_deviations_cover_sampling()
-> Result<(), AnyError> {
    for (name, x) in [
        ("sphere_pressure", vec![3.0, 2.0]),
        ("ellipsoid_pressure", vec![3.0, 2.0, 1.0, 0.7]),
        ("spherical_dome_weight", vec![3.0, 2.0, 0.7]),
        ("annular_uniform", vec![12.0, 1.0, 0.3, 2.0, 0.4, 3.0, 0.7]),
        ("circular_patch", vec![12.0, 1.0, 0.3, 2.0, 3.0, 0.8, 0.8]),
    ] {
        let u: Vec<_> = x.iter().map(|v| v * 0.0001).collect();
        let sampled = monte_carlo(name, &x, &u, None, Edge::Clamped)?;
        for (out, mc) in upper(name, Edge::Clamped, &x, &u)?.iter().zip(sampled) {
            assert!(out.std_dev >= 0.99 * mc, "{name}: {} < {mc}", out.std_dev);
        }
    }
    let f =
        sphere_pressure_propagate([3.0, 2.0], [0.0003, 0.0002], Some([[1.0, 0.7], [0.7, 1.0]]))?;
    let mc = monte_carlo(
        "sphere_pressure",
        &[3.0, 2.0],
        &[0.0003, 0.0002],
        Some(0.7),
        Edge::Clamped,
    )?;
    for (v, &mc) in f.fields.into_iter().zip(&mc) {
        assert!(v?.output.std_dev >= 0.99 * mc);
    }
    Ok(())
}

#[test]
fn given_each_seam_from_both_sides_when_crossed_then_warns_with_full_gradient()
-> Result<(), AnyError> {
    for edge in [Edge::Clamped, Edge::SimplySupported] {
        for delta in [-0.00001, 0.00001] {
            for (name, x, index) in [
                (
                    "circular_point",
                    vec![12.0, 1.0, 0.3, 1.0, 3.0, 0.5 + delta],
                    5,
                ),
                (
                    "circular_patch",
                    vec![12.0, 1.0, 0.3, 1.0, 3.0, 0.5 + delta, 0.75],
                    5,
                ),
                (
                    "circular_patch",
                    vec![12.0, 1.0, 0.3, 1.0, 3.0, 0.2, 0.5 + delta],
                    6,
                ),
                (
                    "circular_patch",
                    vec![12.0, 1.0, 0.3, 1.0, 3.0, 0.3, 0.6 + delta],
                    6,
                ),
                (
                    "annular_uniform",
                    vec![12.0, 1.0, 0.3, 1.0, 0.5 + delta, 3.0, 0.75],
                    4,
                ),
                (
                    "annular_uniform",
                    vec![12.0, 1.0, 0.3, 1.0, 0.2, 3.0, 0.5 + delta],
                    6,
                ),
                (
                    "annular_inner_load",
                    vec![12.0, 1.0, 0.3, 1.0, 0.5 + delta, 3.0, 0.75],
                    4,
                ),
                (
                    "annular_inner_load",
                    vec![12.0, 1.0, 0.3, 1.0, 0.2, 3.0, 0.5 + delta],
                    6,
                ),
            ] {
                let mut u = vec![0.0; x.len()];
                *u.get_mut(index).ok_or("index")? = 0.001;
                assert!(
                    upper(name, edge, &x, &u)?
                        .iter()
                        .all(|v| v.warning.is_some()),
                    "{name}"
                );
                let many: Vec<_> = x.iter().map(|v| v * 0.001).collect();
                assert!(
                    upper(name, edge, &x, &many)?
                        .iter()
                        .all(|v| v.warning.is_some()),
                    "{name}"
                );
            }
        }
    }
    Ok(())
}

type LimitCase = (
    &'static str,
    &'static [f64],
    &'static [(usize, &'static str, f64)],
);
const LIMIT_CASES: &[LimitCase] = &[
    (
        "plate",
        &[12.0, 1.0, 0.3],
        &[
            (0, "e", 12.0),
            (1, "h", 1.0),
            (2, "nu", 0.2),
            (2, "nu", 1.3),
        ],
    ),
    (
        "circular_uniform",
        &[12.0, 1.0, 0.3, 2.0, 3.0, 0.7],
        &[
            (0, "e", 12.0),
            (1, "h", 1.0),
            (2, "nu", 0.2),
            (3, "a", 2.0),
            (5, "r", 0.7),
            (5, "r", 1.3),
        ],
    ),
    (
        "circular_point",
        &[12.0, 1.0, 0.3, 2.0, 3.0, 0.7],
        &[(5, "r", 0.7), (5, "r", 1.3)],
    ),
    (
        "circular_patch",
        &[12.0, 1.0, 0.3, 2.0, 3.0, 0.8, 0.7],
        &[(5, "c", 0.8), (5, "c", 1.2), (6, "r", 0.7), (6, "r", 1.3)],
    ),
    (
        "annular_uniform",
        &[12.0, 1.0, 0.3, 2.0, 0.4, 3.0, 0.7],
        &[(4, "b", 0.4), (4, "b", 1.6), (6, "r", 0.3), (6, "r", 1.3)],
    ),
    (
        "annular_inner_load",
        &[12.0, 1.0, 0.3, 2.0, 0.4, 3.0, 0.7],
        &[(4, "b", 0.4), (4, "b", 1.6), (6, "r", 0.3), (6, "r", 1.3)],
    ),
    ("sphere_pressure", &[3.0, 2.0], &[(1, "radius", 2.0)]),
    ("cylinder_pressure", &[3.0, 2.0], &[(1, "radius", 2.0)]),
    (
        "cone_pressure",
        &[3.0, 0.4, 2.0],
        &[(1, "alpha", 0.4), (1, "alpha", 1.2), (2, "r0", 2.0)],
    ),
    (
        "ellipsoid_pressure",
        &[3.0, 2.0, 1.0, 0.7],
        &[
            (1, "a", 2.0),
            (2, "b", 1.0),
            (3, "phi", 0.7),
            (3, "phi", 2.5),
        ],
    ),
    (
        "torus_pressure",
        &[3.0, 1.0, 2.0, 0.7],
        &[(1, "a", 1.0), (2, "r0", 1.0)],
    ),
    (
        "spherical_dome_weight",
        &[3.0, 2.0, 0.7],
        &[(1, "radius", 2.0), (2, "phi", 0.7), (2, "phi", 2.5)],
    ),
    (
        "spherical_dome_snow",
        &[3.0, 2.0, 0.7],
        &[(1, "radius", 2.0), (2, "phi", 0.7), (2, "phi", 0.9)],
    ),
    (
        "conical_roof_weight",
        &[3.0, 0.4, 2.0],
        &[(1, "alpha", 0.4), (1, "alpha", 1.2), (2, "s", 2.0)],
    ),
];

#[test]
fn given_linked_patch_inputs_when_corner_crossed_then_full_side_covariance_is_preserved()
-> Result<(), AnyError> {
    use ricemath_plates_shells::circular_load::circular_patch_propagate;
    for edge in [Edge::Clamped, Edge::SimplySupported] {
        for delta in [-0.00001, 0.00001] {
            for rho in [-0.9, 0.0, 0.9] {
                let x = [12.0, 1.0, 0.3, 2.0, 3.0, 0.8, 0.8 + delta];
                let mut u = [0.0; 7];
                *u.get_mut(5).ok_or("c")? = 0.001;
                *u.get_mut(6).ok_or("r")? = 0.001;
                let mut r: [[f64; 7]; 7] = core::array::from_fn(|i| {
                    core::array::from_fn(|j| if i == j { 1.0 } else { 0.0 })
                });
                if let Some(row) = r.get_mut(5) {
                    if let Some(v) = row.get_mut(6) {
                        *v = rho;
                    }
                }
                if let Some(row) = r.get_mut(6) {
                    if let Some(v) = row.get_mut(5) {
                        *v = rho;
                    }
                }
                for out in circular_patch_propagate(edge, x, u, Some(r))?.fields {
                    let out = out?;
                    assert!(out.output.warning.is_some());
                    let variance: f64 = out
                        .gradient
                        .iter()
                        .zip(u)
                        .enumerate()
                        .map(|(i, (&gi, ui))| {
                            out.gradient
                                .iter()
                                .zip(u)
                                .enumerate()
                                .map(|(j, (&gj, uj))| {
                                    gi * ui
                                        * gj
                                        * uj
                                        * r.get(i)
                                            .and_then(|row| row.get(j))
                                            .copied()
                                            .unwrap_or(0.0)
                                })
                                .sum::<f64>()
                        })
                        .sum();
                    close(
                        out.output.std_dev,
                        variance.max(0.0).sqrt(),
                        "corner full gradient",
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn given_extreme_exact_inputs_when_called_then_unused_derivatives_do_not_hide_plain_values()
-> Result<(), AnyError> {
    let x = [1e300_f64, 1e-100, 0.3, 1.0, 0.0, 0.0];
    let f = upper("circular_uniform", Edge::Clamped, &x, &[0.0; 6])?;
    let expected = plain("circular_uniform", Edge::Clamped, &x)?;
    for (v, p) in f.iter().zip(expected) {
        assert_eq!(v.value.to_bits(), p.to_bits());
        assert_eq!(v.std_dev.to_bits(), 0.0_f64.to_bits());
    }
    Ok(())
}
