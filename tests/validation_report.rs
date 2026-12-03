//! Deterministic fixture validation report and Navier–Levy agreement.

mod common;

use core::fmt::Write;
use std::fs;
use std::path::Path;

use common::{Case, Report};
use ricemath_plates_shells::{
    Error, Float, Plate, annular_inner_load, annular_uniform, circular_patch, circular_point,
    circular_uniform, cone_pressure, conical_roof_weight, cylinder_edge, cylinder_pressure,
    ellipsoid_pressure, levy_clamped, levy_simply_supported, navier_patch, navier_point,
    navier_uniform, sphere_pressure, spherical_dome_snow, spherical_dome_weight, torus_pressure,
};

fn plate<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![c.plate::<T>()?.d])
}

fn replay_circular_uniform<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let p = c.plate::<T>()?;
    Ok(circular_uniform(&p, c.edge(), c.arg(3), c.arg(4), c.arg(5))?.to_vec())
}

fn replay_circular_point<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(circular_point(&c.plate::<T>()?, c.edge(), c.arg(3), c.arg(4), c.arg(5))?.to_vec())
}

fn replay_circular_patch<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(circular_patch(
        &c.plate::<T>()?,
        c.edge(),
        c.arg(3),
        c.arg(4),
        c.arg(5),
        c.arg(6),
    )?
    .to_vec())
}

fn replay_annular_uniform<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(annular_uniform(
        &c.plate::<T>()?,
        c.edge(),
        c.arg(3),
        c.arg(4),
        c.arg(5),
        c.arg(6),
    )?
    .to_vec())
}

fn replay_annular_inner_load<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(annular_inner_load(
        &c.plate::<T>()?,
        c.edge(),
        c.arg(3),
        c.arg(4),
        c.arg(5),
        c.arg(6),
    )?
    .to_vec())
}

fn replay_navier_uniform<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(navier_uniform(
        &c.plate::<T>()?,
        [c.arg(3), c.arg(4)],
        c.arg(5),
        [c.arg(6), c.arg(7)],
        c.count(8),
    )?
    .to_vec())
}

fn replay_navier_patch<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(navier_patch(
        &c.plate::<T>()?,
        [c.arg(3), c.arg(4)],
        c.arg(5),
        [c.arg(6), c.arg(7), c.arg(8), c.arg(9)],
        [c.arg(10), c.arg(11)],
        c.count(12),
    )?
    .to_vec())
}

fn replay_navier_point<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(navier_point(
        &c.plate::<T>()?,
        [c.arg(3), c.arg(4)],
        c.arg(5),
        [c.arg(6), c.arg(7)],
        [c.arg(8), c.arg(9)],
        c.count(10),
    )?
    .to_vec())
}

fn replay_levy_simply_supported<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(levy_simply_supported(
        &c.plate::<T>()?,
        [c.arg(3), c.arg(4)],
        c.arg(5),
        [c.arg(6), c.arg(7)],
        c.count(8),
    )?
    .to_vec())
}

fn replay_levy_clamped<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(levy_clamped(
        &c.plate::<T>()?,
        [c.arg(3), c.arg(4)],
        c.arg(5),
        [c.arg(6), c.arg(7)],
        c.count(8),
    )?
    .to_vec())
}

fn replay_sphere_pressure<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(sphere_pressure(c.arg(0), c.arg(1))?.to_vec())
}

fn replay_cylinder_pressure<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(cylinder_pressure(c.arg(0), c.arg(1))?.to_vec())
}

fn replay_cone_pressure<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(cone_pressure(c.arg(0), c.arg(1), c.arg(2))?.to_vec())
}

fn replay_ellipsoid_pressure<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(ellipsoid_pressure(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?.to_vec())
}

fn replay_torus_pressure<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(torus_pressure(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?.to_vec())
}

fn replay_spherical_dome_weight<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(spherical_dome_weight(c.arg(0), c.arg(1), c.arg(2))?.to_vec())
}

fn replay_spherical_dome_snow<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(spherical_dome_snow(c.arg(0), c.arg(1), c.arg(2))?.to_vec())
}

fn replay_conical_roof_weight<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(conical_roof_weight(c.arg(0), c.arg(1), c.arg(2))?.to_vec())
}

fn replay_cylinder_edge<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(cylinder_edge(&c.plate::<T>()?, c.arg(3), [c.arg(4), c.arg(5)], c.arg(6))?.to_vec())
}

type Adapter<T> = fn(&Case) -> Result<Vec<T>, Error>;

fn replay<T: Float>(function: &str, method: &str) -> Report {
    let adapter: Adapter<T> = match function {
        "plate" => plate,
        "circular_uniform" => replay_circular_uniform,
        "circular_point" => replay_circular_point,
        "circular_patch" => replay_circular_patch,
        "annular_uniform" => replay_annular_uniform,
        "annular_inner_load" => replay_annular_inner_load,
        "navier_uniform" => replay_navier_uniform,
        "navier_patch" => replay_navier_patch,
        "navier_point" => replay_navier_point,
        "levy_simply_supported" => replay_levy_simply_supported,
        "levy_clamped" => replay_levy_clamped,
        "sphere_pressure" => replay_sphere_pressure,
        "cylinder_pressure" => replay_cylinder_pressure,
        "cone_pressure" => replay_cone_pressure,
        "ellipsoid_pressure" => replay_ellipsoid_pressure,
        "torus_pressure" => replay_torus_pressure,
        "spherical_dome_weight" => replay_spherical_dome_weight,
        "spherical_dome_snow" => replay_spherical_dome_snow,
        "conical_roof_weight" => replay_conical_roof_weight,
        "cylinder_edge" => replay_cylinder_edge,
        _ => panic!("no replay adapter for {function}"),
    };
    common::replay::<T, _>(function, method, adapter)
}

fn append_report(output: &mut String, function: &str, method: &str, kind: &str, r: Report) {
    writeln!(
        output,
        "{{\"function\":\"{function}\",\"method\":\"{method}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}",
        r.rows, r.error_rows, r.x_rows, r.worst,
    )
    .expect("write report line");
}

#[test]
fn validation_report_matches_committed_output() {
    // Given all planned pairs, when both types replay, then every row passes and
    // the 50 report lines equal the committed, deterministically formatted output.
    let mut output = String::new();
    for (function, method) in common::PLAN {
        append_report(
            &mut output,
            function,
            method,
            "f64",
            replay::<f64>(function, method),
        );
        append_report(
            &mut output,
            function,
            method,
            "f32",
            replay::<f32>(function, method),
        );
    }
    assert_eq!(output.lines().count(), 50);
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/validation-report.json");
    if std::env::var("PLATES_WRITE_REPORT").as_deref() == Ok("1") {
        fs::write(&path, &output).expect("write validation report");
    }
    let committed = fs::read_to_string(&path).expect("read committed validation report");
    assert_eq!(output, committed, "validation report differs");
}

#[test]
fn navier_and_levy_agree_at_the_centre() {
    // Given one simply supported plate, when both series use 201 terms, then
    // centre deflection and bending moment agree within their convergence bounds.
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let [nw, nmx, _, _] = navier_uniform(&plate, [2.0, 3.0], 1.0, [1.0, 1.5], 201).unwrap();
    let [lw, lmx, _, _] = levy_simply_supported(&plate, [2.0, 3.0], 1.0, [1.0, 0.0], 201).unwrap();
    assert!((nw - lw).abs() <= 1e-6 * lw.abs(), "w: {nw} vs {lw}");
    assert!((nmx - lmx).abs() <= 1e-3 * lmx.abs(), "mx: {nmx} vs {lmx}");
}
