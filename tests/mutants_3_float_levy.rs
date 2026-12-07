//! Boundary tests next to the equivalent mutants listed in `docs/mutants/3-float-levy.md`.
//!
//! The four mutants left by the earlier sweep are equivalent; these tests pin the code facts
//! that make them equivalent, so a later change that breaks one of the facts is seen.

use ricemath_plates_shells::{Float, Plate, levy_clamped, levy_simply_supported};

/// Binary64 bit patterns at the edges of each branch of the narrowing conversion.
const EDGE_BITS: [u64; 14] = [
    0x0000_0000_0000_0000, // +0
    0x8000_0000_0000_0000, // -0
    0x3690_0000_0000_0000, // 2^-150: exactly half of the smallest subnormal, ties to 0
    0x3690_0000_0000_0001, // just above 2^-150: rounds up to the smallest subnormal
    0x36a0_0000_0000_0000, // 2^-149: smallest binary32 subnormal
    0xb6a0_0000_0000_0000, // -2^-149: sign joined to a subnormal magnitude
    0x380f_ffff_c000_0000, // largest binary32 subnormal
    0x380f_ffff_e000_0000, // halfway between largest subnormal and 2^-126, ties up
    0x3810_0000_0000_0000, // 2^-126: smallest binary32 normal
    0x47ef_ffff_e000_0000, // largest finite binary32
    0x47ef_ffff_f000_0000, // halfway above the largest finite binary32: rounds to infinity
    0xc7ef_ffff_f000_0000, // the same with the sign: rounds to negative infinity
    0xc7ef_ffff_efff_ffff, // just below the halfway point: stays at -max finite
    0x7fef_ffff_ffff_ffff, // largest finite binary64: overflows to infinity
];

#[test]
fn narrowing_matches_exact_rounding_at_branch_edges() {
    // Given finite and zero binary64 values at the subnormal, normal and overflow edges,
    // when they are narrowed with `Float::from_f64`, then the bits equal the IEEE 754
    // round-to-nearest-even result of parsing the exact decimal (an independent oracle).
    for bits in EDGE_BITS {
        let v = f64::from_bits(bits);
        // 800 digits print every binary64 value exactly, and `parse` rounds that decimal once.
        let expected = format!("{v:.800e}").parse::<f32>().map(f32::to_bits);
        let expected = expected.unwrap_or_else(|e| panic!("parse {bits:016x}: {e}"));
        assert_eq!(
            <f32 as Float>::from_f64(v).to_bits(),
            expected,
            "binary64 bits {bits:016x}"
        );
    }
}

fn odd_in_y<T: Float>() {
    let plate = Plate::new(T::from_f64(200.0), T::from_f64(0.25), T::from_f64(0.3));
    let plate = plate.unwrap_or_else(|e| panic!("plate: {e:?}"));
    let size = [T::from_f64(2.0), T::from_f64(3.0)];
    let q = T::from_f64(-1.5);
    let x = T::from_f64(0.5);
    for f in [levy_simply_supported::<T>, levy_clamped::<T>] {
        for y in [0.25, 1.0, 1.5] {
            let y = T::from_f64(y);
            let up = f(&plate, size, q, [x, y], 9).unwrap_or_else(|e| panic!("y: {e:?}"));
            let down = f(&plate, size, q, [x, -y], 9).unwrap_or_else(|e| panic!("-y: {e:?}"));
            assert_eq!(
                (up[0], up[1], up[2]),
                (down[0], down[1], down[2]),
                "w, mx, my are even in y"
            );
            assert_eq!(up[3], -down[3], "mxy is odd in y");
            // On a clamped edge w_y = 0 all along it, so only interior points have mxy != 0.
            if y < T::from_f64(1.5) {
                assert!(
                    up[3] != T::ZERO,
                    "mxy is not zero inside, off the centre line"
                );
            }
        }
    }
}

#[test]
fn levy_twisting_moment_changes_sign_exactly_with_y() {
    // Given a Levy plate and points +y and -y (also on the edge y = b / 2), when both
    // results are computed, then w, mx and my are bit-equal and mxy differs only in sign,
    // because the sign of y enters as a factor of exactly +1 or -1.
    odd_in_y::<f64>();
    odd_in_y::<f32>();
}
