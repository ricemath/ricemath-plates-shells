//! Optional SIMD kernels. The scalar functions define every lane.

#[cfg(target_arch = "x86_64")]
mod x86_64;

/// The environment hook lets the test process select the scalar path.
pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        std::env::var_os("RICEMATH_PLATES_SHELLS_FORCE_SCALAR").is_none()
            && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    false
}

/// Returns false when the scalar kernel must fill the values.
pub(crate) fn fill<T: crate::Float>(p: &[T], r: &[T], vals: &mut [[T; 2]], sphere: bool) -> bool {
    if !available() {
        return false;
    }
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: available checked AVX2. Float is sealed to f32 and f64;
        // the selected kernel has that exact lane type. All slices have equal lengths.
        unsafe { x86_64::fill(p, r, vals, sphere) };
        true
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = (p, r, vals, sphere);
        false
    }
}
