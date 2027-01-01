//! Scaled modified Bessel functions, derived from their differential equation.
//!
//! No source text read and no fitted coefficients. Substitution of
//! `I_n(x)=sum c_j x^(2j+n)` into `x²y''+xy'-(x²+n²)y=0`
//! gives `c_j/c_(j-1)=1/(4j(j+n))`, with `c_0=1` or 1/2.
//! For large x, substitute `y=exp(±x) x^(-1/2) sum a_j/x^j`:
//! `a_j/a_(j-1)=(4n²-(2j-1)²)/(8j)`, with alternating signs for I.
//! The normalization follows from the Gaussian integral: sqrt(pi/2)
//! for K and 1/sqrt(2pi) for I. At x>=32, terms reach roundoff well
//! before the least term; the omitted opposite exponential is <exp(-64).
//!
//! To avoid cancellation in a small-x K series, continue the scaled K0
//! backwards from 32 by convergent Taylor series. For F=exp(x)K0,
//! `x F''+(1-2x)F'-F=0`. In z=(x-x0)/x0 the recurrence is
//! `a_(j+2)=[x0(2j+1)a_j-(j+1)(j+1-2x0)a_(j+1)]/((j+2)(j+1))`.
//! Set a0=F, a1=x0(F-exp(x0)K1); then exp(x)K1=F-F_z/x.
//! Steps |z|<=1/8 lie strictly inside the convergence disk |z|<1.
//! Backwards continuation damps the unwanted exp(2x) solution.
//! All computations use f64, including calls serving f32 fin inputs.

fn asymptotic(x: f64, order: f64, growing: bool) -> f64 {
    let mut term = 1.0;
    let mut sum = 1.0;
    for j in 1..=128 {
        let j = f64::from(j);
        let odd = 2.0 * j - 1.0;
        let sign = if growing { -1.0 } else { 1.0 };
        let next = term * (sign * (4.0 * order * order - odd * odd) / (8.0 * j)) / x;
        if next.abs() > term.abs() {
            break;
        }
        term = next;
        sum += term;
        if term.abs() <= f64::EPSILON * sum.abs() / 4.0 {
            break;
        }
    }
    let root = libm::sqrt(x);
    if growing {
        (sum / libm::sqrt(2.0 * core::f64::consts::PI)) / root
    } else {
        (sum * libm::sqrt(core::f64::consts::PI / 2.0)) / root
    }
}

fn i_series(x: f64, order: u32) -> f64 {
    let mut term = if order == 0 { 1.0 } else { x / 2.0 };
    let mut sum = term;
    for j in 1..=256 {
        let divisor = f64::from(j) * f64::from(j + order);
        term *= (x / 2.0) * (x / 2.0) / divisor;
        sum += term;
        if term <= f64::EPSILON * sum / 4.0 {
            break;
        }
    }
    sum * libm::exp(-x)
}

fn k_continue(target: f64) -> (f64, f64) {
    let mut x = 32.0;
    let mut f = asymptotic(x, 0.0, false);
    let mut k1 = asymptotic(x, 1.0, false);
    // Below this anchor the O(x^2 log x) correction is below roundoff.
    // K0 changes by -log(x), while K1 tends to 1/x. Continuing thousands
    // of Taylor steps instead accumulates error at tiny normal arguments.
    let destination = target.max(1.0 / 100_000_000.0);
    while x > destination {
        let candidate = (x * (7.0 / 8.0)).max(destination);
        // Subnormal rounding must not leave the continuation at the same x.
        let next = if candidate < x {
            candidate
        } else {
            destination
        };
        let z = (next - x) / x;
        let mut previous = f;
        let mut current = x * (f - k1);
        let mut value = previous + current * z;
        let mut derivative = current;
        let mut power = z;
        for j in 0..80 {
            let j = f64::from(j);
            let coefficient = (x * (2.0 * j + 1.0) * previous
                - (j + 1.0) * (j + 1.0 - 2.0 * x) * current)
                / ((j + 2.0) * (j + 1.0));
            derivative += (j + 2.0) * coefficient * power;
            power *= z;
            value += coefficient * power;
            previous = current;
            current = coefficient;
        }
        f = value;
        // The derivative is with respect to z based on the old x.
        k1 = f - derivative / x;
        x = next;
    }
    if target < destination {
        let scale = libm::exp(target);
        let k0 = f * libm::exp(-destination) + libm::log(destination) - libm::log(target);
        (scale * k0, scale / target)
    } else {
        (f, k1)
    }
}

/// Returns (exp(-x)I0, exp(-x)I1, exp(x)K0, exp(x)K1), for finite x>0.
pub(crate) fn scaled(x: f64) -> (f64, f64, f64, f64) {
    if x >= 32.0 {
        (
            asymptotic(x, 0.0, true),
            asymptotic(x, 1.0, true),
            asymptotic(x, 0.0, false),
            asymptotic(x, 1.0, false),
        )
    } else {
        let (k0, k1) = k_continue(x);
        (i_series(x, 0), i_series(x, 1), k0, k1)
    }
}
