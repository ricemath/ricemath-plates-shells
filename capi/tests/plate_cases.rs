//! Given expanded plate cases, replay independent references through the C boundary.
#![cfg(test)]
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
                            &raw const p,
                            edges.as_ptr(),
                            a[3],
                            a[4],
                            a[5],
                            a[6],
                            a[7],
                            &raw mut out,
                            core::ptr::null_mut(),
                        )
                    } else {
                        $uniform(
                            &raw const p,
                            edges.as_ptr(),
                            a[3],
                            a[4],
                            a[5],
                            a[7],
                            &raw mut out,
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
        let code = {
            match f[0] {
                // SAFETY: all pointers address live inputs and outputs.
                "uniform" => unsafe {
                    rm_platesshells_levy_edges_uniform(
                        &raw const p,
                        edges.as_ptr(),
                        &raw const size,
                        a[5],
                        &raw const at,
                        terms,
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                },
                // SAFETY: all pointers address live inputs and outputs.
                "hydrostatic" => unsafe {
                    rm_platesshells_levy_edges_hydrostatic(
                        &raw const p,
                        edges.as_ptr(),
                        &raw const size,
                        &[a[5], a[6]],
                        &raw const at,
                        terms,
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                },
                // SAFETY: all pointers address live inputs and outputs.
                _ => unsafe {
                    rm_platesshells_levy_edges_point(
                        &raw const p,
                        edges.as_ptr(),
                        &raw const size,
                        a[5],
                        &[a[6], a[7]],
                        &raw const at,
                        terms,
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                },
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

macro_rules! rejection {
    ($test:ident, $out:ident, $result:expr, $call:expr, $expected:expr) => {
        #[test]
        fn $test() {
            let mut $out = $result;
            let before = $out;
            // SAFETY: inputs and output are live; null pointers are deliberately tested.
            let code = unsafe { ($call)(&raw mut $out) };
            assert_eq!(code, $expected);
            assert_eq!($out, before);
        }
    };
}
fn plate() -> RmPlatesshellsPlate<f64> {
    RmPlatesshellsPlate {
        e: 12.0,
        h: 1.0,
        nu: 0.3,
    }
}
fn five() -> RmPlatesshellsResult5<f64> {
    RmPlatesshellsResult5 {
        w: 99.0,
        slope: 99.0,
        mr: 99.0,
        mt: 99.0,
        shear: 99.0,
    }
}
fn four() -> RmPlatesshellsResultMoments<f64> {
    RmPlatesshellsResultMoments {
        w: 99.0,
        mx: 99.0,
        my: 99.0,
        mxy: 99.0,
    }
}
rejection!(
    invalid_annular_uniform,
    out,
    five(),
    |out| rm_platesshells_annular_uniform_edges(
        core::ptr::from_ref(&plate()),
        [1, 0].as_ptr(),
        -1.0,
        0.2,
        1.0,
        0.5,
        out,
        core::ptr::null_mut()
    ),
    769
);
rejection!(
    invalid_annular_ring,
    out,
    five(),
    |out| rm_platesshells_annular_ring(
        core::ptr::from_ref(&plate()),
        [1, 0].as_ptr(),
        1.0,
        0.2,
        1.0,
        2.0,
        0.5,
        out,
        core::ptr::null_mut()
    ),
    1537
);
rejection!(
    invalid_levy_uniform,
    out,
    four(),
    |out| rm_platesshells_levy_edges_uniform(
        core::ptr::from_ref(&plate()),
        [1, 0].as_ptr(),
        core::ptr::from_ref(&[2.0, 3.0]),
        1.0,
        core::ptr::from_ref(&[1.0, 0.0]),
        0,
        out,
        core::ptr::null_mut()
    ),
    1537
);
rejection!(
    invalid_levy_hydrostatic,
    out,
    four(),
    |out| rm_platesshells_levy_edges_hydrostatic(
        core::ptr::from_ref(&plate()),
        [1, 0].as_ptr(),
        core::ptr::from_ref(&[2.0, 3.0]),
        core::ptr::from_ref(&[1.0, f64::NAN]),
        core::ptr::from_ref(&[1.0, 0.0]),
        1,
        out,
        core::ptr::null_mut()
    ),
    1025
);
rejection!(
    invalid_levy_point,
    out,
    four(),
    |out| rm_platesshells_levy_edges_point(
        core::ptr::from_ref(&plate()),
        [1, 0].as_ptr(),
        core::ptr::from_ref(&[2.0, 3.0]),
        1.0,
        core::ptr::from_ref(&[3.0, 0.0]),
        core::ptr::from_ref(&[1.0, 0.0]),
        1,
        out,
        core::ptr::null_mut()
    ),
    1281
);
rejection!(
    invalid_annular_edges,
    out,
    five(),
    |out| rm_platesshells_annular_uniform_edges(
        core::ptr::from_ref(&plate()),
        [0, 4].as_ptr(),
        1.0,
        0.2,
        1.0,
        0.5,
        out,
        core::ptr::null_mut()
    ),
    513
);
rejection!(
    invalid_levy_edges,
    out,
    four(),
    |out| rm_platesshells_levy_edges_uniform(
        core::ptr::from_ref(&plate()),
        [-1, 0].as_ptr(),
        core::ptr::from_ref(&[2.0, 3.0]),
        1.0,
        core::ptr::from_ref(&[1.0, 0.0]),
        1,
        out,
        core::ptr::null_mut()
    ),
    513
);
rejection!(
    null_annular_edges,
    out,
    five(),
    |out| rm_platesshells_annular_ring(
        core::ptr::from_ref(&plate()),
        core::ptr::null(),
        1.0,
        0.2,
        1.0,
        0.5,
        0.5,
        out,
        core::ptr::null_mut()
    ),
    514
);
rejection!(
    null_levy_size,
    out,
    four(),
    |out| rm_platesshells_levy_edges_point(
        core::ptr::from_ref(&plate()),
        [1, 0].as_ptr(),
        core::ptr::null(),
        1.0,
        core::ptr::from_ref(&[1.0, 0.0]),
        core::ptr::from_ref(&[1.0, 0.0]),
        1,
        out,
        core::ptr::null_mut()
    ),
    770
);
