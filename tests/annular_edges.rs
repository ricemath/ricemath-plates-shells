//! Given annular loads and edge pairs, verify references, equilibrium and input errors.

mod common;

use common::Case;
use ricemath_plates_shells::annular_edges::{AnnularEdge, annular_ring, annular_uniform_edges};
use ricemath_plates_shells::{Edge, Error, Float, Plate};

fn legacy<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let outer = if c.edge() == Edge::Clamped {
        AnnularEdge::Clamped
    } else {
        AnnularEdge::SimplySupported
    };
    Ok(annular_uniform_edges(
        &c.plate()?,
        [AnnularEdge::Free, outer],
        c.arg(3),
        c.arg(4),
        c.arg(5),
        c.arg(6),
    )?
    .to_vec())
}

#[test]
fn given_existing_cases_when_generalized_then_same_within_original_bounds() {
    for method in ["ss", "clamped"] {
        common::replay::<f64, _>("annular_uniform", method, legacy);
        common::replay::<f32, _>("annular_uniform", method, legacy);
    }
}

#[test]
fn given_ring_when_crossing_load_then_continuous_bending_and_shear_jump() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let edges = [AnnularEdge::Clamped, AnnularEdge::Free];
    let left = annular_ring(&plate, edges, 1.0, 0.2, 3.0, 0.6, 0.6 - 1e-9).unwrap();
    let right = annular_ring(&plate, edges, 1.0, 0.2, 3.0, 0.6, 0.6).unwrap();
    for (l, r) in left.iter().zip(right).take(4) {
        assert!((l - r).abs() < 1e-7);
    }
    assert!((right[4] - left[4] + 3.0 / (2.0 * core::f64::consts::PI * 0.6)).abs() < 1e-7);
}

fn edge(value: &str) -> AnnularEdge {
    match value {
        "ss" => AnnularEdge::SimplySupported,
        "clamped" => AnnularEdge::Clamped,
        "guided" => AnnularEdge::Guided,
        "free" => AnnularEdge::Free,
        _ => panic!("unknown edge {value}"),
    }
}

fn references<T: Float>(data: &str) {
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let edges: Vec<_> = fields[1].split(',').map(edge).collect();
        let args: Vec<T> = fields[3]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let plate = Plate::new(args[0], args[1], args[2]).unwrap();
        let edges = [edges[0], edges[1]];
        let result = if fields[0] == "annular_ring" {
            annular_ring(&plate, edges, args[3], args[4], args[5], args[6], args[7])
        } else {
            annular_uniform_edges(&plate, edges, args[3], args[4], args[5], args[7])
        }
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
    }
}

#[test]
fn given_independent_references_when_both_types_then_agree() {
    references::<f64>(include_str!("data/annular_edges.tsv"));
    references::<f32>(include_str!("data/annular_edges_f32.tsv"));
}

#[test]
fn given_all_supported_pairs_when_loaded_then_edges_and_equilibrium_hold() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let choices = [
        AnnularEdge::SimplySupported,
        AnnularEdge::Clamped,
        AnnularEdge::Guided,
        AnnularEdge::Free,
    ];
    for inner in choices {
        for outer in choices {
            if [inner, outer]
                .iter()
                .all(|e| matches!(e, AnnularEdge::Guided | AnnularEdge::Free))
            {
                continue;
            }
            for ring in [false, true] {
                let eval = |r| {
                    if ring {
                        annular_ring(&plate, [inner, outer], 2.0, 0.4, 3.0, 1.2, r).unwrap()
                    } else {
                        annular_uniform_edges(&plate, [inner, outer], 2.0, 0.4, 3.0, r).unwrap()
                    }
                };
                let low = eval(0.4);
                let high = eval(2.0);
                for (edge, state) in [(inner, low), (outer, high)] {
                    let indices = match edge {
                        AnnularEdge::SimplySupported => [0, 2],
                        AnnularEdge::Clamped => [0, 1],
                        AnnularEdge::Guided => [1, 4],
                        AnnularEdge::Free => [2, 4],
                    };
                    for i in indices {
                        assert!(state[i].abs() < 1e-10, "{inner:?}/{outer:?} {state:?}");
                    }
                }
                let load = if ring {
                    3.0
                } else {
                    3.0 * core::f64::consts::PI * (4.0 - 0.16)
                };
                let reaction = -2.0 * core::f64::consts::PI * (2.0 * high[4] - 0.4 * low[4]);
                assert!((reaction - load).abs() < 1e-10);
            }
        }
    }
}

#[test]
fn given_invalid_arguments_when_called_then_named_errors_in_argument_order() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let edges = [AnnularEdge::Clamped, AnnularEdge::Free];
    let check = |result, field| {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == field));
    };
    for a in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        check(annular_uniform_edges(&plate, edges, a, 0.2, 1.0, 0.5), "a");
        check(annular_ring(&plate, edges, a, 0.2, 1.0, 0.4, 0.5), "a");
    }
    for b in [0.0, -1.0, 1.0, 2.0, f64::NAN, f64::INFINITY] {
        check(annular_uniform_edges(&plate, edges, 1.0, b, 1.0, 0.5), "b");
        check(annular_ring(&plate, edges, 1.0, b, 1.0, 0.4, 0.5), "b");
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        check(
            annular_uniform_edges(&plate, edges, 1.0, 0.2, value, 0.5),
            "q",
        );
        check(annular_ring(&plate, edges, 1.0, 0.2, value, 0.4, 0.5), "p");
    }
    for radius in [0.1, 1.1, f64::NAN, f64::INFINITY] {
        check(
            annular_uniform_edges(&plate, edges, 1.0, 0.2, 1.0, radius),
            "r",
        );
        check(annular_ring(&plate, edges, 1.0, 0.2, 1.0, radius, 0.5), "c");
        check(annular_ring(&plate, edges, 1.0, 0.2, 1.0, 0.4, radius), "r");
    }
    for inner in [AnnularEdge::Guided, AnnularEdge::Free] {
        for outer in [AnnularEdge::Guided, AnnularEdge::Free] {
            check(
                annular_uniform_edges(&plate, [inner, outer], 1.0, 0.2, 0.0, 0.5),
                "edges",
            );
            check(
                annular_ring(&plate, [inner, outer], 1.0, 0.2, 1.0, 0.4, 0.5),
                "edges",
            );
        }
    }
    check(
        annular_uniform_edges(&plate, edges, 1e200, 1e199, 1e200, 5e199),
        "result",
    );
}

#[test]
fn given_ring_response_when_force_and_geometry_scale_then_reciprocity_and_units_hold() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    for inner in [
        AnnularEdge::SimplySupported,
        AnnularEdge::Clamped,
        AnnularEdge::Guided,
        AnnularEdge::Free,
    ] {
        for outer in [AnnularEdge::SimplySupported, AnnularEdge::Clamped] {
            let edges = [inner, outer];
            let original = annular_ring(&plate, edges, 1.0, 0.2, 3.0, 0.4, 0.7).unwrap();
            let reciprocal = annular_ring(&plate, edges, 1.0, 0.2, 3.0, 0.7, 0.4).unwrap();
            assert!((original[0] - reciprocal[0]).abs() < 1e-12);
            let scaled = annular_ring(&plate, edges, 10.0, 2.0, -6.0, 4.0, 7.0).unwrap();
            for ((value, reference), factor) in scaled
                .iter()
                .zip(original)
                .zip([-200.0, -20.0, -2.0, -2.0, -0.2])
            {
                assert!((value - factor * reference).abs() < 1e-11);
            }
            let zero = annular_ring(&plate, edges, 1.0, 0.2, 0.0, 0.4, 0.7).unwrap();
            assert!(zero.iter().all(|v| v.abs() <= f64::MIN_POSITIVE));
        }
    }
}
