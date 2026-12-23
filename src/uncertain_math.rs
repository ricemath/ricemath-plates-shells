//! Private exact forward derivatives; never used by plain calls.
use crate::{Edge, Float};
use core::ops::{Add, Div, Mul, Neg, Sub};
#[derive(Debug, Clone, Copy)]
pub(crate) struct D {
    pub(crate) v: f64,
    pub(crate) g: [f64; 7],
}
impl D {
    const ZERO: Self = Self {
        v: 0.0,
        g: [0.0; 7],
    };
    const ONE: Self = Self {
        v: 1.0,
        g: [0.0; 7],
    };
    const TWO: Self = Self {
        v: 2.0,
        g: [0.0; 7],
    };
    const PI: Self = Self {
        v: core::f64::consts::PI,
        g: [0.0; 7],
    };
    fn from_f64(v: f64) -> Self {
        Self { v, g: [0.0; 7] }
    }
    pub(crate) fn variable(v: f64, i: usize) -> Self {
        Self {
            v,
            g: core::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }),
        }
    }
    fn chain(self, v: f64, slope: f64) -> Self {
        Self {
            v,
            g: self.g.map(|g| g * slope),
        }
    }
    fn sin(self) -> Self {
        self.chain(libm::sin(self.v), libm::cos(self.v))
    }
    fn cos(self) -> Self {
        self.chain(libm::cos(self.v), -libm::sin(self.v))
    }
    fn sqrt(self) -> Self {
        let v = libm::sqrt(self.v);
        self.chain(v, 0.5 / v)
    }
    fn ln_ratio(self, y: Self) -> Self {
        // Both stable logarithm branches have the same full derivative.
        Self {
            v: self.v.ln_ratio(y.v),
            g: core::array::from_fn(|i| {
                self.g.get(i).copied().unwrap_or(0.0) / self.v
                    - y.g.get(i).copied().unwrap_or(0.0) / y.v
            }),
        }
    }
}
impl Add for D {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            v: self.v + rhs.v,
            g: core::array::from_fn(|i| {
                self.g.get(i).copied().unwrap_or(0.0) + rhs.g.get(i).copied().unwrap_or(0.0)
            }),
        }
    }
}
impl Sub for D {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self + (-rhs)
    }
}
impl Neg for D {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            v: -self.v,
            g: self.g.map(|g| -g),
        }
    }
}
impl Mul for D {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        // Product rule, expressed with mul_add-free arithmetic for reproducibility.
        let g = core::array::from_fn(|i| {
            let a = self.g.get(i).copied().unwrap_or(0.0) * rhs.v;
            let b = rhs.g.get(i).copied().unwrap_or(0.0) * self.v;
            sum(a, b)
        });
        Self {
            v: self.v * rhs.v,
            g,
        }
    }
}
impl Div for D {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        let v = self.v / rhs.v;
        let g = core::array::from_fn(|i| {
            quotient_slope(
                self.g.get(i).copied().unwrap_or(0.0),
                rhs.g.get(i).copied().unwrap_or(0.0),
                v,
                rhs.v,
            )
        });
        Self { v, g }
    }
}
#[derive(Debug, Clone, Copy)]
pub(crate) enum Kind {
    Uniform,
    Point,
    Patch,
    Annular,
    Inner,
    Sphere,
    Cylinder,
    Cone,
    Ellipsoid,
    Torus,
    Weight,
    Snow,
    Roof,
    Plate,
}
impl Kind {
    pub(crate) fn names(self) -> &'static [&'static str] {
        match self {
            Self::Uniform => &["e", "h", "nu", "a", "q", "r"],
            Self::Point => &["e", "h", "nu", "a", "p", "r"],
            Self::Patch => &["e", "h", "nu", "a", "q", "c", "r"],
            Self::Annular => &["e", "h", "nu", "a", "b", "q", "r"],
            Self::Inner => &["e", "h", "nu", "a", "b", "p", "r"],
            Self::Sphere | Self::Cylinder => &["p", "radius"],
            Self::Cone => &["p", "alpha", "r0"],
            Self::Ellipsoid => &["p", "a", "b", "phi"],
            Self::Torus => &["p", "a", "r0", "phi"],
            Self::Weight => &["g", "radius", "phi"],
            Self::Snow => &["s", "radius", "phi"],
            Self::Roof => &["g", "alpha", "s"],
            Self::Plate => &["e", "h", "nu"],
        }
    }
    pub(crate) fn seam(self, x: &[D; 7]) -> Option<D> {
        let [_, _, _, _, _, c, r] = *x;
        if matches!(self, Self::Patch) {
            Some(r - c)
        } else {
            None
        }
    }
    pub(crate) fn limits(self, x: &[D; 7]) -> [(D, &'static str); 12] {
        let [a, b, c, d, e, f, g] = *x;
        let one = D::ONE;
        let half = D::from_f64(0.5);
        let pi = D::PI;
        let mut out = [(D::from_f64(f64::INFINITY), ""); 12];
        let limits: &[(D, &str)] = match self {
            Self::Sphere | Self::Cylinder => &[(b, "radius")],
            Self::Cone => &[(b, "alpha"), (pi * half - b, "alpha"), (c, "r0")],
            Self::Ellipsoid => &[(b, "a"), (c, "b"), (d, "phi"), (pi - d, "phi")],
            Self::Torus => &[(b, "a"), (c - b, "r0")],
            Self::Weight => &[(b, "radius"), (c, "phi"), (pi - c, "phi")],
            Self::Snow => &[(b, "radius"), (c, "phi"), (pi * half - c, "phi")],
            Self::Roof => &[(b, "alpha"), (pi * half - b, "alpha"), (c, "s")],
            Self::Plate => &[(a, "e"), (b, "h"), (c + one, "nu"), (half - c, "nu")],
            Self::Uniform => &[
                (a, "e"),
                (b, "h"),
                (c + one, "nu"),
                (half - c, "nu"),
                (d, "a"),
                (f, "r"),
                (d - f, "r"),
            ],
            Self::Point => &[
                (a, "e"),
                (b, "h"),
                (c + one, "nu"),
                (half - c, "nu"),
                (d, "a"),
                (f, "r"),
                (d - f, "r"),
                (f - half * d, "r/a"),
            ],
            Self::Patch => &[
                (a, "e"),
                (b, "h"),
                (c + one, "nu"),
                (half - c, "nu"),
                (d, "a"),
                (f, "c"),
                (d - f, "c"),
                (g, "r"),
                (d - g, "r"),
                (f - half * d, "c/a"),
                (g - half * d, "r/a"),
                (g - D::TWO * f, "r/c"),
            ],
            Self::Annular | Self::Inner => &[
                (a, "e"),
                (b, "h"),
                (c + one, "nu"),
                (half - c, "nu"),
                (d, "a"),
                (e, "b"),
                (d - e, "b"),
                (g - e, "r"),
                (d - g, "r"),
                (e - half * d, "b/a"),
                (g - half * d, "r/a"),
            ],
        };
        for (dst, &src) in out.iter_mut().zip(limits) {
            *dst = src;
        }
        out
    }
}

pub(crate) fn evaluate(kind: Kind, edge: Edge, x: &[D; 7], side: Option<bool>) -> [D; 5] {
    let [p, a, b, phi, _, _, _] = *x;
    let one = D::ONE;
    let two = D::TWO;
    let zero = D::ZERO;
    let pair = match kind {
        Kind::Sphere => [p * a / two, p * a / two],
        Kind::Cylinder => [p * a / two, p * a],
        Kind::Cone => [p * b / a.cos() / two, p * b / a.cos()],
        Kind::Ellipsoid => {
            let s = phi.sin();
            let t = a * s;
            let z = b * phi.cos();
            let gg = (t * t + z * z).sqrt();
            let r2 = a / gg * a;
            [
                p * r2 / two,
                p * r2 * (b * b - (a - b) * (a + b) * s * s) / (two * b * b),
            ]
        }
        Kind::Torus => {
            let r = b + a * phi.sin();
            [p * a * (r + b) / (two * r), p * a / two]
        }
        Kind::Weight => {
            let c = (b / two).cos();
            let t = two * c * c;
            [-p * a / t, p * a * (one / t - b.cos())]
        }
        Kind::Snow => [-p * a / two, -p * a / two * (two * b).cos()],
        Kind::Roof => {
            let s = a.sin();
            [-p * b / a.cos() / two, -p * b * s * s / a.cos()]
        }
        Kind::Plate => {
            let d = p * a * a * a / (D::from_f64(12.0) * (one - b) * (one + b));
            [d, zero]
        }
        Kind::Uniform => return uniform(edge, x),
        Kind::Point => return point(edge, x),
        Kind::Patch => return patch(edge, x, side),
        Kind::Annular | Kind::Inner => return annular(kind, edge, x),
    };
    let [a, b] = pair;
    [a, b, zero, zero, zero]
}

fn uniform(edge: Edge, x: &[D; 7]) -> [D; 5] {
    let [e, h, nu, a, q, r, _] = *x;
    let d = e * h * h * h / (D::from_f64(12.0) * (D::ONE - nu) * (D::ONE + nu));

    let (one, two, three) = (D::ONE, D::TWO, D::from_f64(3.0));
    let (sixteen, sixty_four) = (D::from_f64(16.0), D::from_f64(64.0));
    let s = (a - r) * (a + r);
    let qd = q / d;
    let [w, slope, mr, mt] = match edge {
        Edge::Clamped => [
            qd * s / sixty_four * s,
            -(qd * r / sixteen * s),
            q * ((three + nu) * s - two * a * a) / sixteen,
            q * ((one + three * nu) * s - two * nu * a * a) / sixteen,
        ],
        Edge::SimplySupported => [
            qd * s / sixty_four * (D::from_f64(4.0) * a * a / (one + nu) + s),
            -(qd * r / sixteen * (two * a * a / (one + nu) + s)),
            q * ((three + nu) * s) / sixteen,
            q * (two * (one - nu) * a * a + (one + three * nu) * s) / sixteen,
        ],
    };
    [w, slope, mr, mt, -(q * r / two)]
}

fn point(edge: Edge, x: &[D; 7]) -> [D; 5] {
    let [e, h, nu, a, p, r, _] = *x;
    let d = e * h * h * h / (D::from_f64(12.0) * (D::ONE - nu) * (D::ONE + nu));

    let (one, two, three) = (D::ONE, D::TWO, D::from_f64(3.0));
    let four = D::from_f64(4.0);
    let sixteen = D::from_f64(16.0);
    let pi = D::PI;
    let rho = r / a;
    let lg = r.ln_ratio(a);
    let om = (a - r) / a * ((a + r) / a);
    let k = p / (sixteen * pi) * (a * a) / d;
    let m4 = p / (four * pi);
    let sk = p / (four * pi) * r / d;
    let (w, slope, mr, mt) = match edge {
        Edge::Clamped => (
            k * (two * rho * rho * lg + om),
            sk * lg,
            -(m4 * (one + (one + nu) * lg)),
            -(m4 * (nu + (one + nu) * lg)),
        ),
        Edge::SimplySupported => {
            let cc = (three + nu) / (one + nu);
            (
                k * (cc * om + two * rho * rho * lg),
                sk * (lg - one / (one + nu)),
                -(m4 * (one + nu) * lg),
                m4 * ((one - nu) - (one + nu) * lg),
            )
        }
    };
    [w, slope, mr, mt, -(p / (two * pi)) / r]
}

fn patch(edge: Edge, x: &[D; 7], side: Option<bool>) -> [D; 5] {
    let [e, h, nu, a, q, c, r] = *x;
    let d = e * h * h * h / (D::from_f64(12.0) * (D::ONE - nu) * (D::ONE + nu));

    let (one, two) = (D::ONE, D::TWO);
    let (three, four) = (D::from_f64(3.0), D::from_f64(4.0));
    let sixteen = D::from_f64(16.0);
    let g = c / a;
    let rho = r / a;
    let lg = c.ln_ratio(a);
    let g2 = g * g;
    let g4 = g2 * g2;
    let rho_sq = rho * rho;
    let k1 = match edge {
        Edge::Clamped => four * g2 * lg - g4,
        Edge::SimplySupported => {
            ((one - nu) * g4 + four * g2 * ((one + nu) * lg - one)) / (one + nu)
        }
    };
    let kk = q / d * a * a * a / sixteen;
    let m16 = q * a * a / sixteen;
    let omg = (a - c) / a * ((a + c) / a);
    if side.unwrap_or(r.v <= c.v) {
        let wg = -(a * kk) * (-((g4 + two * g2) * lg) + (k1 / two - g2) * omg);
        let d2 = (c - r) / a * ((c + r) / a);
        let w = wg - a * kk * (d2 * ((g2 + rho_sq) / four + k1 / two));
        let slope = kk * rho * (rho_sq + k1);
        let mr = -(m16 * ((three + nu) * rho_sq + (one + nu) * k1));
        let mt = -(m16 * ((one + three * nu) * rho_sq + (one + nu) * k1));
        let qr = -(q * r) / two;
        [w, slope, mr, mt, qr]
    } else {
        let lr = r.ln_ratio(a);
        let lrg = r.ln_ratio(c);
        let om = (a - r) / a * ((a + r) / a);
        let w = -(a * kk)
            * (-(g4 * lr) - two * g2 * lg - two * g2 * rho_sq * lrg + (k1 / two - g2) * om);
        let slope = kk * (g4 / rho + four * g2 * rho * lrg + k1 * rho);
        let mr = -(m16
            * (four * g2 * ((one + nu) * lrg + one) + (one + nu) * k1 - (one - nu) * g4 / rho_sq));
        let mt = -(m16
            * (four * g2 * ((one + nu) * lrg + nu) + (one + nu) * k1 + (one - nu) * g4 / rho_sq));
        let qr = -(q * c * (c / r)) / two;
        [w, slope, mr, mt, qr]
    }
}

fn annular(kind: Kind, edge: Edge, x: &[D; 7]) -> [D; 5] {
    let [e, h, nu, a, b, load, r] = *x;
    let one = D::ONE;
    let d = e * h * h * h / (D::from_f64(12.0) * (one - nu) * (one + nu));
    let rho = r / a;
    let be = b / a;
    let rho2 = rho * rho;
    let be2 = be * be;
    let lg = r.ln_ratio(a);
    let lb = b.ln_ratio(a);
    let om = (a - r) / a * ((a + r) / a);
    let omb = (a - b) / a * ((a + b) / a);
    let den = (one + nu) * be2 + (one - nu);
    if matches!(kind, Kind::Annular) {
        let q = load;
        let (one, two) = (D::ONE, D::TWO);
        let three = D::from_f64(3.0);
        let four = D::from_f64(4.0);
        let sixteen = D::from_f64(16.0);
        let (c1, c2) = match edge {
            Edge::Clamped => {
                let boundary = be2 * (four * (one + nu) * lb + (one - nu));
                let c2 = -((boundary + (one + nu)) * be2) / den;
                (-one - c2, c2)
            }
            Edge::SimplySupported => {
                let c2 = -(be2 * ((three + nu) * omb + four * (one + nu) * be2 * lb))
                    / ((one - nu) * omb);
                let c1 = (four * be2 - (three + nu) + (one - nu) * c2) / (one + nu);
                (c1, c2)
            }
        };
        let kk = q / d * a * a * a / sixteen;
        let m = q * a * a / sixteen;
        let w = -(a * kk)
            * (om * (one + rho2) / four + be2 * om + two * be2 * rho2 * lg + c1 * om / two
                - c2 * lg);
        let slope = kk * (rho * rho2 - four * be2 * rho * lg + c1 * rho + c2 / rho);
        let mr = -(m
            * ((three + nu) * rho2 - four * be2 * ((one + nu) * lg + one) + (one + nu) * c1
                - (one - nu) * c2 / rho2));
        let mt = -(m
            * ((one + three * nu) * rho2 - four * be2 * ((one + nu) * lg + nu)
                + (one + nu) * c1
                + (one - nu) * c2 / rho2));
        let qr = -(q * a / two) * ((r - b) / a * ((r + b) / a) / rho);
        [w, slope, mr, mt, qr]
    } else {
        let p = load;
        let (one, two, nu) = (D::ONE, D::TWO, nu);
        let four = D::from_f64(4.0);
        let (c1, c2) = match edge {
            Edge::Clamped => {
                let c2 = ((one + nu) * lb + one) * be2 / den;
                (-c2, c2)
            }
            Edge::SimplySupported => {
                let c2 = (one + nu) * lb * be2 / ((one - nu) * omb);
                let c1 = (-one + (one - nu) * c2) / (one + nu);
                (c1, c2)
            }
        };
        let m = p / (four * D::PI);
        let kk = m * a / d;
        let w = -(a * kk) * (-(om / four) - rho2 * lg / two + c1 * om / two - c2 * lg);
        let slope = kk * (rho * lg + c1 * rho + c2 / rho);
        let mr = -(m * ((one + nu) * lg + one + (one + nu) * c1 - (one - nu) * c2 / rho2));
        let mt = -(m * ((one + nu) * lg + nu + (one + nu) * c1 + (one - nu) * c2 / rho2));
        let qr = -(p / (two * D::PI)) / r;
        [w, slope, mr, mt, qr]
    }
}

fn sum(a: f64, b: f64) -> f64 {
    a + b
}
fn quotient_slope(a: f64, b: f64, v: f64, den: f64) -> f64 {
    (a - b * v) / den
}
