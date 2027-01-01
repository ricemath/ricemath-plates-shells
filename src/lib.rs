//! Thin plates and shells for `f32` and `f64`: closed forms and series of Kirchhoff plate
//! theory and of the membrane and edge-bending theory of thin shells of revolution.
//!
//! The shared API provides [`Float`], [`Error`], [`Plate`] with its flexural rigidity,
//! and the edge condition [`Edge`]. Plate solutions include:
//! - Solid circular plates: [`circular_uniform`], [`circular_point`], [`circular_patch`].
//! - Annular plates with a free inner edge: [`annular_uniform`], [`annular_inner_load`].
//! - Rectangular plates: [`navier_uniform`], [`navier_patch`], [`navier_point`],
//!   [`levy_simply_supported`] and [`levy_clamped`].
//!
//! Shell solutions include [`sphere_pressure`], [`cylinder_pressure`], [`cone_pressure`],
//! [`ellipsoid_pressure`] and [`torus_pressure`] for membrane forces under pressure;
//! [`spherical_dome_weight`], [`spherical_dome_snow`] and [`conical_roof_weight`] for dome
//! loads; and [`cylinder_edge()`] for bending of a long cylinder under edge loads.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is unit-neutral: the caller gives every value in one consistent unit system (for
//! example metres and newtons: lengths in m, pressures in N/m^2, moments per unit length in
//! N m/m); angles are in radians. It is a calculation library of pure mechanics: it holds no
//! design code factor, clause or table. The crate allocates nothing and is `no_std` without
//! the default feature `std`. The crate depends on `libm` for elementary math functions and
//! `ricemath-core` for shared measured-value and uncertainty types. All transcendental math goes
//! through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_plates_shells::{
//!     Plate, Edge, circular_uniform, circular_point, circular_patch, annular_uniform,
//!     annular_inner_load, navier_uniform, navier_patch, navier_point,
//!     levy_simply_supported, levy_clamped, sphere_pressure, cylinder_pressure,
//!     cone_pressure, ellipsoid_pressure, torus_pressure, spherical_dome_weight,
//!     spherical_dome_snow, conical_roof_weight, cylinder_edge,
//! };
//! // Steel plate: E = 210 GPa, h = 10 mm, nu = 0.3; radius 0.5 m; pressure 10 kPa.
//! let p = Plate::new(210e9_f64, 0.01, 0.3).unwrap();
//! let [w, _slope, mr, _mt, _qr] = circular_uniform(&p, Edge::Clamped, 0.5, 1e4, 0.0).unwrap();
//! assert!(w > 0.0 && w < 1e-3);
//! assert!(mr > 0.0); // the radial moment at the centre has the sign of q
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

mod error;
mod float;
mod number;
mod numeric_slope;
mod plate;
pub mod uncertain;
mod uncertain_math;

pub mod circular;

pub mod convergence;

pub mod annular;
pub mod annular_edges;
pub mod batch;
pub mod circular_load;
pub mod circular_offcentre;
pub mod cylinder_edge;
pub mod dome;
pub mod levy;
pub mod levy_edges;
pub mod membrane;
pub mod navier;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use plate::{Edge, Plate};

pub use annular::{
    annular_inner_load, annular_inner_load_ratio, annular_uniform, annular_uniform_ratio,
};
pub use batch::{BatchError, batch_kernel, cylinder_pressure_batch, sphere_pressure_batch};
pub use circular::{circular_uniform, circular_uniform_ratio};
pub use circular_load::{
    circular_patch, circular_patch_ratio, circular_point, circular_point_ratio,
};
pub use cylinder_edge::{cylinder_edge, cylinder_edge_ratio};
pub use dome::{
    conical_roof_weight, conical_roof_weight_ratio, spherical_dome_snow, spherical_dome_snow_ratio,
    spherical_dome_weight, spherical_dome_weight_ratio,
};
pub use levy::{
    levy_clamped, levy_clamped_ratio, levy_simply_supported, levy_simply_supported_ratio,
};
pub use membrane::{
    cone_pressure, cone_pressure_ratio, cylinder_pressure, cylinder_pressure_ratio,
    ellipsoid_pressure, ellipsoid_pressure_ratio, sphere_pressure, sphere_pressure_ratio,
    torus_pressure, torus_pressure_ratio,
};
pub use navier::{
    navier_patch, navier_patch_ratio, navier_point, navier_point_ratio, navier_uniform,
    navier_uniform_ratio,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}
