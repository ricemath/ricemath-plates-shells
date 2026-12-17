//! Optional SIMD kernels. The scalar functions define every lane.

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;

/// The compile-time environment hook lets tests select the scalar path.
pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        option_env!("RICEMATH_PLATES_SHELLS_FORCE_SCALAR").is_none()
            && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(target_arch = "aarch64")]
    {
        option_env!("RICEMATH_PLATES_SHELLS_FORCE_SCALAR").is_none()
    }
    #[cfg(not(any(target_arch = "aarch64", all(feature = "std", target_arch = "x86_64"))))]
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
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: NEON is present on ARM64. Float is sealed to f32 and f64;
        // the selected kernel has that exact lane type. All slices have equal lengths.
        unsafe { aarch64::fill(p, r, vals, sphere) };
        true
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        let _ = (p, r, vals, sphere);
        false
    }
}
