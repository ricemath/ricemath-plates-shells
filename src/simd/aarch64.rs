//! NEON multiply, then divide, in the order of the scalar kernels.

use core::arch::aarch64::{
    vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64,
    vst1q_f32, vst1q_f64,
};

use crate::Float;

macro_rules! kernel {
    ($name:ident, $ty:ty, $lanes:literal, $load:ident, $mul:ident, $div:ident, $set:ident, $store:ident) => {
        /// NEON is present on ARM64. Caller checks, the lane type and equal slice lengths.
        #[target_feature(enable = "neon")]
        unsafe fn $name<T: Float>(p: &[T], r: &[T], vals: &mut [[T; 2]], sphere: bool) {
            let mut pc = p.chunks_exact($lanes);
            let mut rc = r.chunks_exact($lanes);
            let mut vc = vals.chunks_exact_mut($lanes);
            for ((p, r), v) in pc.by_ref().zip(rc.by_ref()).zip(vc.by_ref()) {
                // SAFETY: this chunk holds exactly $lanes elements of the selected type.
                let x = unsafe { $load(p.as_ptr().cast::<$ty>()) };
                // SAFETY: the radius chunk has the same type and full lane count.
                let y = unsafe { $load(r.as_ptr().cast::<$ty>()) };
                let product = $mul(x, y);
                let half = $div(product, $set(2.0));
                let mut full = [T::ZERO; $lanes];
                let mut halves = [T::ZERO; $lanes];
                // SAFETY: the array holds $lanes elements of the selected type.
                unsafe { $store(full.as_mut_ptr().cast::<$ty>(), product) };
                // SAFETY: the array holds $lanes elements of the selected type.
                unsafe { $store(halves.as_mut_ptr().cast::<$ty>(), half) };
                for ((v, h), f) in v.iter_mut().zip(halves).zip(full) {
                    *v = [h, if sphere { h } else { f }];
                }
            }
            for ((v, &p), &r) in vc
                .into_remainder()
                .iter_mut()
                .zip(pc.remainder())
                .zip(rc.remainder())
            {
                let n = p * r / T::TWO;
                *v = [n, if sphere { n } else { p * r }];
            }
        }
    };
}

kernel!(
    f64_lanes,
    f64,
    2,
    vld1q_f64,
    vmulq_f64,
    vdivq_f64,
    vdupq_n_f64,
    vst1q_f64
);
kernel!(
    f32_lanes,
    f32,
    4,
    vld1q_f32,
    vmulq_f32,
    vdivq_f32,
    vdupq_n_f32,
    vst1q_f32
);

/// NEON is present on ARM64. Caller checks and equal slice lengths. Float is sealed to the two lane types.
pub(super) unsafe fn fill<T: Float>(p: &[T], r: &[T], vals: &mut [[T; 2]], sphere: bool) {
    if T::MANTISSA_DIGITS == 24 {
        // SAFETY: the sealed Float type with 24 significand bits is f32; NEON is present on ARM64.
        unsafe { f32_lanes(p, r, vals, sphere) };
    } else {
        // SAFETY: the only other sealed Float type is f64; NEON is present on ARM64.
        unsafe { f64_lanes(p, r, vals, sphere) };
    }
}
