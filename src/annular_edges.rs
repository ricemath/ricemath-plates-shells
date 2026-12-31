//! Axisymmetric annular plates with independently chosen inner and outer edges.
//!
//! Derivation (direct integration of the plate equation; no source text read): write
//! `x = r/a`, `B = b/a`, and `L w = w'' + w'/x`. Then `L(L w) = q a^4/D`.
//! Its homogeneous basis is `1, x^2, ln(x), x^2 ln(x)`. A unit pressure particular
//! solution is `x^4/64`. For a ring of total force P at `C = c/a`, use the scale
//! `P a^2/(2 pi D)` and the particular solution
//! `H(x-C) ((x^2+C^2) ln(x/C) - x^2 + C^2)/4`.
//! It and its first two derivatives are continuous, while `(L w)'` jumps by `1/C`.
//! Thus `Qr = -D (L w)'/a^3` has the required jump `-P/(2 pi c)`.
//! Four edge equations determine the four homogeneous coefficients: supported
//! `w=Mr=0`, clamped `w=w'=0`, guided `w'=Qr=0`, free `Mr=Qr=0`.
//! Here `Mr=-D(w''+nu w'/x)/a^2` and `Mt=-D(w'/x+nu w'')/a^2`.
//! If both edges are guided/free there is no transverse reaction and a rigid
//! translation remains; those four pairs are rejected even for a zero load.
//!
//! Radii are normalized before solving the four equations with partial pivoting.
//! Thin-ring columns subtract their constant/linear logarithmic Taylor terms and
//! scale by powers of the log radius span; the remainders use convergent series.
//! The pressure particular subtracts its homogeneous initial data at the inner
//! edge, leaving a Taylor series starting at fourth order in `t=log(x/B)`:
//! `B^4 (exp(4t)+4 exp(2t)-5-4t-8t exp(2t))/64`. The homogeneous
//! columns use `1`, `t`, `exp(2t)-1-2t`, and `exp(2t)(t-1)+t+1`.
//! The last two remainders begin at orders two and three, respectively.
//! At `|t|<=1/2`, 32 terms for those remainders and 48 for pressure leave
//! exponential-series tails below binary64 rounding precision.
//! Work uses binary64 for both public float types; outputs are rounded to `T`.
//! Existing free-inner uniform and inner-edge load cases use their original APIs.

use crate::error::{check_finite, check_positive, check_range, finite_result, invalid};
use crate::uncertain::{Measured, MeasuredPlate, Uncertain, UncertainError};
use crate::{Edge, Error, Float, Plate};

/// Axisymmetric edge condition, in `[inner, outer]` order in the load APIs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnnularEdge {
    /// Zero deflection and radial moment.
    SimplySupported,
    /// Zero deflection and radial slope.
    Clamped,
    /// Zero radial slope and shear; deflection is unrestrained.
    Guided,
    /// Zero radial moment and shear.
    Free,
}

/// Uniform pressure on an annular plate with independent edge conditions.
///
/// # Usage
/// Call `annular_uniform_edges(&plate, [inner, outer], a, b, q, r)`.
/// `a > b > 0` and `b <= r <= a` are lengths; finite `q` is force/area.
/// Returns `[w, slope, mr, mt, qr]`: length, radians, two moments/length,
/// and force/length. Positive deflection follows positive pressure.
/// At least one edge must be simply supported or clamped.
///
/// # Examples
/// ```
/// use ricemath_plates_shells::Plate;
/// use ricemath_plates_shells::annular_edges::{AnnularEdge, annular_uniform_edges};
/// let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
/// let result = annular_uniform_edges(&plate,
///     [AnnularEdge::Clamped, AnnularEdge::Free], 0.5, 0.1, 1000.0, 0.3)?;
/// assert!(result[0] > 0.0);
/// # Ok::<(), ricemath_plates_shells::Error>(())
/// ```
///
/// # Errors
/// Returns `InvalidInput` for an unsupported `edges` pair, nonfinite arguments,
/// invalid radii, a singular numerical system, or a nonfinite result.
///
/// # See also
/// [`annular_ring`], [`crate::annular_uniform`].
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Method: `docs/methods/annular_edges.md#annular_uniform_edges`.
/// - Status: complete.
pub fn annular_uniform_edges<T: Float>(
    plate: &Plate<T>,
    edges: [AnnularEdge; 2],
    a: T,
    b: T,
    q: T,
    r: T,
) -> Result<[T; 5], Error> {
    validate(edges, a, b)?;
    check_finite("q", q)?;
    check_range("r", r, b, a)?;
    if let Some(outer) = legacy_edge(edges) {
        return crate::annular_uniform(plate, outer, a, b, q, r);
    }
    let aa = a.to_f64();
    let scale = q.to_f64() / plate.d.to_f64() * aa * aa * aa * aa;
    evaluate(plate, edges, [aa, b.to_f64(), r.to_f64()], None, scale)
}

/// Ring force on an annular plate with independent edge conditions.
///
/// # Usage
/// Call `annular_ring(&plate, [inner, outer], a, b, p, c, r)`.
/// `a > b > 0`, `b <= c <= a`, and `b <= r <= a` are lengths;
/// finite `p` is the total force uniformly spread around the ring at `c`.
/// Returns `[w, slope, mr, mt, qr]` in length, radians, moment/length,
/// moment/length, force/length. At `r=c`, shear is the outer-side limit.
/// This convention also applies at `c=a`; the interior shear differs by
/// `p/(2 pi a)`. At `c=b` the applied inner-edge force is included.
/// At least one edge must be simply supported or clamped.
///
/// # Examples
/// ```
/// use ricemath_plates_shells::Plate;
/// use ricemath_plates_shells::annular_edges::{AnnularEdge, annular_ring};
/// let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
/// let result = annular_ring(&plate,
///     [AnnularEdge::Free, AnnularEdge::Clamped], 0.5, 0.1, 100.0, 0.3, 0.2)?;
/// assert!(result[0] > 0.0);
/// # Ok::<(), ricemath_plates_shells::Error>(())
/// ```
///
/// # Errors
/// Returns `InvalidInput` for an unsupported `edges` pair, nonfinite arguments,
/// invalid radii, a singular numerical system, or a nonfinite result.
///
/// # See also
/// [`annular_uniform_edges`], [`crate::annular_inner_load`].
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Method: `docs/methods/annular_edges.md#annular_ring`.
/// - Status: complete.
pub fn annular_ring<T: Float>(
    plate: &Plate<T>,
    edges: [AnnularEdge; 2],
    a: T,
    b: T,
    p: T,
    c: T,
    r: T,
) -> Result<[T; 5], Error> {
    validate(edges, a, b)?;
    check_finite("p", p)?;
    check_range("c", c, b, a)?;
    check_range("r", r, b, a)?;
    if c == b {
        if let Some(outer) = legacy_edge(edges) {
            return crate::annular_inner_load(plate, outer, a, b, p, r);
        }
    }
    let aa = a.to_f64();
    let scale = p.to_f64() / (2.0 * <f64 as Float>::PI * plate.d.to_f64()) * aa * aa;
    evaluate(
        plate,
        edges,
        [aa, b.to_f64(), r.to_f64()],
        Some(c.to_f64() / aa),
        scale,
    )
}

fn legacy_edge(edges: [AnnularEdge; 2]) -> Option<Edge> {
    match edges {
        [AnnularEdge::Free, AnnularEdge::SimplySupported] => Some(Edge::SimplySupported),
        [AnnularEdge::Free, AnnularEdge::Clamped] => Some(Edge::Clamped),
        _ => None,
    }
}

fn validate<T: Float>(edges: [AnnularEdge; 2], a: T, b: T) -> Result<(), Error> {
    if !edges
        .iter()
        .any(|e| matches!(e, AnnularEdge::SimplySupported | AnnularEdge::Clamped))
    {
        return Err(invalid(
            "edges",
            "at least one edge must restrain deflection",
        ));
    }
    check_positive("a", a)?;
    check_positive("b", b)?;
    if b >= a {
        return Err(invalid("b", "must be less than a"));
    }
    Ok(())
}

// Each column is [w, w', w'', (L w)']; derivatives are with respect to x.
// Removing the constant/linear Taylor terms avoids almost parallel columns in thin rings.
fn remainders(t: f64) -> [f64; 3] {
    if t.abs() > 0.5 {
        let exponential = Float::exp(2.0 * t);
        return [
            Float::exp_m1(2.0 * t) - 2.0 * t,
            exponential * (t - 1.0) + t + 1.0,
            exponential * (2.0 * t - 1.0) + 1.0,
        ];
    }
    let mut power = 2.0 * t * t;
    let mut second = power;
    let mut third = 0.0;
    let mut derivative = 0.0;
    for n in 3..=32 {
        power *= 2.0 * t / f64::from(n);
        second += power;
        third += power * (f64::from(n) / 2.0 - 1.0);
    }
    let mut term = 2.0 * t * t;
    for n in 2..=32 {
        derivative += term * f64::from(n - 1);
        term *= 2.0 * t / f64::from(n + 1);
    }
    [second, third, derivative]
}

fn basis(x: f64, b: f64) -> [[f64; 4]; 4] {
    let log = x.ln_ratio(b);
    let span = -Float::ln(b);
    let [second, third, derivative] = remainders(log);
    let exponential = Float::exp(2.0 * log);
    let scale2 = span * span;
    let scale3 = scale2 * span;
    [
        [1.0, 0.0, 0.0, 0.0],
        [log / span, 1.0 / (x * span), -1.0 / (x * x * span), 0.0],
        [
            second / scale2,
            2.0 * Float::exp_m1(2.0 * log) / (x * scale2),
            (2.0 * exponential + 2.0) / (x * x * scale2),
            0.0,
        ],
        [
            third / scale3,
            derivative / (x * scale3),
            (4.0 * log * exponential - derivative) / (x * x * scale3),
            4.0 / (b * b * x * scale3),
        ],
    ]
}

// This pressure particular and its first three radial derivatives vanish at b.
fn pressure_particular(x: f64, b: f64) -> [f64; 4] {
    let t = x.ln_ratio(b);
    let b4 = b * b * b * b;
    if t == 0.0 {
        return [0.0; 4];
    }
    let (w, first, second) = if t.abs() <= 0.5 {
        let mut power4 = 1.0;
        let mut power2 = 1.0;
        let (mut w, mut first, mut second) = (0.0, 0.0, 0.0);
        for n in 1..=48 {
            let nf = f64::from(n);
            power4 *= 4.0 * t / nf;
            power2 *= 2.0 * t / nf;
            if n >= 4 {
                let term = (power4 + 4.0 * (1.0 - nf) * power2) / 64.0;
                w += term;
                first += nf * term / t;
                second += nf * (nf - 1.0) * term / t / t;
            }
        }
        (w, first, second)
    } else {
        let exp2 = Float::exp(2.0 * t);
        let exp4 = exp2 * exp2;
        (
            (exp4 + 4.0 * exp2 - 5.0 - 4.0 * t - 8.0 * t * exp2) / 64.0,
            (4.0 * exp4 - 16.0 * t * exp2 - 4.0) / 64.0,
            (16.0 * exp4 - 16.0 * exp2 * (1.0 + 2.0 * t)) / 64.0,
        )
    };
    [
        b4 * w,
        b4 * first / x,
        b4 * (second - first) / x / x,
        b * b * Float::exp_m1(2.0 * t) / (2.0 * x),
    ]
}

fn particular(x: f64, b: f64, ring: Option<f64>) -> [f64; 4] {
    match ring {
        None => pressure_particular(x, b),
        Some(c) if x < c => [0.0; 4],
        Some(c) => {
            let log = x.ln_ratio(c);
            let [_, third, derivative] = remainders(log);
            let factor = c * c / 4.0;
            [
                factor * third,
                factor * derivative / x,
                factor * (4.0 * log * Float::exp(2.0 * log) - derivative) / (x * x),
                1.0 / x,
            ]
        }
    }
}

fn conditions(edge: AnnularEdge, x: f64, nu: f64, v: [f64; 4]) -> [f64; 2] {
    let [w, slope, curvature, flux] = v;
    let moment = curvature + nu * slope / x;
    match edge {
        AnnularEdge::SimplySupported => [w, moment],
        AnnularEdge::Clamped => [w, slope],
        AnnularEdge::Guided => [slope, flux],
        AnnularEdge::Free => [moment, flux],
    }
}

fn evaluate<T: Float>(
    plate: &Plate<T>,
    edges: [AnnularEdge; 2],
    geometry: [f64; 3],
    ring: Option<f64>,
    scale: f64,
) -> Result<[T; 5], Error> {
    let [a, b, r] = geometry;
    let nu = plate.nu.to_f64();
    let mut matrix = [[0.0; 5]; 4];
    for (((edge, x), rows), inner) in edges
        .into_iter()
        .zip([b / a, 1.0])
        .zip(matrix.chunks_exact_mut(2))
        .zip([true, false])
    {
        let columns = basis(x, b / a).map(|v| conditions(edge, x, nu, v));
        let mut rhs = conditions(edge, x, nu, particular(x, b / a, ring));
        // A ring on the inner boundary supplies its own prescribed shear.
        if inner && ring == Some(x) && matches!(edge, AnnularEdge::Free | AnnularEdge::Guided) {
            if let Some(flux) = rhs.last_mut() {
                *flux -= 1.0 / x;
            }
        }
        for (i, row) in rows.iter_mut().enumerate() {
            for (cell, col) in row.iter_mut().zip(columns) {
                *cell = *col
                    .get(i)
                    .ok_or_else(|| invalid("result", "missing condition"))?;
            }
            if let Some(last) = row.last_mut() {
                *last = -rhs
                    .get(i)
                    .copied()
                    .ok_or_else(|| invalid("result", "missing condition"))?;
            }
        }
    }
    let coefficients = solve(matrix)?;
    let mut out = particular(r / a, b / a, ring);
    for (coefficient, column) in coefficients.into_iter().zip(basis(r / a, b / a)) {
        for (v, term) in out.iter_mut().zip(column) {
            *v += coefficient * term;
        }
    }
    let [w, slope, curvature, flux] = out;
    let moment_scale = plate.d.to_f64() * scale / a / a;
    finite_result([
        T::from_f64(scale * w),
        T::from_f64(scale / a * slope),
        T::from_f64(-moment_scale * (curvature + nu * slope / (r / a))),
        T::from_f64(-moment_scale * (slope / (r / a) + nu * curvature)),
        T::from_f64(-moment_scale / a * flux),
    ])
}

fn solve(mut matrix: [[f64; 5]; 4]) -> Result<[f64; 4], Error> {
    for col in 0..4 {
        let pivot = matrix
            .iter()
            .enumerate()
            .skip(col)
            .max_by(|(_, a), (_, b)| {
                a.get(col)
                    .copied()
                    .unwrap_or(0.0)
                    .abs()
                    .total_cmp(&b.get(col).copied().unwrap_or(0.0).abs())
            })
            .map_or(col, |(i, _)| i);
        matrix.swap(col, pivot);
        let row = matrix
            .get_mut(col)
            .ok_or_else(|| invalid("result", "missing pivot"))?;
        let value = row.get(col).copied().unwrap_or(0.0);
        if value == 0.0 || !value.is_finite() {
            return Err(invalid("result", "singular edge system"));
        }
        for cell in row.iter_mut() {
            *cell /= value;
        }
        let normalized = *row;
        for (i, row) in matrix.iter_mut().enumerate() {
            if i != col {
                let factor = row.get(col).copied().unwrap_or(0.0);
                for (cell, p) in row.iter_mut().zip(normalized) {
                    *cell -= factor * p;
                }
            }
        }
    }
    Ok(matrix.map(|[_, _, _, _, rhs]| rhs))
}

#[rustfmt::skip]
#[path = "generated/annular_edges.rs"]
mod forms;
pub use forms::*;

/// First-order independent uncertainty for [`annular_uniform_edges`].
///
/// # Usage
/// Measured arguments follow the plain units and order; edge settings and terms are exact.
/// Results use the plain field order. The nominal values retain the plain result bits.
///
/// Precision: slopes use f64 central differences with agreement checks, then round once to T.
/// This is a local linear estimate; correlations are not represented.
///
/// # Errors
/// Returns a plain input error or an unavailable error when a finite slope cannot be found.
///
/// # Examples
/// See the executable examples for every form in `docs/methods/uncertainty_rest.md`.
///
/// # See also
/// [`annular_uniform_edges`] for the nominal calculation.
///
/// # References
///
/// - Same method as `annular_uniform_edges`; see its references.
/// - Status: complete.
pub fn annular_uniform_edges_u<T: Float>(
    plate: &MeasuredPlate<T>,
    edges: [AnnularEdge; 2],
    a: Measured<T>,
    b: Measured<T>,
    q: Measured<T>,
    r: Measured<T>,
) -> Result<[Uncertain<T>; 5], UncertainError> {
    let nominal = annular_uniform_edges(
        &plate.plain,
        edges,
        a.value(),
        b.value(),
        q.value(),
        r.value(),
    );
    crate::uncertain::numerical(
        [plate.e, plate.h, plate.nu, a, b, q, r],
        ["e", "h", "nu", "a", "b", "q", "r"],
        nominal,
        |&[e, h, nu, a, b, q, r]| {
            annular_uniform_edges(&Plate::new(e, h, nu).ok()?, edges, a, b, q, r).ok()
        },
    )
}

/// First-order independent uncertainty for [`annular_ring`].
///
/// # Usage
/// Measured arguments follow the plain units and order; edge settings and terms are exact.
/// Results use the plain field order. The nominal values retain the plain result bits.
///
/// Precision: slopes use f64 central differences with agreement checks, then round once to T.
/// This is a local linear estimate; correlations are not represented.
///
/// # Errors
/// Returns a plain input error or an unavailable error when a finite slope cannot be found.
///
/// # Examples
/// See the executable examples for every form in `docs/methods/uncertainty_rest.md`.
///
/// # See also
/// [`annular_ring`] for the nominal calculation.
///
/// # References
///
/// - Same method as `annular_ring`; see its references.
/// - Status: complete.
pub fn annular_ring_u<T: Float>(
    plate: &MeasuredPlate<T>,
    edges: [AnnularEdge; 2],
    a: Measured<T>,
    b: Measured<T>,
    p: Measured<T>,
    c: Measured<T>,
    r: Measured<T>,
) -> Result<[Uncertain<T>; 5], UncertainError> {
    let nominal = annular_ring(
        &plate.plain,
        edges,
        a.value(),
        b.value(),
        p.value(),
        c.value(),
        r.value(),
    );
    crate::uncertain::numerical(
        [plate.e, plate.h, plate.nu, a, b, p, c, r],
        ["e", "h", "nu", "a", "b", "p", "c", "r"],
        nominal,
        |&[e, h, nu, a, b, p, c, r]| {
            annular_ring(&Plate::new(e, h, nu).ok()?, edges, a, b, p, c, r).ok()
        },
    )
}
