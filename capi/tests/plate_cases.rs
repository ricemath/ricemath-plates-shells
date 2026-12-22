//! Given expanded plate cases, replay independent references through the C boundary.
use ricemath_plates_shells_capi::*;

fn edge(s: &str, annular: bool) -> i32 {
    match s {
        "ss" => 0,
        "clamped" => 1,
        "guided" => 2,
        "free" => {
            if annular {
                3
            } else {
                2
            }
        }
        _ => panic!("edge {s}"),
    }
}

macro_rules! annular_replay {
    ($test:ident, $t:ty, $file:literal, $uniform:ident, $ring:ident) => {
        #[test]
        fn $test() {
            for line in include_str!($file)
                .lines()
                .filter(|l| !l.starts_with('#'))
                .skip(1)
            {
                let f: Vec<_> = line.split('\t').collect();
                let e: Vec<_> = f[1].split(',').map(|s| edge(s, true)).collect();
                let edges = [e[0], e[1]];
                let a: Vec<$t> = f[3].split(',').map(|s| s.parse().unwrap()).collect();
                let p = RmPlatesshellsPlate {
                    e: a[0],
                    h: a[1],
                    nu: a[2],
                };
                let mut out = RmPlatesshellsResult5 {
                    w: 0.0,
                    slope: 0.0,
                    mr: 0.0,
                    mt: 0.0,
                    shear: 0.0,
                };
                // SAFETY: every pointer refers to a live input array or output struct.
                let code = unsafe {
                    if f[0] == "annular_ring" {
                        $ring(
                            &p,
                            edges.as_ptr(),
                            a[3],
                            a[4],
                            a[5],
                            a[6],
                            a[7],
                            &mut out,
                            core::ptr::null_mut(),
                        )
                    } else {
                        $uniform(
                            &p,
                            edges.as_ptr(),
                            a[3],
                            a[4],
                            a[5],
                            a[7],
                            &mut out,
                            core::ptr::null_mut(),
                        )
                    }
                };
                assert_eq!(code, 0, "{line}");
                let index: usize = f[4].parse().unwrap();
                let got = f64::from([out.w, out.slope, out.mr, out.mt, out.shear][index]);
                let oracle: f64 = f[6].parse().unwrap();
                let scale: f64 = f[7].parse().unwrap();
                let k: f64 = f[8].parse().unwrap();
                assert!(
                    (got - oracle).abs() <= k * f64::from(<$t>::EPSILON) * scale,
                    "{line}: {got}"
                );
            }
        }
    };
}
annular_replay!(
    annular_f64,
    f64,
    "../../tests/data/annular_edges.tsv",
    rm_platesshells_annular_uniform_edges,
    rm_platesshells_annular_ring
);
annular_replay!(
    annular_f32,
    f32,
    "../../tests/data/annular_edges_f32.tsv",
    rm_platesshells_annular_uniform_edges_f32,
    rm_platesshells_annular_ring_f32
);

#[test]
fn levy_references_f64() {
    for line in include_str!("../../tests/data/levy_edges.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let f: Vec<_> = line.split('\t').collect();
        let edges = [edge(f[1], false), edge(f[2], false)];
        let a: Vec<f64> = f[3].split(',').map(|s| s.parse().unwrap()).collect();
        let p = RmPlatesshellsPlate {
            e: a[0],
            h: a[1],
            nu: a[2],
        };
        let size = [a[3], a[4]];
        let at = [f[4].parse().unwrap(), f[5].parse().unwrap()];
        let terms = f[6].parse().unwrap();
        let mut out = RmPlatesshellsResultMoments {
            w: 0.0,
            mx: 0.0,
            my: 0.0,
            mxy: 0.0,
        };
        // SAFETY: live fixed arrays and structs satisfy the C pointer contracts.
        let code = unsafe {
            match f[0] {
                "uniform" => rm_platesshells_levy_edges_uniform(
                    &p,
                    edges.as_ptr(),
                    &size,
                    a[5],
                    &at,
                    terms,
                    &mut out,
                    core::ptr::null_mut(),
                ),
                "hydrostatic" => rm_platesshells_levy_edges_hydrostatic(
                    &p,
                    edges.as_ptr(),
                    &size,
                    &[a[5], a[6]],
                    &at,
                    terms,
                    &mut out,
                    core::ptr::null_mut(),
                ),
                _ => rm_platesshells_levy_edges_point(
                    &p,
                    edges.as_ptr(),
                    &size,
                    a[5],
                    &[a[6], a[7]],
                    &at,
                    terms,
                    &mut out,
                    core::ptr::null_mut(),
                ),
            }
        };
        assert_eq!(code, 0, "{line}");
        let index: usize = f[7].parse().unwrap();
        let got = [out.w, out.mx, out.my, out.mxy][index];
        let oracle: f64 = f[8].parse().unwrap();
        let scale: f64 = f[9].parse().unwrap();
        assert!((got - oracle).abs() <= 1e-10 * scale, "{line}: {got}");
    }
}
