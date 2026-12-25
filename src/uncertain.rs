//! Optional first-order uncertainty propagation. Plain calls remain independent.
use crate::uncertain_math::{D, Kind, evaluate};
use crate::{Edge, Error, Float, Plate};
use core::fmt;

/// A nominal value with its nonnegative standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}
impl<T: Float> Measured<T> {
    /// Construct a measured input.
    /// # Usage
    /// Use the same units for value and standard deviation.
    /// # Errors
    /// Rejects a negative or nonfinite standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_plates_shells::uncertain::Measured;
    /// assert!(Measured::new(1.0_f64, 0.1).is_ok());
    /// ```
    /// # See also
    /// [`Self::exact`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured`.
    /// - Status: complete.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }
    /// Construct an exact input.
    /// # Usage
    /// Use when the input has no uncertainty.
    /// # Examples
    /// ```
    /// use ricemath_plates_shells::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).std_dev(), 0.0);
    /// ```
    /// # See also
    /// [`Self::new`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured`.
    /// - Status: complete.
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
    /// Read the nominal value.
    /// # Usage
    /// Pass this value to the corresponding plain call.
    /// # Examples
    /// ```
    /// use ricemath_plates_shells::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    /// # See also
    /// [`Self::std_dev`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured`.
    /// - Status: complete.
    pub fn value(self) -> T {
        self.value
    }
    /// Read the standard deviation.
    /// # Usage
    /// This has the units of the input.
    /// # Examples
    /// ```
    /// use ricemath_plates_shells::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    /// # See also
    /// [`Self::value`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured`.
    /// - Status: complete.
    pub fn std_dev(self) -> T {
        self.std_dev
    }
}
/// A warning classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The two-standard-deviation interval reaches a limit or seam.
    NearLimit,
}
/// A warning naming the affected input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// Classification.
    pub kind: WarningKind,
    /// Input name.
    pub input: &'static str,
}
impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}
/// An available output, in the units of the plain result.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// Plain nominal value.
    pub value: T,
    /// Propagated standard deviation.
    pub std_dev: T,
    /// A nearby limit or corner, if any.
    pub warning: Option<Warning>,
}
impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}
/// Reason that first-order uncertainty cannot represent an output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Explanation.
    pub reason: &'static str,
}
impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}
/// One independently available output of a multi-output function.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;
/// Uncertainty errors; the plain error type is unchanged.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// An invalid standard deviation.
    BadStdDev {
        /// Input name, empty for an unbound measured value.
        input: &'static str,
    },
    /// An invalid correlation matrix.
    BadCorrelation {
        /// Explanation.
        reason: &'static str,
    },
    /// No output can represent uncertainty.
    Unavailable(Unavailable),
    /// A plain input or result error.
    Plain(Error),
}
impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}
impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(e) => e.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}
impl core::error::Error for UncertainError {}
/// An output and its full gradient, including exact inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// Value, deviation and warning.
    pub output: Uncertain<T>,
    /// Partial derivatives in input order.
    pub gradient: [T; N],
}
/// The two independently available membrane force outputs.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Membrane<T> {
    /// Meridian force.
    pub n_meridian: Field<T>,
    /// Hoop force.
    pub n_hoop: Field<T>,
}
/// The five independently available circular plate outputs.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Circular<T> {
    /// Deflection.
    pub w: Field<T>,
    /// Slope.
    pub slope: Field<T>,
    /// Radial moment.
    pub mr: Field<T>,
    /// Tangential moment.
    pub mt: Field<T>,
    /// Radial shear.
    pub qr: Field<T>,
}
/// Propagation outputs in plain result order; unavailable fields remain independent.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Fields<T, const N: usize, const M: usize> {
    /// Full propagation records.
    pub fields: [Result<Propagated<T, N>, Unavailable>; M],
}
/// Measured material inputs for plate functions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeasuredPlate<T> {
    /// Nominal rigidity and its uncertainty.
    pub rigidity: Uncertain<T>,
    pub(crate) e: Measured<T>,
    pub(crate) h: Measured<T>,
    pub(crate) nu: Measured<T>,
    pub(crate) plain: Plate<T>,
}

pub(crate) fn membrane<T: Float, const N: usize>(f: Fields<T, N, 2>) -> Membrane<T> {
    let [a, b] = f.fields;
    Membrane {
        n_meridian: a.map(|v| v.output),
        n_hoop: b.map(|v| v.output),
    }
}
pub(crate) fn circular<T: Float, const N: usize>(f: Fields<T, N, 5>) -> Circular<T> {
    let [w, slope, mr, mt, qr] = f.fields;
    Circular {
        w: w.map(|v| v.output),
        slope: slope.map(|v| v.output),
        mr: mr.map(|v| v.output),
        mt: mt.map(|v| v.output),
        qr: qr.map(|v| v.output),
    }
}

// Unpivoted LDL^T also accepts singular PSD matrices. A zero pivot must have a zero residual column.
fn correlation<const N: usize>(r: Option<[[f64; N]; N]>) -> Result<[[f64; N]; N], UncertainError> {
    let r = r.unwrap_or_else(|| {
        core::array::from_fn(|i| core::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }))
    });
    let bad = |reason| UncertainError::BadCorrelation { reason };
    for (i, row) in r.iter().enumerate() {
        for (j, &v) in row.iter().enumerate() {
            let other = r
                .get(j)
                .and_then(|x| x.get(i))
                .copied()
                .ok_or_else(|| bad("has invalid dimensions"))?;
            if !v.is_finite() || (v - other).abs() > 0.0 {
                return Err(bad("is not finite and symmetric"));
            }
            if i == j && (v - 1.0).abs() > 0.0 {
                return Err(bad("has a diagonal other than 1"));
            }
            if v.abs() > 1.0 {
                return Err(bad("is not positive semidefinite"));
            }
        }
    }
    let mut l = [[0.0; N]; N];
    let mut d = [0.0; N];
    for (j, row) in r.iter().enumerate() {
        let mut pivot = 1.0;
        let lj = l
            .get(j)
            .copied()
            .ok_or_else(|| bad("has invalid dimensions"))?;
        for ((&lk, &dk), _) in lj.iter().zip(&d).zip(0..j) {
            pivot -= lk * lk * dk;
        }
        if pivot < -64.0 * f64::EPSILON {
            return Err(bad("is not positive semidefinite"));
        }
        let pivot = pivot.max(0.0);
        if let Some(x) = d.get_mut(j) {
            *x = pivot;
        }
        for (i, li) in l.iter_mut().enumerate().skip(j + 1) {
            let mut residual = row
                .get(i)
                .copied()
                .ok_or_else(|| bad("has invalid dimensions"))?;
            for ((&a, &b), &dk) in li.iter().zip(&lj).zip(&d).take(j) {
                residual -= a * b * dk;
            }
            if pivot == 0.0 && residual.abs() > 64.0 * f64::EPSILON {
                return Err(bad("is not positive semidefinite"));
            }
            if let Some(x) = li.get_mut(j) {
                *x = if pivot > 0.0 { residual / pivot } else { 0.0 };
            }
        }
    }
    Ok(r)
}
fn deviation<const N: usize>(g: &[f64; N], u: &[f64; N], r: &[[f64; N]; N]) -> f64 {
    let scale = g
        .iter()
        .zip(u)
        .map(|(a, b)| if *b == 0.0 { 0.0 } else { (a * b).abs() })
        .fold(0.0, f64::max);
    if scale == 0.0 {
        return 0.0;
    }
    let mut sum = 0.0;
    for ((&gi, &ui), row) in g.iter().zip(u).zip(r) {
        for ((&gj, &uj), &rij) in g.iter().zip(u).zip(row) {
            if ui > 0.0 && uj > 0.0 {
                sum += (gi * ui / scale) * (gj * uj / scale) * rij;
            }
        }
    }
    scale * libm::sqrt(sum.max(0.0))
}
fn near<const N: usize>(x: D, u: &[f64; N], r: &[[f64; N]; N]) -> bool {
    let g = core::array::from_fn(|i| x.g.get(i).copied().unwrap_or(0.0));
    let s = deviation(&g, u, r);
    s > 0.0 && x.v.abs() <= 2.0 * s
}

pub(crate) fn run<T: Float, const N: usize, const M: usize>(
    kind: Kind,
    edge: Edge,
    values: [T; N],
    stds: [T; N],
    matrix: Option<[[T; N]; N]>,
    full: bool,
    plain: impl FnOnce() -> Result<[T; M], Error>,
) -> Result<Fields<T, N, M>, UncertainError> {
    let names = kind.names();
    for (&s, &input) in stds.iter().zip(names) {
        if !s.is_finite() || s < T::ZERO {
            return Err(UncertainError::BadStdDev { input });
        }
    }
    let r = correlation(matrix.map(|r| r.map(|row| row.map(Float::to_f64))))?;
    let nominal = plain()?;
    if !full && stds.iter().all(|s| *s == T::ZERO) {
        return Ok(Fields {
            fields: nominal.map(|value| {
                Ok(Propagated {
                    output: Uncertain {
                        value,
                        std_dev: T::ZERO,
                        warning: None,
                    },
                    gradient: [T::ZERO; N],
                })
            }),
        });
    }
    let u = stds.map(Float::to_f64);
    let x: [D; 7] =
        core::array::from_fn(|i| D::variable(values.get(i).copied().map_or(0.0, Float::to_f64), i));
    let mut warning = None;
    for (distance, input) in kind.limits(&x) {
        if near(distance, &u, &r) && warning.is_none() {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input,
            });
        }
    }
    let seam = kind.seam(&x);
    let crossing = seam.is_some_and(|d| near(d, &u, &r));
    if crossing {
        warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: "r/c",
        });
    }
    let missing = Unavailable {
        reason: "no finite uncertainty or gradient in the output type",
    };
    let derivatives = corner(kind, edge, &x, &u, &r, crossing);
    let fields = core::array::from_fn(|i| {
        let Some(&value) = nominal.get(i) else {
            return Err(missing);
        };
        let (g, s) = derivatives.get(i).copied().unwrap_or(Err(missing))?;
        if g.iter()
            .zip(&u)
            .any(|(g, u)| !g.is_finite() && (full || *u > 0.0))
        {
            return Err(missing);
        }
        let gradient = if full {
            g.map(T::from_f64)
        } else {
            [T::ZERO; N]
        };
        let std_dev = T::from_f64(s);
        if !std_dev.is_finite() || gradient.iter().any(|g| !g.is_finite()) {
            return Err(missing);
        }
        Ok(Propagated {
            output: Uncertain {
                value,
                std_dev,
                warning,
            },
            gradient,
        })
    });
    if fields.iter().all(Result::is_err) {
        return Err(UncertainError::Unavailable(missing));
    }
    Ok(Fields { fields })
}

fn corner<const N: usize>(
    kind: Kind,
    edge: Edge,
    x: &[D; 7],
    u: &[f64; N],
    r: &[[f64; N]; N],
    crossing: bool,
) -> [Result<([f64; N], f64), Unavailable>; 5] {
    let y = evaluate(kind, edge, x, None);
    let sides = if crossing {
        Some((
            evaluate(kind, edge, x, Some(false)),
            evaluate(kind, edge, x, Some(true)),
        ))
    } else {
        None
    };
    let missing = Unavailable {
        reason: "no finite uncertainty or gradient in the output type",
    };
    core::array::from_fn(|i| {
        let Some(&dy) = y.get(i) else {
            return Err(missing);
        };
        let mut g: [f64; N] = core::array::from_fn(|j| dy.g.get(j).copied().unwrap_or(0.0));
        let mut s = deviation(&g, u, r);
        if let Some((left, right)) = sides {
            if let (Some(l), Some(rr)) = (left.get(i), right.get(i)) {
                let gl = core::array::from_fn(|j| l.g.get(j).copied().unwrap_or(0.0));
                let gr = core::array::from_fn(|j| rr.g.get(j).copied().unwrap_or(0.0));
                let sl = deviation(&gl, u, r);
                let sr = deviation(&gr, u, r);
                if sl >= sr {
                    g = gl;
                    s = sl;
                } else {
                    g = gr;
                    s = sr;
                }
                // Compare the actual side values at the switching surface, never extrapolated nominal values.
                let mut at = *x;
                if let (Some(c), Some(rad)) = (x.get(5), at.get_mut(6)) {
                    *rad = *c;
                }
                let yl = evaluate(kind, edge, &at, Some(false));
                let yr = evaluate(kind, edge, &at, Some(true));
                let step = yl
                    .get(i)
                    .zip(yr.get(i))
                    .map_or(0.0, |(a, b)| (a.v - b.v).abs());
                if step > 0.01 * s {
                    return Err(Unavailable {
                        reason: "r/c seam has an output jump",
                    });
                }
                if s > 0.0 {
                    let factor = (s + step) / s;
                    g = g.map(|v| v * factor);
                    s += step;
                }
            }
        }
        Ok((g, s))
    })
}

impl core::error::Error for Unavailable {}
