//! Uncertainty contracts, reference derivatives, and independent sampling.
mod common;
use ricemath_plates_shells::uncertain::{Measured, UncertainError};

#[test]
fn given_bad_standard_deviation_when_constructed_then_error_is_explicit() {
    for s in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            Measured::new(1.0, s),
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
