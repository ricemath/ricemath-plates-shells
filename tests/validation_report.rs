//! Deterministic fixture validation report and Navier–Levy agreement.

mod common;

use core::fmt::Write;
use std::fs;
use std::path::Path;

use common::{Case, Report};
use ricemath_plates_shells::annular_edges::{AnnularEdge, annular_ring, annular_uniform_edges};
use ricemath_plates_shells::circular_offcentre::circular_offcentre;
use ricemath_plates_shells::levy_edges::{
    LevyEdge, levy_edges_hydrostatic, levy_edges_point, levy_edges_uniform,
};
use ricemath_plates_shells::{
    Edge, Error, Float, Plate, annular_inner_load, annular_uniform, circular_patch, circular_point,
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

fn annular_edge(value: &str) -> AnnularEdge {
    match value {
        "ss" => AnnularEdge::SimplySupported,
        "clamped" => AnnularEdge::Clamped,
        "guided" => AnnularEdge::Guided,
        "free" => AnnularEdge::Free,
        _ => panic!("unknown edge {value}"),
    }
}

/// Rows of a data file with one tab-separated field list each (comments and header skipped).
fn data_rows(data: &str, header: bool) -> impl Iterator<Item = Vec<&str>> {
    data.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(usize::from(header))
        .map(|l| l.split('\t').collect())
}

/// Replays the rows of `function` in `data` with the bound `k * eps * scale` of the row.
fn replay_edges_file<T: Float>(function: &str, data: &str) -> Report {
    let mut report = Report::default();
    let eps = T::EPSILON.to_f64();
    for f in data_rows(data, true).filter(|f| f[0] == function) {
        report.rows += 1;
        if f[5] != "-" {
            report.error_rows += 1;
            continue;
        }
        let edges: Vec<AnnularEdge> = f[1].split(',').map(annular_edge).collect();
        let edges = [edges[0], edges[1]];
        let a: Vec<T> = f[3]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let plate = Plate::new(a[0], a[1], a[2]).unwrap();
        let got = if function == "annular_ring" {
            annular_ring(&plate, edges, a[3], a[4], a[5], a[6], a[7])
        } else {
            annular_uniform_edges(&plate, edges, a[3], a[4], a[5], a[7])
        }
        .unwrap();
        let index: usize = f[4].parse().unwrap();
        let (o, scale, k): (f64, f64, f64) = (
            f[6].parse().unwrap(),
            f[7].parse().unwrap(),
            f[8].parse().unwrap(),
        );
        let err = (got[index].to_f64() - o).abs();
        assert!(
            err <= k * eps * scale,
            "{function}: {f:?}: got {}",
            got[index]
        );
        report.worst = report.worst.max(err / (eps * scale));
    }
    report
}

fn replay_offcentre_file<T: Float>(data: &str, max_terms: u32) -> Report {
    let mut report = Report::default();
    let eps = T::EPSILON.to_f64();
    for f in data_rows(data, true) {
        let a: Vec<f64> = f[3].split(',').map(|s| s.parse().unwrap()).collect();
        let terms: u32 = f[3].rsplit(',').next().unwrap().parse().unwrap();
        if terms > max_terms {
            continue;
        }
        report.rows += 1;
        if f[5] != "-" {
            report.error_rows += 1;
            continue;
        }
        let edge = if f[1] == "clamped" {
            Edge::Clamped
        } else {
            Edge::SimplySupported
        };
        let plate = Plate::new(T::from_f64(a[0]), T::from_f64(a[1]), T::from_f64(a[2])).unwrap();
        let got = circular_offcentre(
            &plate,
            edge,
            T::from_f64(a[3]),
            T::from_f64(a[4]),
            T::from_f64(a[5]),
            [T::from_f64(a[6]), T::from_f64(a[7])],
            terms,
        )
        .unwrap();
        let index: usize = f[4].parse().unwrap();
        let (o, scale, k): (f64, f64, f64) = (
            f[6].parse().unwrap(),
            f[7].parse().unwrap(),
            f[8].parse().unwrap(),
        );
        let err = (got[index].to_f64() - o).abs();
        assert!(err <= k * eps * scale, "circular_offcentre: {f:?}");
        report.worst = report.worst.max(err / (eps * scale));
    }
    report
}

fn levy_edge(s: &str) -> LevyEdge {
    match s {
        "ss" => LevyEdge::SimplySupported,
        "clamped" => LevyEdge::Clamped,
        _ => LevyEdge::Free,
    }
}

/// Replays the f64 rows of `levy_edges_<kind>` with the bound `1e-10 * scale` of the test.
fn replay_levy_edges_file(kind: &str) -> Report {
    let mut report = Report::default();
    let eps = f64::EPSILON;
    for f in data_rows(include_str!("data/levy_edges.tsv"), false).filter(|f| f[0] == kind) {
        report.rows += 1;
        let edges = [levy_edge(f[1]), levy_edge(f[2])];
        let a: Vec<f64> = f[3].split(',').map(|v| v.parse().unwrap()).collect();
        let at = [f[4].parse().unwrap(), f[5].parse().unwrap()];
        let terms: u32 = f[6].parse().unwrap();
        let index: usize = f[7].parse().unwrap();
        let (o, scale): (f64, f64) = (f[8].parse().unwrap(), f[9].parse().unwrap());
        let plate = Plate::new(a[0], a[1], a[2]).unwrap();
        let size = [a[3], a[4]];
        let got = match kind {
            "uniform" => levy_edges_uniform(&plate, edges, size, a[5], at, terms),
            "hydrostatic" => levy_edges_hydrostatic(&plate, edges, size, [a[5], a[6]], at, terms),
            _ => levy_edges_point(&plate, edges, size, a[5], [a[6], a[7]], at, terms),
        }
        .unwrap();
        let err = (got[index] - o).abs();
        assert!(err <= 1e-10 * scale, "levy_edges_{kind}: {f:?}");
        report.worst = report.worst.max(err / (eps * scale));
    }
    report
}

#[test]
fn validation_report_matches_committed_output() {
    // Given all planned pairs, when both types replay, then every row passes and
    // the 59 report lines equal the committed, deterministically formatted output.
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
    let f64_edges = include_str!("data/annular_edges.tsv");
    let f32_edges = include_str!("data/annular_edges_f32.tsv");
    for function in ["annular_ring", "annular_uniform_edges"] {
        let r64 = replay_edges_file::<f64>(function, f64_edges);
        append_report(&mut output, function, "-", "f64", r64);
        let r32 = replay_edges_file::<f32>(function, f32_edges);
        append_report(&mut output, function, "-", "f32", r32);
    }
    let off = include_str!("data/circular_offcentre.tsv");
    let r64 = replay_offcentre_file::<f64>(off, u32::MAX);
    append_report(&mut output, "circular_offcentre", "-", "f64", r64);
    let r32 = replay_offcentre_file::<f32>(off, 200);
    append_report(&mut output, "circular_offcentre", "-", "f32", r32);
    for (function, kind) in [
        ("levy_edges_hydrostatic", "hydrostatic"),
        ("levy_edges_point", "point"),
        ("levy_edges_uniform", "uniform"),
    ] {
        append_report(
            &mut output,
            function,
            "-",
            "f64",
            replay_levy_edges_file(kind),
        );
    }
    assert_eq!(output.lines().count(), 59);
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
    // Distinct truncation tails: property_bounds in spec/navier.yaml and spec/levy.yaml.
    assert!((nw - lw).abs() <= 1e-6 * lw.abs(), "w: {nw} vs {lw}");
    assert!((nmx - lmx).abs() <= 1e-3 * lmx.abs(), "mx: {nmx} vs {lmx}");
}
