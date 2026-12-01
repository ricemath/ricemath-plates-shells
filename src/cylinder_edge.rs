//! Bending of a long thin cylindrical shell under an edge moment and an edge shear force.
//!
//! Status: planned. Row `CYLINDER-EDGE-BENDING` writes this module and its test file
//! `tests/cylinder_edge.rs`, and sets `status: implemented` in `spec/cylinder_edge.yaml`.
//! Nothing else is in this file yet.
//!
//! Item to write (keep the signature exactly; the spec file holds the formulas, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn cylinder_edge<T: Float>(plate: &Plate<T>, radius: T, loads: [T; 2], x: T) -> Result<[T; 4], Error>
//! ```
//!
//! A long circular cylinder of radius `radius` and wall `plate` (thickness `plate.h`) with
//! an axisymmetric radial deflection `w(x)`: `D w'''' + (E h / R^2) w = 0`, `x >= 0` from the
//! loaded edge. `loads = [m0, q0]`: the edge moment and the edge shear force per unit length
//! of the circumference, with `Mx = -D w''` and `Qx = -D w'''`, so `Mx(0) = m0` and
//! `Qx(0) = q0`. The solution that decays with `x`, with `beta^4 = 3 (1 - nu^2) / (R^2 h^2)`.
//! The result is `[w, slope, mx, qx]` at `x`. In this operation order (left to right; `D =
//! plate.d`, `nu = plate.nu`, `h = plate.h`):
//!
//! ```text
//! be = sqrt(sqrt(3 * ((1 - nu) * (1 + nu)))) / sqrt(radius * h)
//! bx = be * x;  e = exp(-bx);  f1 = e * cos(bx);  f2 = e * sin(bx)
//! w = (be * m0 * (f2 - f1) - q0 * f1) / (2 * be * be * be * D)
//! slope = (2 * be * m0 * f1 + q0 * (f1 + f2)) / (2 * be * be * D)
//! mx = m0 * (f1 + f2) + q0 / be * f2
//! qx = q0 * (f1 - f2) - 2 * be * m0 * f2
//! ```
//!
//! Inputs, checked in this order: `radius` finite and > 0 (`InvalidInput` `"radius"`); `m0`,
//! `q0` finite (`"m0"`, `"q0"`); `x` finite and >= 0 (`"x"`).
//!
//! Fixture rows: `cylinder_edge` (method `-`), `args` = `e,h,nu,radius,m0,q0,x` (the first
//! three make the `Plate`), `index` 0 to 3; `beta x` from 0 to 40.
//!
//! Write the code without slice indexing (the lint `indexing_slicing` is an error in `src/`):
//! destructure the array (`let [m0, q0] = loads;`). Use the crate-internal helpers
//! `crate::error::{invalid, check_finite, check_positive, check_range}`.
