//! Numbers with an uncertainty: a value and a standard deviation (`std_dev`).
//!
//! A caller who does not want uncertainty does not use this module. Each `_u` function takes
//! one [`Measured`] for each real input of its plain function, in the same order, and
//! returns an [`Uncertain`] result. The value has the same bits as the plain result. The
//! `std_dev` of the forms backed by this engine follows from exact partial derivatives g
//! (forward-mode differentiation of the same code). The struct-based phase-change forms
//! use checked central differences, as their function documentation describes:
//! `variance = sum over i, j of g[i] g[j] u[i] u[j] r[i][j]`, with `u` the standard deviations
//! and `r` the correlation matrix (the identity when none is given).
//!
//! The types `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are the
//! shared types of `ricemath_core::measured`, so a measured value goes into the `_u` functions
//! of every ricemath library with no conversion.
//!
//! A warning `near_limit` names the input when nominal +/- 2 standard deviations of it leaves
//! the validity range, or when the nominal point is within 2 standard deviations of a seam of
//! the formula whose step is small (a corner). At a jump the output is unavailable.

#![expect(
    clippy::indexing_slicing,
    reason = "fixed-size arrays indexed by the input number, which is below N by construction; a checked get at each site would add an unreachable error path; stays because removing it fires at 72 sites of the arithmetic core and the rewrite risks changing results"
)]

use core::cmp::Ordering;
use core::fmt;
use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::error::Error;
use crate::estimate::Estimate;
use crate::float::Float;

pub use num_core::Fraction;
pub use num_core::measured::{
    Field, Measured, MeasuredFloat, Unavailable, Uncertain, Warning, WarningKind,
};

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A `std_dev` is negative, infinite or NaN.
    BadStdDev {
        /// The input, or an empty text.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gave an error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(e: num_core::measured::UncertainError) -> Self {
        match e {
            num_core::measured::UncertainError::BadStdDev { input } => Self::BadStdDev { input },
            num_core::measured::UncertainError::BadCorrelation { reason } => {
                Self::BadCorrelation { reason }
            }
            num_core::measured::UncertainError::Unavailable(u) => Self::Unavailable(u),
            _ => Self::BadStdDev { input: "" },
        }
    }
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form: the output and the full gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivative of the output for each input, also of an exact input.
    pub gradient: [T; N],
}

// ---------------------------------------------------------------------------------------------
// Forward-mode derivative number. It implements `Float`, so the plain generic code runs on it.

/// A value with its partial derivatives for `N` inputs.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Dual<const N: usize> {
    pub(crate) v: f64,
    pub(crate) g: [f64; N],
}

/// `a * g`, with 0 for a zero `g` (an exact constant has a zero derivative, also when `a` is
/// infinite).
fn sc(a: f64, g: f64) -> f64 {
    if g == 0.0 { 0.0 } else { a * g }
}

impl<const N: usize> Dual<N> {
    fn map(self, v: f64, a: f64) -> Self {
        let mut g = [0.0; N];
        for (o, s) in g.iter_mut().zip(self.g) {
            *o = sc(a, s);
        }
        Self { v, g }
    }
    fn constant(v: f64) -> Self {
        Self { v, g: [0.0; N] }
    }
}

/// The inputs as derivative numbers: input `i` has derivative 1 for itself.
pub(crate) fn seed<const N: usize>(x: &[f64; N]) -> [Dual<N>; N] {
    let mut out = [Dual::constant(0.0); N];
    for (i, o) in out.iter_mut().enumerate() {
        o.v = x[i];
        o.g[i] = 1.0;
    }
    out
}

impl<const N: usize> PartialEq for Dual<N> {
    fn eq(&self, o: &Self) -> bool {
        self.v == o.v
    }
}
impl<const N: usize> PartialOrd for Dual<N> {
    // A comparison selects a branch by the value; the branch carries its own derivative.
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        self.v.partial_cmp(&o.v)
    }
}
impl<const N: usize> fmt::Display for Dual<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.v)
    }
}
impl<const N: usize> Add for Dual<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let mut g = [0.0; N];
        for (i, x) in g.iter_mut().enumerate() {
            *x = self.g[i] + o.g[i];
        }
        Self { v: self.v + o.v, g }
    }
}
impl<const N: usize> Sub for Dual<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        let mut g = [0.0; N];
        for (i, x) in g.iter_mut().enumerate() {
            *x = self.g[i] - o.g[i];
        }
        Self { v: self.v - o.v, g }
    }
}
impl<const N: usize> Mul for Dual<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let mut g = [0.0; N];
        for (i, x) in g.iter_mut().enumerate() {
            *x = sc(o.v, self.g[i]) + sc(self.v, o.g[i]);
        }
        Self { v: self.v * o.v, g }
    }
}
impl<const N: usize> Div for Dual<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        let mut g = [0.0; N];
        for (i, x) in g.iter_mut().enumerate() {
            *x = sc(1.0 / o.v, self.g[i]) - sc(q / o.v, o.g[i]);
        }
        Self { v: q, g }
    }
}
impl<const N: usize> Neg for Dual<N> {
    type Output = Self;
    fn neg(self) -> Self {
        self.map(-self.v, -1.0)
    }
}

impl<const N: usize> Float for Dual<N> {
    const ZERO: Self = Self {
        v: 0.0,
        g: [0.0; N],
    };
    const ONE: Self = Self {
        v: 1.0,
        g: [0.0; N],
    };
    const TWO: Self = Self {
        v: 2.0,
        g: [0.0; N],
    };
    const HALF: Self = Self {
        v: 0.5,
        g: [0.0; N],
    };
    const NAN: Self = Self {
        v: f64::NAN,
        g: [0.0; N],
    };
    const EPSILON: Self = Self {
        v: f64::EPSILON,
        g: [0.0; N],
    };
    const MAX: Self = Self {
        v: f64::MAX,
        g: [0.0; N],
    };
    const MIN_POSITIVE: Self = Self {
        v: f64::MIN_POSITIVE,
        g: [0.0; N],
    };
    const MANTISSA_DIGITS: u32 = 53;

    fn from_f64(v: f64) -> Self {
        Self::constant(v)
    }
    fn to_f64(self) -> f64 {
        self.v
    }
    fn abs(self) -> Self {
        let s = if self.v < 0.0 { -1.0 } else { 1.0 };
        self.map(libm::fabs(self.v), s)
    }
    fn sqrt(self) -> Self {
        let r = libm::sqrt(self.v);
        self.map(r, 0.5 / r)
    }
    fn cbrt(self) -> Self {
        let r = libm::cbrt(self.v);
        self.map(r, 1.0 / (3.0 * r * r))
    }
    fn powf(self, p: Self) -> Self {
        let v = libm::pow(self.v, p.v);
        let a = p.v * libm::pow(self.v, p.v - 1.0);
        let b = v * libm::log(self.v);
        let mut g = [0.0; N];
        for (i, x) in g.iter_mut().enumerate() {
            *x = sc(a, self.g[i]) + sc(b, p.g[i]);
        }
        Self { v, g }
    }
    fn exp(self) -> Self {
        let r = libm::exp(self.v);
        self.map(r, r)
    }
    fn exp_m1(self) -> Self {
        self.map(libm::expm1(self.v), libm::exp(self.v))
    }
    fn ln(self) -> Self {
        self.map(libm::log(self.v), 1.0 / self.v)
    }
    fn ln_1p(self) -> Self {
        self.map(libm::log1p(self.v), 1.0 / (1.0 + self.v))
    }
    fn is_nan(self) -> bool {
        self.v.is_nan()
    }
    fn is_finite(self) -> bool {
        self.v.is_finite()
    }
}

// ---------------------------------------------------------------------------------------------
// The engine.

/// The candidate gradients of a function at the nominal point, one for each combination of
/// the sides of the seams that are near, and the largest step across a seam.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Analysis<const N: usize> {
    pub(crate) grads: [[f64; N]; 8],
    pub(crate) count: usize,
    pub(crate) step: f64,
    pub(crate) seam: Option<&'static str>,
}

impl<const N: usize> Analysis<N> {
    pub(crate) fn single(g: [f64; N]) -> Self {
        Self {
            grads: [g; 8],
            count: 1,
            step: 0.0,
            seam: None,
        }
    }
    pub(crate) fn empty() -> Self {
        Self {
            grads: [[0.0; N]; 8],
            count: 0,
            step: 0.0,
            seam: None,
        }
    }
    pub(crate) fn push(&mut self, g: [f64; N]) {
        if self.count < 8 {
            self.grads[self.count] = g;
            self.count += 1;
        }
    }
}

/// True when `x` is within 2 standard deviations (`sd` > 0) of the seam `at`.
pub(crate) fn near(x: f64, at: f64, sd: f64) -> bool {
    sd > 0.0 && libm::fabs(x - at) <= 2.0 * sd
}

/// The gradient of `f` at `x`.
pub(crate) fn gradient_of<const N: usize>(
    x: &[f64; N],
    f: impl Fn([Dual<N>; N]) -> Dual<N>,
) -> [f64; N] {
    f(seed(x)).g
}

fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        if r[i][i].partial_cmp(&1.0) != Some(Ordering::Equal) {
            return bad("must have 1 on the diagonal");
        }
        for j in 0..N {
            if !r[i][j].is_finite()
                || r[i][j].partial_cmp(&r[j][i]) != Some(Ordering::Equal)
                || libm::fabs(r[i][j]) > 1.0
            {
                return bad("must be symmetric with entries in [-1, 1]");
            }
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = r[j][j];
        for lk in l[j].iter().take(j) {
            d -= lk * lk;
        }
        if d < -1e-12 {
            return bad("must be positive semidefinite");
        }
        l[j][j] = libm::sqrt(d.max(0.0));
        for i in (j + 1)..N {
            let mut s = r[i][j];
            for k in 0..j {
                s -= l[i][k] * l[j][k];
            }
            if l[j][j] > 1e-9 {
                l[i][j] = s / l[j][j];
            } else if libm::fabs(s) > 1e-9 {
                return bad("must be positive semidefinite");
            }
        }
    }
    Ok(())
}

/// The standard deviation of `sum g[i] g[j] cov[i][j]`. A term with a zero covariance or a
/// non-finite slope adds nothing. When that sum is not finite (an intermediate product is above
/// about 1.8e308), it is rescaled: with `sd[i] = sqrt(cov[i][i])` and `m` the largest
/// `|g[i] sd[i]|`, the result is `m * sqrt(sum (g[i] sd[i] / m) (g[j] sd[j] / m) r[i][j])`, where
/// `r[i][j] = cov[i][j] / (sd[i] sd[j])`. Returns NaN when that is not possible, so a caller
/// never reads a NaN as 0.
pub(crate) fn std_of_sum<const N: usize>(g: &[f64; N], cov: &[[f64; N]; N]) -> f64 {
    let mut s = 0.0;
    for i in 0..N {
        for j in 0..N {
            if cov[i][j] != 0.0 && g[i].is_finite() && g[j].is_finite() {
                s += g[i] * g[j] * cov[i][j];
            }
        }
    }
    if s.is_finite() {
        return libm::sqrt(s.max(0.0));
    }
    let mut sd = [0.0; N];
    let mut m = 0.0;
    for i in 0..N {
        sd[i] = libm::sqrt(cov[i][i]);
        if !sd[i].is_finite() || !g[i].is_finite() {
            return f64::NAN;
        }
        // Divide before multiplying so a finite scale is retained when g * sd overflows.
        let magnitude = if sd[i] == 0.0 { 0.0 } else { libm::fabs(g[i]) * sd[i] };
        m = magnitude.max(m);
    }
    if !m.is_finite() {
        return f64::NAN;
    }
    let mut t = 0.0;
    for i in 0..N {
        for j in 0..N {
            if cov[i][j] != 0.0 && sd[i] > 0.0 && sd[j] > 0.0 {
                let ui = (g[i] / m) * sd[i];
                let uj = (g[j] / m) * sd[j];
                t += ui * uj * ((cov[i][j] / sd[i]) / sd[j]);
            }
        }
    }
    m * libm::sqrt(t.max(0.0))
}

/// A reason that names the input.
fn slope_reason(name: &str) -> &'static str {
    match name {
        "re" => "no finite single slope with respect to re",
        "pr" => "no finite single slope with respect to pr",
        "ra" => "no finite single slope with respect to ra",
        "pr_wall" => "no finite single slope with respect to pr_wall",
        "viscosity_ratio" => "no finite single slope with respect to viscosity_ratio",
        "h_over_l" => "no finite single slope with respect to h_over_l",
        "ml" => "no finite single slope with respect to ml",
        "tip_parameter" => "no finite single slope with respect to tip_parameter",
        "inner_mr" => "no finite single slope with respect to inner_mr",
        "outer_mr" => "no finite single slope with respect to outer_mr",
        "xi_over_x" => "no finite single slope with respect to xi_over_x",
        "re_c" => "no finite single slope with respect to re_c",
        "diameter_ratio" => "no finite single slope with respect to diameter_ratio",
        "rel_roughness" => "no finite single slope with respect to rel_roughness",
        "gr" => "no finite single slope with respect to gr",
        "l_over_d" => "no finite single slope with respect to l_over_d",
        "nu_forced" => "no finite single slope with respect to nu_forced",
        "nu_natural" => "no finite single slope with respect to nu_natural",
        "exponent" => "no finite single slope with respect to exponent",
        "st_over_sl" => "no finite single slope with respect to st_over_sl",
        "st_over_d" => "no finite single slope with respect to st_over_d",
        "longitudinal_pitch" => "no finite single slope with respect to longitudinal_pitch",
        _ => "no finite single slope with respect to an input",
    }
}

/// The `near_limit` check: does nominal +/- 2 standard deviations of an input leave the range?
fn limit_warning<const N: usize>(
    names: &[&'static str; N],
    x: &[f64; N],
    sd: &[f64; N],
    est_flag: Option<&'static str>,
    plain: &dyn Fn([f64; N]) -> Result<Estimate<f64>, Error>,
) -> Option<Warning> {
    let near = |input| {
        Some(Warning {
            kind: WarningKind::NearLimit,
            input,
        })
    };
    if let Some(name) = est_flag {
        return near(name);
    }
    for i in 0..N {
        if sd[i] > 0.0 {
            for sign in [-2.0, 2.0] {
                let mut y = *x;
                y[i] += sign * sd[i];
                if !matches!(plain(y), Ok(e) if e.out_of_range.is_none()) {
                    return near(names[i]);
                }
            }
        }
    }
    None
}

/// The analysis callback of [`engine`]: the nominal point and the covariance in, the gradients out.
type AnalyseFn<'a, const N: usize> =
    dyn Fn(&[f64; N], &[[f64; N]; N]) -> Result<Analysis<N>, Error> + 'a;

/// Picks the gradient with the largest standard deviation. Returns its index and the deviation.
/// A non-finite gradient, or a NaN sum, is an `Unavailable` error.
fn scan_gradients<const N: usize>(
    an: &Analysis<N>,
    names: &[&'static str; N],
    sd: &[f64; N],
    cov: &[[f64; N]; N],
    strict: bool,
    exact: bool,
) -> Result<(usize, f64), UncertainError> {
    let unavailable = |reason| UncertainError::Unavailable(Unavailable { reason });
    let mut best = 0;
    let mut u = -1.0;
    for (k, g) in an.grads.iter().enumerate().take(an.count) {
        for i in 0..N {
            if !g[i].is_finite() && (strict || sd[i] > 0.0) {
                return Err(unavailable(slope_reason(names[i])));
            }
        }
        let s = if exact { 0.0 } else { std_of_sum(g, cov) };
        if s.is_nan() {
            return Err(unavailable(
                "the uncertainty sum is not finite at this input",
            ));
        }
        if s > u {
            u = s;
            best = k;
        }
    }
    Ok((best, u))
}

/// The shared work of every `_u` and `_propagate` function. `strict` is the `_propagate`
/// rule: every derivative must be finite, also of an exact input.
pub(crate) fn engine<T: Float, const N: usize>(
    est: Estimate<T>,
    names: &[&'static str; N],
    values: &[T; N],
    std_devs: &[T; N],
    correlation: Option<&[[T; N]; N]>,
    strict: bool,
    plain: &dyn Fn([f64; N]) -> Result<Estimate<f64>, Error>,
    analyse: &AnalyseFn<'_, N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let mut x = [0.0; N];
    let mut sd = [0.0; N];
    for i in 0..N {
        x[i] = values[i].to_f64();
        sd[i] = std_devs[i].to_f64();
        if !(sd[i].is_finite() && sd[i] >= 0.0) {
            return Err(UncertainError::BadStdDev { input: names[i] });
        }
    }
    let mut r = [[0.0; N]; N];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    if let Some(c) = correlation {
        for i in 0..N {
            for j in 0..N {
                r[i][j] = c[i][j].to_f64();
            }
        }
        check_correlation(&r)?;
    }
    let mut cov = [[0.0; N]; N];
    for i in 0..N {
        for j in 0..N {
            cov[i][j] = sd[i] * sd[j] * r[i][j];
        }
    }
    let an = analyse(&x, &cov)?;
    let exact = sd.iter().all(|s| *s == 0.0);
    let unavailable = |reason| UncertainError::Unavailable(Unavailable { reason });
    let (best, u) = scan_gradients(&an, names, &sd, &cov, strict, exact)?;
    let mut grad = an.grads[best];
    let mut std = u.max(0.0);
    let mut warning = limit_warning(names, &x, &sd, est.out_of_range, plain);
    if an.count > 1 && !exact {
        if an.step > 0.01 * std {
            return Err(unavailable(
                "the formula has a jump within 2 standard deviations of the nominal point",
            ));
        }
        if std > 0.0 {
            let total = std + an.step;
            let f = total / std;
            for gi in &mut grad {
                *gi *= f;
            }
            std = total;
        }
        if warning.is_none() {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: an.seam.unwrap_or(names[0]),
            });
        }
    }
    let gradient = grad.map(T::from_f64);
    Ok(Propagated {
        output: Uncertain {
            value: est.value,
            std_dev: T::from_f64(std),
            warning,
        },
        gradient,
    })
}

/// The body of a `_u` and a `_propagate` function.
macro_rules! uncertain_body {
    ($plain:ident, $n:literal, [$($arg:ident),+], $analysis:expr, $values:expr, $sds:expr, $corr:expr, $strict:expr) => {{
        let [$($arg),+] = *$values;
        let est = $plain($($arg),+)?;
        crate::uncertain::engine::<T, $n>(
            est,
            &[$(stringify!($arg)),+],
            $values,
            $sds,
            $corr,
            $strict,
            &|y: [f64; $n]| {
                let [$($arg),+] = y;
                $plain::<f64>($($arg),+)
            },
            &$analysis,
        )
    }};
}

/// Makes `$u` and `$prop` for the plain function `$plain` with the inputs `$arg` (their
/// names are the names in the warnings). `$analysis` is a closure from the nominal point and
/// the covariance matrix to an `Analysis`.
macro_rules! uncertain_fn {
    ($u:ident, $prop:ident, $plain:ident, $n:literal, [$($arg:ident),+], $analysis:expr) => {
        /// The same function for numbers with an uncertainty: one `Measured` for each input,
        /// in the order of the plain function. The value has the bits of the plain result.
        ///
        /// # Errors
        ///
        /// `UncertainError::Plain` with the error of the plain call, `BadStdDev`, or
        /// `Unavailable` at a jump or where an input with a `std_dev` has no finite slope.
        pub fn $u<T: Float>(
            $($arg: crate::uncertain::Measured<T>),+
        ) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
            let values = [$($arg.value()),+];
            let sds = [$($arg.std_dev()),+];
            let p: crate::uncertain::Propagated<T, $n> = $crate::uncertain::uncertain_body!(
                $plain, $n, [$($arg),+], $analysis, &values, &sds, None, false
            )?;
            Ok(p.output)
        }

        /// The lower-level form: arrays of values and standard deviations, an optional
        /// correlation matrix (symmetric, diagonal 1, positive semidefinite), and the full
        /// gradient of the output for each input, also of an exact input.
        ///
        /// # Errors
        ///
        /// As the `_u` form, and `BadCorrelation` for an invalid matrix. Here a non-finite
        /// slope for any input, also an exact one, makes the output unavailable.
        pub fn $prop<T: Float>(
            values: &[T; $n],
            std_devs: &[T; $n],
            correlation: Option<&[[T; $n]; $n]>,
        ) -> Result<crate::uncertain::Propagated<T, $n>, crate::uncertain::UncertainError> {
            $crate::uncertain::uncertain_body!(
                $plain, $n, [$($arg),+], $analysis, values, std_devs, correlation, true
            )
        }
    };
}

/// `uncertain_fn!` for a function whose derivatives come from running the plain code on
/// derivative numbers, with no seam.
macro_rules! uncertain_smooth {
    ($u:ident, $prop:ident, $plain:ident, $n:literal, [$($arg:ident),+]) => {
        $crate::uncertain::uncertain_fn!($u, $prop, $plain, $n, [$($arg),+],
            |x: &[f64; $n], _c: &[[f64; $n]; $n]| -> Result<crate::uncertain::Analysis<$n>, crate::error::Error> {
                let [$($arg),+] = crate::uncertain::seed(x);
                Ok(crate::uncertain::Analysis::single($plain($($arg),+)?.value.g))
            });
    };
}

pub(crate) use {uncertain_body, uncertain_fn, uncertain_smooth};

#[cfg(test)]
mod std_of_sum_tests {
    use super::std_of_sum;

    #[test]
    fn huge_slope_with_zero_deviation_gives_the_true_value() {
        // Given slopes [1e200, 1], deviations [0, 1] and no correlation, the std is 1.
        let g = [1e200, 1.0];
        let cov = [[0.0, 0.0], [0.0, 1.0]];
        assert!(libm::fabs(std_of_sum(&g, &cov) - 1.0) < 1e-12);
    }

    #[test]
    fn two_huge_slopes_with_negative_correlation_are_not_zero() {
        // Given slopes [1e200, 1e200], deviations [1, 1] and correlation -0.5, the std is 1e200.
        let g = [1e200, 1e200];
        let cov = [[1.0, -0.5], [-0.5, 1.0]];
        let s = std_of_sum(&g, &cov);
        assert!(libm::fabs(s / 1e200 - 1.0) < 1e-12, "got {s}");
    }

    #[test]
    fn ordinary_case_keeps_its_bits() {
        // An ordinary case: slopes [2, 3], deviations [1, 1], correlation 0.5 gives sqrt(4+9+6).
        let g = [2.0, 3.0];
        let cov = [[1.0, 0.5], [0.5, 1.0]];
        assert_eq!(std_of_sum(&g, &cov).to_bits(), libm::sqrt(19.0).to_bits());
    }
}
