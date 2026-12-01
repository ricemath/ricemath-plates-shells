//! Thin plates and shells for `f32` and `f64`: closed forms and series of Kirchhoff plate
//! theory and of the membrane and edge-bending theory of thin shells of revolution.
//!
//! The seed holds the shared API ([`Float`], [`Error`], the plate [`Plate`] with its flexural
//! rigidity, the edge condition [`Edge`]) and the solid circular plate under a uniform load
//! ([`circular_uniform`]). The rows of `PLAN.md` add the circular plate under a central point
//! load and a central patch load, the annular plate with a free inner edge, the Navier double
//! series (uniform, patch and point loads) and the Levy single series (uniform load) of
//! rectangular plates, the membrane forces of a sphere, cylinder, cone, ellipsoid and torus
//! under pressure, of a spherical dome and a conical roof under their weight and snow, and the
//! bending of a long cylinder under edge loads.
//!
//! The crate is unit-neutral: the caller gives every value in one consistent unit system (for
//! example metres and newtons: lengths in m, pressures in N/m^2, moments per unit length in
//! N m/m); angles are in radians. It is a calculation library of pure mechanics: it holds no
//! design code factor, clause or table. The crate allocates nothing and is `no_std` without
//! the default feature `std`. All transcendental math goes through `libm`, so results are the
//! same bits on every platform.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it. The
//! modules of the rows hold the description of what a row writes.
//!
//! ```
//! use ricemath_plates_shells::{Edge, Plate, circular_uniform};
//! // Steel plate: E = 210 GPa, h = 10 mm, nu = 0.3; radius 0.5 m; pressure 10 kPa.
//! let p = Plate::new(210e9_f64, 0.01, 0.3).unwrap();
//! let [w, _slope, mr, _mt, _qr] = circular_uniform(&p, Edge::Clamped, 0.5, 1e4, 0.0).unwrap();
//! assert!(w > 0.0 && w < 1e-3);
//! assert!(mr > 0.0); // the radial moment at the centre has the sign of q
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;
mod plate;

pub mod circular;

pub mod annular;
pub mod circular_load;
pub mod cylinder_edge;
pub mod dome;
pub mod levy;
pub mod membrane;
pub mod navier;

pub use error::Error;
pub use float::Float;
pub use plate::{Edge, Plate};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the items that the other rows wrote.
pub use circular::circular_uniform;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}
