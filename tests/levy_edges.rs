//! Levy plate with free and mixed edges: replay of `tests/data/levy_edges.tsv` (independent
//! mpmath generator `tools/oracle/gen_levy_edges.py`), agreement with the present uniform
//! functions, and input checks.

use ricemath_plates_shells::{
    Error, Plate, levy_clamped,
    levy_edges::{LevyEdge, levy_edges_hydrostatic, levy_edges_point, levy_edges_uniform},
    levy_simply_supported,
};

const DATA: &str = include_str!("data/levy_edges.tsv");

fn edge(s: &str) -> LevyEdge {
    match s {
        "ss" => LevyEdge::SimplySupported,
        "clamped" => LevyEdge::Clamped,
        _ => LevyEdge::Free,
    }
}

fn nums(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().expect("number")).collect()
}

#[test]
fn replay_rows_f64() {
    let mut rows = 0_usize;
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 10, "{line}");
        let (edges, a) = ([edge(f[1]), edge(f[2])], nums(f[3]));
        let (x, y): (f64, f64) = (f[4].parse().unwrap(), f[5].parse().unwrap());
        let terms: u32 = f[6].parse().unwrap();
        let index: usize = f[7].parse().unwrap();
        let (o, scale): (f64, f64) = (f[8].parse().unwrap(), f[9].parse().unwrap());
        let plate = Plate::new(a[0], a[1], a[2]).unwrap();
        let size = [a[3], a[4]];
        let got = match f[0] {
            "uniform" => levy_edges_uniform(&plate, edges, size, a[5], [x, y], terms),
            "hydrostatic" => {
                levy_edges_hydrostatic(&plate, edges, size, [a[5], a[6]], [x, y], terms)
            }
            _ => levy_edges_point(&plate, edges, size, a[5], [a[6], a[7]], [x, y], terms),
        }
        .unwrap_or_else(|error| panic!("{line}: {error}"));
        let v = got[index];
        // At x = a the exact sine is 0 and the float sine of pi is about 1e-16: the floor is
        // the input rounding of x, not an error of the series (the oracle uses the exact pi).
        let floor = if x.to_bits() == a[3].to_bits() {
            1e-15
        } else {
            1e-300
        };
        assert!((v - o).abs() <= 1e-10 * scale + floor, "{line}: got {v}");
        rows += 1;
    }
    assert!(rows > 1000, "rows {rows}");
}

#[test]
fn uniform_matches_present_functions() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    for (e, size, at) in [
        (LevyEdge::SimplySupported, [2.0, 3.0], [0.7, 0.4]),
        (LevyEdge::Clamped, [2.0, 3.0], [0.7, 0.4]),
        (LevyEdge::SimplySupported, [3.0, 0.8], [1.1, -0.3]),
        (LevyEdge::Clamped, [3.0, 0.8], [1.1, -0.3]),
    ] {
        let new = levy_edges_uniform(&plate, [e; 2], size, 2.0, at, 41).unwrap();
        let old = if e == LevyEdge::Clamped {
            levy_clamped(&plate, size, 2.0, at, 41)
        } else {
            levy_simply_supported(&plate, size, 2.0, at, 41)
        }
        .unwrap();
        let scale = old.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        for (n, o) in new.iter().zip(old.iter()) {
            assert!((n - o).abs() <= 1e-11 * scale, "{n} {o}");
        }
    }
}

#[test]
fn hydrostatic_equal_levels_is_uniform_and_edges_flip() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let ed = [LevyEdge::Clamped, LevyEdge::Free];
    let u = levy_edges_uniform(&plate, ed, [2.0, 3.0], 1.5, [0.9, 0.2], 21).unwrap();
    let h = levy_edges_hydrostatic(&plate, ed, [2.0, 3.0], [1.5, 1.5], [0.9, 0.2], 21).unwrap();
    assert_eq!(u, h);
    // mirror in y: swapping the edges and the load ends and the sign of y gives the same w
    let m = levy_edges_hydrostatic(
        &plate,
        [ed[1], ed[0]],
        [2.0, 3.0],
        [2.0, 0.5],
        [0.9, -0.2],
        21,
    )
    .unwrap();
    let r = levy_edges_hydrostatic(&plate, ed, [2.0, 3.0], [0.5, 2.0], [0.9, 0.2], 21).unwrap();
    assert!((m[0] - r[0]).abs() <= 1e-12 * r[0].abs());
}

#[test]
fn point_load_symmetry_and_sign() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let ed = [LevyEdge::Free, LevyEdge::SimplySupported];
    let p = levy_edges_point(&plate, ed, [2.0, 3.0], 1.0, [1.0, 0.3], [1.0, 0.1], 41).unwrap();
    let mir = levy_edges_point(
        &plate,
        [ed[1], ed[0]],
        [2.0, 3.0],
        1.0,
        [1.0, -0.3],
        [1.0, -0.1],
        41,
    )
    .unwrap();
    assert!(p[0] > 0.0);
    assert!((p[0] - mir[0]).abs() <= 1e-12 * p[0]);
    let neg = levy_edges_point(&plate, ed, [2.0, 3.0], -2.0, [1.0, 0.3], [1.0, 0.1], 41).unwrap();
    assert!((neg[0] + 2.0 * p[0]).abs() <= 1e-12 * p[0]);
}

fn name(e: Result<[f64; 4], Error>) -> &'static str {
    match e {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "ok",
    }
}

fn invalid_fixture() -> (Plate<f64>, [LevyEdge; 2], [f64; 2], [f64; 2]) {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    (
        plate,
        [LevyEdge::Free, LevyEdge::Clamped],
        [2.0, 3.0],
        [1.0, 0.5],
    )
}

#[test]
fn invalid_uniform_inputs_name_the_argument() {
    let (plate, ed, ok, at) = invalid_fixture();
    assert_eq!(
        name(levy_edges_uniform(&plate, ed, [0.0, 3.0], 1.0, at, 5)),
        "size"
    );
    assert_eq!(
        name(levy_edges_uniform(&plate, ed, ok, f64::NAN, at, 5)),
        "q"
    );
    assert_eq!(
        name(levy_edges_uniform(&plate, ed, ok, 1.0, [2.5, 0.0], 5)),
        "at"
    );
    assert_eq!(
        name(levy_edges_uniform(&plate, ed, ok, 1.0, [1.0, 2.0], 5)),
        "at"
    );
    assert_eq!(
        name(levy_edges_uniform(&plate, ed, ok, 1.0, at, 0)),
        "terms"
    );
}

#[test]
fn invalid_hydrostatic_inputs_name_the_argument() {
    let (plate, ed, ok, at) = invalid_fixture();
    assert_eq!(
        name(levy_edges_hydrostatic(
            &plate,
            ed,
            [f64::INFINITY, 3.0],
            [0.0, 1.0],
            at,
            5
        )),
        "size"
    );
    assert_eq!(
        name(levy_edges_hydrostatic(
            &plate,
            ed,
            ok,
            [0.0, f64::NAN],
            at,
            5
        )),
        "q"
    );
    assert_eq!(
        name(levy_edges_hydrostatic(
            &plate,
            ed,
            ok,
            [0.0, 1.0],
            [-1.0, 0.0],
            5
        )),
        "at"
    );
    assert_eq!(
        name(levy_edges_hydrostatic(&plate, ed, ok, [0.0, 1.0], at, 0)),
        "terms"
    );
}

#[test]
fn invalid_point_inputs_name_the_argument() {
    let (plate, ed, ok, at) = invalid_fixture();
    assert_eq!(
        name(levy_edges_point(
            &plate,
            ed,
            [2.0, -3.0],
            1.0,
            [1.0, 0.0],
            at,
            5
        )),
        "size"
    );
    assert_eq!(
        name(levy_edges_point(
            &plate,
            ed,
            ok,
            f64::NAN,
            [1.0, 0.0],
            at,
            5
        )),
        "p"
    );
    assert_eq!(
        name(levy_edges_point(&plate, ed, ok, 1.0, [2.5, 0.0], at, 5)),
        "load_at"
    );
    assert_eq!(
        name(levy_edges_point(&plate, ed, ok, 1.0, [1.0, 1.5], at, 5)),
        "load_at"
    );
    assert_eq!(
        name(levy_edges_point(
            &plate,
            ed,
            ok,
            1.0,
            [1.0, 0.0],
            [1.0, 9.0],
            5
        )),
        "at"
    );
    assert_eq!(
        name(levy_edges_point(&plate, ed, ok, 1.0, [1.0, 0.0], at, 0)),
        "terms"
    );
}

#[test]
fn f32_runs_and_is_close_to_f64() {
    let p64 = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let p32 = Plate::new(12.0_f32, 1.0, 0.3).unwrap();
    let ed = [LevyEdge::Free, LevyEdge::SimplySupported];
    let a = levy_edges_uniform(&p64, ed, [2.0, 3.0], 1.0, [1.0, 0.0], 41).unwrap();
    let b = levy_edges_uniform(&p32, ed, [2.0, 3.0], 1.0, [1.0, 0.0], 41).unwrap();
    assert!((f64::from(b[0]) - a[0]).abs() <= 1e-4 * a[0].abs());
}
