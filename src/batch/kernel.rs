//! Lane kernels of the batch functions. Each lane does the operations of the scalar function in
//! the same order, with no fused multiply-add and no reordered sum.

use crate::error::{Error, check_finite, check_positive, finite_result};
use crate::float::Float;

/// The most lanes in one chunk. The chunk arrays live on the stack.
pub(crate) const LANES: usize = 64;

/// The name of the kernel in use.
pub(crate) const fn name() -> &'static str {
    "scalar"
}

/// Runs `lane` on chunks of at most `LANES` pairs `(p, radius)`. A chunk is computed on the
/// stack first; then each lane gets the checks of the scalar function, in its order.
fn run<T: Float>(
    p: &[T],
    radius: &[T],
    out: &mut [Result<[T; 2], Error>],
    lane: fn(T, T) -> [T; 2],
) {
    for ((cp, cr), co) in p
        .chunks(LANES)
        .zip(radius.chunks(LANES))
        .zip(out.chunks_mut(LANES))
    {
        let mut vals = [[T::ZERO; 2]; LANES];
        for (v, (&x, &y)) in vals.iter_mut().zip(cp.iter().zip(cr.iter())) {
            *v = lane(x, y);
        }
        for ((o, v), (&x, &y)) in co.iter_mut().zip(vals).zip(cp.iter().zip(cr.iter())) {
            *o = check_finite("p", x)
                .and_then(|()| check_positive("radius", y))
                .and_then(|()| finite_result(v));
        }
    }
}

/// Sphere lanes: `p * radius / 2` twice.
pub(crate) fn sphere<T: Float>(p: &[T], radius: &[T], out: &mut [Result<[T; 2], Error>]) {
    run(p, radius, out, |p, r| {
        let n = p * r / T::TWO;
        [n, n]
    });
}

/// Cylinder lanes: `[p * radius / 2, p * radius]`.
pub(crate) fn cylinder<T: Float>(p: &[T], radius: &[T], out: &mut [Result<[T; 2], Error>]) {
    run(p, radius, out, |p, r| [p * r / T::TWO, p * r]);
}
