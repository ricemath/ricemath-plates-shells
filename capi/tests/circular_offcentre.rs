//! Given the circular off-centre reference data, replay it through the C boundary.
#![cfg(test)]
use ricemath_plates_shells_capi::*;

// SAFETY: the detail struct is plain data; all-zero bytes are a valid value.
// SAFETY: the detail struct holds plain numbers and byte arrays; all-zero is valid.
const ZERO: RmPlatesshellsErrorDetail = unsafe { core::mem::zeroed() };

macro_rules! replay {
    ($test:ident, $t:ty, $ffi:ident, $max_terms:expr) => {
        #[test]
        fn $test() {
            let data = include_str!("../../tests/data/circular_offcentre.tsv");
            let mut checked = 0;
            for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
                let f: Vec<_> = line.split('\t').collect();
                let edge = i32::from(f[1] == "clamped");
                let a: Vec<$t> = f[3].split(',').map(|s| s.parse().unwrap()).collect();
                let terms: u32 = f[3].rsplit(',').next().unwrap().parse().unwrap();
                if terms > $max_terms {
                    continue;
                }
                let v = |i: usize| a[i];
                let plate = RmPlatesshellsPlate {
                    e: v(0),
                    h: v(1),
                    nu: v(2),
                };
                let at = [v(6), v(7)];
                let mut out = RmPlatesshellsResultOffcentre {
                    w: 0.0,
                    mr: 0.0,
                    mt: 0.0,
                    mrt: 0.0,
                };
                let mut detail = ZERO;
                // SAFETY: all pointers are valid for their use.
                let code = unsafe {
                    $ffi(
                        &raw const plate,
                        edge,
                        v(3),
                        v(4),
                        v(5),
                        &raw const at,
                        terms,
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!(code, 0, "{line}");
                let got =
                    f64::from([out.w, out.mr, out.mt, out.mrt][f[4].parse::<usize>().unwrap()]);
                let (oracle, scale, k): (f64, f64, f64) = (
                    f[6].parse().unwrap(),
                    f[7].parse().unwrap(),
                    f[8].parse().unwrap(),
                );
                assert!(
                    (got - oracle).abs() <= k * f64::from(<$t>::EPSILON) * scale,
                    "{line}: {got}"
                );
                checked += 1;
            }
            assert!(checked > 200);
        }
    };
}
replay!(
    offcentre_f64_agrees_with_reference,
    f64,
    rm_platesshells_circular_offcentre,
    u32::MAX
);
replay!(
    offcentre_f32_agrees_with_reference,
    f32,
    rm_platesshells_circular_offcentre_f32,
    200
);

// Given an invalid terms count, when called, then the code names argument 6 (terms).
#[test]
fn offcentre_invalid_terms_is_reported() {
    let plate = RmPlatesshellsPlate {
        e: 12.0,
        h: 1.0,
        nu: 0.3,
    };
    let at = [0.5_f64, 1.0];
    let mut out = RmPlatesshellsResultOffcentre {
        w: 9.0,
        mr: 9.0,
        mt: 9.0,
        mrt: 9.0,
    };
    let mut detail = ZERO;
    // SAFETY: all pointers are valid for their use.
    let code = unsafe {
        rm_platesshells_circular_offcentre(
            &raw const plate,
            1,
            1.0,
            1.0,
            0.5,
            &raw const at,
            0,
            &raw mut out,
            &raw mut detail,
        )
    };
    assert_eq!(code, 1 + 256 * 7);
    assert_eq!(out.w, 9.0);
}
