//! Lane kernels of the batch functions. Each lane does the operations of the scalar function in
//! the same order, with no fused multiply-add and no reordered sum.

use crate::error::{Error, check_finite, check_positive, finite_result};
use crate::float::Float;

pub(crate) const LANES: usize = 64;

pub(crate) fn name() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}

/// Runs chunks of at most `LANES` pairs `(p, radius)`. A chunk is computed on the
/// stack first; then each lane gets the checks of the scalar function, in its order.
fn run<T: Float>(p: &[T], radius: &[T], out: &mut [Result<[T; 2], Error>], sphere: bool) {
    for ((cp, cr), co) in p
        .chunks(LANES)
        .zip(radius.chunks(LANES))
        .zip(out.chunks_mut(LANES))
    {
        let mut vals = [[T::ZERO; 2]; LANES];
        #[cfg(feature = "simd")]
        let filled = crate::simd::fill(cp, cr, vals.get_mut(..cp.len()).unwrap_or(&mut []), sphere);
        #[cfg(not(feature = "simd"))]
        let filled = false;
        if !filled {
            for (v, (&x, &y)) in vals.iter_mut().zip(cp.iter().zip(cr)) {
                let n = x * y / T::TWO;
                *v = [n, if sphere { n } else { x * y }];
            }
        }
        for ((o, v), (&x, &y)) in co.iter_mut().zip(vals).zip(cp.iter().zip(cr)) {
            *o = check_finite("p", x)
                .and_then(|()| check_positive("radius", y))
                .and_then(|()| finite_result(v));
        }
    }
}

pub(crate) fn sphere<T: Float>(p: &[T], radius: &[T], out: &mut [Result<[T; 2], Error>]) {
    run(p, radius, out, true);
}

pub(crate) fn cylinder<T: Float>(p: &[T], radius: &[T], out: &mut [Result<[T; 2], Error>]) {
    run(p, radius, out, false);
}
