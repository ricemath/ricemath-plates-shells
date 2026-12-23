//! Given a point force off the centre of a circular plate, verify references, limits and errors.

use ricemath_plates_shells::circular_load::circular_point;
use ricemath_plates_shells::circular_offcentre::circular_offcentre;
use ricemath_plates_shells::{Edge, Error, Float, Plate};

fn references<T: Float>(data: &str, max_terms: u32) -> usize {
    let mut checked = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let edge = if fields[1] == "clamped" {
            Edge::Clamped
        } else {
            Edge::SimplySupported
        };
        let args: Vec<f64> = fields[3].split(',').map(|s| s.parse().unwrap()).collect();
        let terms: u32 = fields[3].rsplit(',').next().unwrap().parse().unwrap();
        if terms > max_terms {
            continue;
        }
        let plate = Plate::new(
            T::from_f64(args[0]),
            T::from_f64(args[1]),
            T::from_f64(args[2]),
        )
        .unwrap();
        let at = [T::from_f64(args[6]), T::from_f64(args[7])];
        let result = circular_offcentre(
            &plate,
            edge,
            T::from_f64(args[3]),
            T::from_f64(args[4]),
            T::from_f64(args[5]),
            at,
            terms,
        )
        .unwrap();
        let index: usize = fields[4].parse().unwrap();
        let oracle: f64 = fields[6].parse().unwrap();
        let scale: f64 = fields[7].parse().unwrap();
        let k: f64 = fields[8].parse().unwrap();
        assert!(
            (result[index].to_f64() - oracle).abs() <= k * T::EPSILON.to_f64() * scale,
            "{line}: got {}",
            result[index]
        );
        checked += 1;
    }
    checked
}

#[test]
fn given_independent_references_when_both_types_then_agree() {
    let data = include_str!("data/circular_offcentre.tsv");
    assert_eq!(references::<f64>(data, u32::MAX), 432);
    assert!(references::<f32>(data, 200) > 200);
}

#[test]
fn given_load_at_centre_when_evaluated_then_present_centre_load_functions() {
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
        for (c, tol) in [(0.0, 0.0), (1e-9, 1e-7)] {
            let got = circular_offcentre(&plate, edge, 2.0, 3.0, c, [0.7, 1.1], 12).unwrap();
            let want = circular_point(&plate, edge, 2.0, 3.0, 0.7).unwrap();
            for (g, w) in got.iter().zip([want[0], want[2], want[3], 0.0]) {
                assert!(
                    (g - w).abs() <= tol * (1.0 + w.abs()),
                    "{edge:?} {c}: {got:?} {want:?}"
                );
            }
        }
    }
}

#[test]
fn given_load_positions_when_swapped_then_deflection_is_reciprocal() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        let one = circular_offcentre(&plate, edge, 1.0, 2.0, 0.3, [0.6, 1.0], 120).unwrap();
        let two = circular_offcentre(&plate, edge, 1.0, 2.0, 0.6, [0.3, 1.0], 120).unwrap();
        assert!((one[0] - two[0]).abs() < 1e-13);
        let flip = circular_offcentre(&plate, edge, 1.0, 2.0, 0.3, [0.6, -1.0], 120).unwrap();
        assert!((one[0] - flip[0]).abs() < 1e-13 && (one[3] + flip[3]).abs() < 1e-13);
    }
}

#[test]
fn given_edge_conditions_when_at_the_edge_then_they_hold() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    for theta in [0.4, 2.5, 3.1] {
        let clamped = circular_offcentre(&plate, Edge::Clamped, 1.0, 2.0, 0.5, [1.0, theta], 150);
        let ss = circular_offcentre(
            &plate,
            Edge::SimplySupported,
            1.0,
            2.0,
            0.5,
            [1.0, theta],
            150,
        );
        let (clamped, ss) = (clamped.unwrap(), ss.unwrap());
        assert!(clamped[0].abs() < 1e-14 && ss[0].abs() < 1e-14);
        assert!(
            clamped[3].abs() < 1e-12 && ss[1].abs() < 1e-12,
            "{clamped:?} {ss:?}"
        );
    }
}

#[test]
fn given_invalid_arguments_when_called_then_named_errors_in_argument_order() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let e = Edge::Clamped;
    let check = |result: Result<[f64; 4], Error>, field: &str| {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == field));
    };
    for a in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        check(
            circular_offcentre(&plate, e, a, 1.0, 0.5, [0.2, 1.0], 9),
            "a",
        );
    }
    check(
        circular_offcentre(&plate, e, 1.0, f64::NAN, 0.5, [0.2, 1.0], 9),
        "p",
    );
    for c in [-0.1, 1.0, 2.0, f64::NAN, f64::INFINITY] {
        check(
            circular_offcentre(&plate, e, 1.0, 1.0, c, [0.2, 1.0], 9),
            "c",
        );
    }
    for at in [
        [0.0, 1.0],
        [1.5, 1.0],
        [f64::NAN, 1.0],
        [0.2, f64::NAN],
        [0.5, 0.0],
    ] {
        check(circular_offcentre(&plate, e, 1.0, 1.0, 0.5, at, 9), "at");
    }
    check(
        circular_offcentre(&plate, e, 1.0, 1.0, 0.5, [0.2, 1.0], 0),
        "terms",
    );
    check(
        circular_offcentre(&plate, e, 1e200, 1e200, 0.5e200, [0.2e200, 1.0], 9),
        "result",
    );
    let zero = circular_offcentre(&plate, e, 1.0, 0.0, 0.5, [0.2, 1.0], 9).unwrap();
    assert!(zero.iter().all(|v| *v == 0.0));
}
