//! Numbers with an uncertainty: a value and a standard deviation (`std_dev`).
//!
//! A caller who does not want uncertainty does not use this module. Each `_u` function takes
//! one [`Measured`] for each real input of its plain function, in the same order, and
//! returns an [`Uncertain`] result. The value has the same bits as the plain result. The
//! `std_dev` follows from the exact partial derivatives g of the function (forward-mode
//! differentiation of the same code, never finite differences):
//! `variance = sum over i, j of g[i] g[j] u[i] u[j] r[i][j]`, with `u` the standard deviations
//! and `r` the correlation matrix (the identity when none is given).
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

/// A measured number: a value and its standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number. The value is not checked here: the function that receives it checks
    /// its range, as the plain call does.
    ///
    /// # Usage
    ///
    /// Give the value and its standard deviation in the unit of the value.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ht_conv::Measured;
    /// let x = Measured::new(5000.0_f64, 100.0).unwrap();
    /// assert_eq!(x.std_dev(), 100.0);
    /// assert!(Measured::new(1.0_f64, -1.0).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`exact`](Measured::exact): a number with `std_dev` 0.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number: `std_dev` is 0.
    ///
    /// # Usage
    ///
    /// Use for an input that has no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ht_conv::Measured;
    /// assert_eq!(Measured::exact(0.7_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`new`](Measured::new): a number with a standard deviation.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// Reads the nominal value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ht_conv::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`std_dev`](Measured::std_dev): the standard deviation.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Reads the standard deviation, in the unit of the value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ht_conv::Measured;
    /// assert_eq!(Measured::new(1.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    ///
    /// - [`value`](Measured::value): the nominal value.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value +/- 2 standard deviations leaves the range, or is near a corner.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}

/// A result with an uncertainty.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value, with the bits of the plain result.
    pub value: T,
    /// The standard deviation of the value.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no valid uncertainty, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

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

fn quad<const N: usize>(g: &[f64; N], cov: &[[f64; N]; N]) -> f64 {
    let mut s = 0.0;
    for i in 0..N {
        for j in 0..N {
            if cov[i][j] != 0.0 {
                s += g[i] * g[j] * cov[i][j];
            }
        }
    }
    libm::sqrt(s.max(0.0))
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
    let mut best = 0;
    let mut u = -1.0;
    for (k, g) in an.grads.iter().enumerate().take(an.count) {
        for i in 0..N {
            if !g[i].is_finite() && (strict || sd[i] > 0.0) {
                return Err(unavailable(slope_reason(names[i])));
            }
        }
        let s = if exact { 0.0 } else { quad(g, &cov) };
        if s > u {
            u = s;
            best = k;
        }
    }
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
