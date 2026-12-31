//! Exact input numbers: the pair (1, 3) and the `Fraction` 1/3 are equal, and 2^53 + 1 is refused as `f64`.

use ricemath_plates_shells::{ExactNumber, Fraction};

#[test]
fn pair_one_third_equals_fraction_one_third() {
    let pair = (1_i64, 3_i64).to_fraction();
    let fraction = Fraction::new(1, 3);
    assert!(pair.is_some());
    assert_eq!(pair, fraction);
}

#[test]
fn integer_two_pow_53_plus_one_is_refused_as_f64() {
    let n = (1_i64 << 53) + 1;
    assert_eq!(n.to_f64(), None);
    assert_eq!(n.to_fraction(), Some(Fraction::from_int(i128::from(n))));
}
