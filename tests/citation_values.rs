//! Equation checks for the independently written plate and shell derivations.

mod common;

use common::Case;
use core::f64::consts::PI;
use ricemath_plates_shells::annular_edges::{AnnularEdge, annular_ring, annular_uniform_edges};
use ricemath_plates_shells::circular_offcentre::circular_offcentre;
use ricemath_plates_shells::convergence::series_sum_aitken;
use ricemath_plates_shells::levy_edges::{
    LevyEdge, levy_edges_hydrostatic, levy_edges_point, levy_edges_uniform,
};
use ricemath_plates_shells::{
    Edge, Error, Float, Plate, annular_inner_load, annular_uniform, circular_patch, circular_point,
    circular_uniform, conical_roof_weight, cylinder_edge, ellipsoid_pressure, levy_clamped,
    levy_simply_supported, navier_patch, navier_point, navier_uniform, spherical_dome_snow,
    spherical_dome_weight, torus_pressure,
};

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}

fn uniform<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(circular_uniform(&c.plate::<T>()?, c.edge(), c.arg(3), c.arg(4), c.arg(5))?.to_vec())
}

#[test]
fn given_circular_derivation_when_replayed_then_existing_values_agree() {
    assert!(common::replay::<f64, _>("circular_uniform", "clamped", uniform).rows > 0);
}

// Ring equilibrium and the constitutive moment law independently constrain each solution.
fn radial_balance(f: impl Fn(f64) -> [f64; 5], r: f64, pressure: f64) {
    let h = 1e-5;
    let [_, _, mr, mt, qr] = f(r);
    let [_, _, mp, _, qp] = f(r + h);
    let [_, _, mm, _, qm] = f(r - h);
    close((mp - mm) / (2.0 * h) + (mr - mt) / r, qr, 2e-7);
    close((qp - qm) / (2.0 * h) + qr / r, -pressure, 2e-7);
}

#[test]
fn given_circular_loads_when_differentiated_then_ring_equilibrium_holds() {
    let plate = Plate::new(12.0_f64, 1.0, 0.25).unwrap();
    for edge in [Edge::Clamped, Edge::SimplySupported] {
        radial_balance(
            |r| circular_uniform(&plate, edge, 2.0, 3.0, r).unwrap(),
            0.7,
            3.0,
        );
        radial_balance(
            |r| circular_point(&plate, edge, 2.0, 3.0, r).unwrap(),
            0.7,
            0.0,
        );
        for (r, pressure) in [(0.4, 3.0), (1.2, 0.0)] {
            radial_balance(
                |x| circular_patch(&plate, edge, 2.0, 3.0, 0.8, x).unwrap(),
                r,
                pressure,
            );
        }
    }
}

#[test]
fn given_annular_loads_when_differentiated_then_ring_equilibrium_holds() {
    let plate = Plate::new(12.0_f64, 1.0, 0.25).unwrap();
    for edge in [Edge::Clamped, Edge::SimplySupported] {
        radial_balance(
            |r| annular_uniform(&plate, edge, 2.0, 0.4, 3.0, r).unwrap(),
            0.9,
            3.0,
        );
        radial_balance(
            |r| annular_inner_load(&plate, edge, 2.0, 0.4, 3.0, r).unwrap(),
            0.9,
            0.0,
        );
    }
    let edges = [AnnularEdge::Clamped, AnnularEdge::Free];
    radial_balance(
        |r| annular_uniform_edges(&plate, edges, 2.0, 0.4, 3.0, r).unwrap(),
        0.9,
        3.0,
    );
    let ring = |r| annular_ring(&plate, edges, 2.0, 0.4, 3.0, 0.8, r).unwrap();
    radial_balance(ring, 1.2, 0.0);
    let [_, _, _, _, inside] = ring(0.8 - 1e-7);
    let [_, _, _, _, outside] = ring(0.8 + 1e-7);
    close(2.0 * PI * 0.8 * (outside - inside), -3.0, 2e-6);
}

#[test]
fn given_offcentre_force_when_angularly_integrated_then_ring_carries_force() {
    let plate = Plate::new(12.0_f64, 1.0, 0.25).unwrap();
    let average = |r| {
        let mut moments = [0.0; 2];
        for j in 0..64 {
            let [_, mr, mt, _] = circular_offcentre(
                &plate,
                Edge::Clamped,
                2.0,
                3.0,
                0.8,
                [r, 2.0 * PI * f64::from(j) / 64.0],
                20,
            )
            .unwrap();
            moments[0] += mr / 64.0;
            moments[1] += mt / 64.0;
        }
        moments
    };
    for (r, force) in [(0.5, 0.0), (1.2, -3.0)] {
        let h = 1e-5;
        let [mr, mt] = average(r);
        let [mp, _] = average(r + h);
        let [mm, _] = average(r - h);
        let qr = (mp - mm) / (2.0 * h) + (mr - mt) / r;
        close(2.0 * PI * r * qr, force, 2e-7);
    }
}

#[test]
fn given_cylinder_edge_when_shear_differentiated_then_restoring_equation_holds() {
    let plate = Plate::new(12.0_f64, 1.0, 0.25).unwrap();
    let x = 0.6;
    let h = 1e-5;
    let [w, _, _, _] = cylinder_edge(&plate, 2.0, [1.3, -0.7], x).unwrap();
    let [_, _, _, qp] = cylinder_edge(&plate, 2.0, [1.3, -0.7], x + h).unwrap();
    let [_, _, _, qm] = cylinder_edge(&plate, 2.0, [1.3, -0.7], x - h).unwrap();
    close((qp - qm) / (2.0 * h), plate.e * plate.h * w / 4.0, 1e-9);
}

#[test]
fn given_dome_forces_when_resolved_then_cap_and_normal_balances_hold() {
    let phi: f64 = 0.7;
    let radius = 2.0;
    let load = 3.0;
    let r = radius * phi.sin();
    let [nm, nt] = spherical_dome_weight(load, radius, phi).unwrap();
    close(
        2.0 * PI * r * nm * phi.sin(),
        -load * 2.0 * PI * radius * radius * (1.0 - phi.cos()),
        1e-13,
    );
    close((nm + nt) / radius, -load * phi.cos(), 1e-14);
    let [nm, nt] = spherical_dome_snow(load, radius, phi).unwrap();
    close(2.0 * PI * r * nm * phi.sin(), -load * PI * r * r, 1e-13);
    close((nm + nt) / radius, -load * phi.cos().powi(2), 1e-14);
    let [nm, nt] = conical_roof_weight(load, phi, radius).unwrap();
    close(
        2.0 * PI * radius * phi.sin() * nm * phi.cos(),
        -load * PI * radius * radius * phi.sin(),
        1e-13,
    );
    close(nt / (radius * phi.tan()), -load * phi.sin(), 1e-14);
}

#[test]
fn given_curved_pressure_shells_when_resolved_then_laplace_balance_holds() {
    let phi: f64 = 0.7;
    let (a, b, pressure) = (2.0, 1.5, 3.0);
    let [nm, nt] = ellipsoid_pressure(pressure, a, b, phi).unwrap();
    let g = (a * a * phi.sin().powi(2) + b * b * phi.cos().powi(2)).sqrt();
    let r1 = a * a * b * b / g.powi(3);
    let r2 = a * a / g;
    close(nm / r1 + nt / r2, pressure, 1e-14);
    close(2.0 * nm, pressure * r2, 1e-14);
    for angle in [0.0, phi, -phi, PI] {
        let [nm, nt] = torus_pressure(pressure, a, 4.0, angle).unwrap();
        let r = 4.0 + a * angle.sin();
        close(nm / a + nt * angle.sin() / r, pressure, 1e-14);
        close(2.0 * r * nm * angle.sin(), pressure * (r * r - 16.0), 5e-14);
    }
}

// Moment equilibrium avoids fourth differences of the small deflection.
fn plate_balance(f: impl Fn([f64; 2]) -> [f64; 4], at: [f64; 2], pressure: f64) {
    let [x, y] = at;
    let h = 1e-3;
    let [_, mx, my, _] = f(at);
    let [_, mxp, _, _] = f([x + h, y]);
    let [_, mxm, _, _] = f([x - h, y]);
    let [_, _, myp, _] = f([x, y + h]);
    let [_, _, mym, _] = f([x, y - h]);
    let [_, _, _, pp] = f([x + h, y + h]);
    let [_, _, _, pm] = f([x + h, y - h]);
    let [_, _, _, mp] = f([x - h, y + h]);
    let [_, _, _, mm] = f([x - h, y - h]);
    let mixed = ((pp - pm) - (mp - mm)) / (4.0 * h * h);
    let residual = -(mxp - 2.0 * mx + mxm + myp - 2.0 * my + mym) / (h * h) - 2.0 * mixed;
    close(residual, pressure, 2e-5);
}

#[test]
fn given_navier_single_mode_when_differentiated_then_projected_load_is_recovered() {
    let plate = Plate::new(12.0_f64, 1.0, 0.25).unwrap();
    let at = [0.7, 1.1];
    let product = (PI * at[0] / 2.0).sin() * (PI * at[1] / 3.0).sin();
    plate_balance(
        |p| navier_uniform(&plate, [2.0, 3.0], 3.0, p, 1).unwrap(),
        at,
        48.0 / (PI * PI) * product,
    );
    let coefficient = 4.0 * 3.0 / 6.0 * (PI * 0.6 / 2.0).sin() * (PI * 0.8 / 3.0).sin();
    plate_balance(
        |p| navier_point(&plate, [2.0, 3.0], 3.0, [0.6, 0.8], p, 1).unwrap(),
        at,
        coefficient * product,
    );
}

#[test]
fn given_offcentre_patch_when_even_mode_requested_then_documented_omission_is_visible() {
    let plate = Plate::new(12.0_f64, 1.0, 0.25).unwrap();
    let call = |terms| {
        navier_patch(
            &plate,
            [2.0, 3.0],
            3.0,
            [0.6, 0.8, 0.4, 0.6],
            [0.7, 1.1],
            terms,
        )
        .unwrap()
    };
    for (one, two) in call(1).into_iter().zip(call(2)) {
        assert_eq!(one.to_bits(), two.to_bits());
    }
    // The analytically integrated (m,n)=(2,1) coefficient is nonzero.
    let even = 48.0 / (2.0 * PI * PI)
        * (2.0 * PI * 0.6 / 2.0).sin()
        * (PI * 0.8 / 3.0).sin()
        * (2.0 * PI * 0.4 / 4.0).sin()
        * (PI * 0.6 / 6.0).sin();
    assert!(even.abs() > 0.1);
}

#[test]
fn given_levy_modes_when_differentiated_then_projected_load_is_recovered() {
    let plate = Plate::new(12.0_f64, 1.0, 0.25).unwrap();
    let at = [0.7, 0.2];
    let pressure = 12.0 / PI * (PI * at[0] / 2.0).sin();
    plate_balance(
        |p| levy_simply_supported(&plate, [2.0, 3.0], 3.0, p, 1).unwrap(),
        at,
        pressure,
    );
    plate_balance(
        |p| levy_clamped(&plate, [2.0, 3.0], 3.0, p, 1).unwrap(),
        at,
        pressure,
    );
    let edges = [LevyEdge::Clamped, LevyEdge::Free];
    plate_balance(
        |p| levy_edges_uniform(&plate, edges, [2.0, 3.0], 3.0, p, 1).unwrap(),
        at,
        pressure,
    );
    let hydro = 4.0 / PI * (2.0 + (4.0 - 2.0) * (at[1] + 1.5) / 3.0) * (PI * at[0] / 2.0).sin();
    plate_balance(
        |p| levy_edges_hydrostatic(&plate, edges, [2.0, 3.0], [2.0, 4.0], p, 1).unwrap(),
        at,
        hydro,
    );
    // Away from the point's load line, every retained mode is homogeneous.
    plate_balance(
        |p| levy_edges_point(&plate, edges, [2.0, 3.0], 3.0, [0.6, -0.4], p, 1).unwrap(),
        at,
        0.0,
    );
}

#[test]
fn given_geometric_remainders_when_extrapolated_then_exact_limit_is_recovered() {
    for ratio in [-0.5, 0.0, 0.5] {
        let mut term = 1.0;
        let (sum, count) = series_sum_aitken::<f64, _>(8, 1e-12, |_| {
            let value = term;
            term *= ratio;
            value
        })
        .unwrap();
        close(sum, 1.0 / (1.0 - ratio), 1e-14);
        assert_eq!(count, 4);
    }
    let (zero, count) = series_sum_aitken::<f64, _>(4, 1e-12, |_| 0.0).unwrap();
    close(zero, 0.0, 0.0);
    assert_eq!(count, 4);
    assert!(series_sum_aitken::<f64, _>(3, 1e-12, |_| 0.0).is_err());
}
