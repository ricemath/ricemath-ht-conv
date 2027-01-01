//! The float trait of the crate: the operations that the correlations need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
    impl<const N: usize> Sealed for crate::uncertain::Dual<N> {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// ```compile_fail
/// use ricemath_ht_conv::Float;
/// #[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
/// struct Outside(f64);
/// impl Float for Outside {}
/// ```
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The real cube root (libm).
    #[must_use]
    fn cbrt(self) -> Self;
    /// `self` raised to the power `p` (libm `pow`).
    #[must_use]
    fn powf(self, p: Self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

/// The `f32` nearest to `v`, ties to even, computed on the bits.
///
/// A value too large for `f32` gives an infinity. A NaN stays a quiet NaN with the same
/// sign and the upper payload bits.
#[inline]
fn narrow(v: f64) -> f32 {
    const INFINITY: u32 = 0x7f80_0000;
    const QUIET_NAN: u32 = 0x7fc0_0000;

    let bits = v.to_bits();
    let sign = u32::from(v.is_sign_negative()) << 31;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & ((1 << 52) - 1);
    if exponent == 0x7ff {
        // 23 bits remain after the shift, so the conversion cannot fail.
        let magnitude = match u32::try_from(fraction >> 29) {
            Ok(payload) if fraction != 0 => QUIET_NAN | payload,
            _ => INFINITY,
        };
        return f32::from_bits(sign | magnitude);
    }
    // 897 is the `f64` exponent field of the smallest normal `f32`. Below it the result is
    // subnormal and more bits drop out. With a shift of 63 every value rounds to zero.
    let shift = 926_u64.saturating_sub(exponent).clamp(29, 63);
    let significand = fraction | (1 << 52);
    let kept = significand >> shift;
    let dropped = significand & ((1 << shift) - 1);
    let half = 1 << (shift - 1);
    let round_up = dropped > half || (dropped == half && kept & 1 == 1);
    // `kept` holds the hidden bit, which adds 1 to the exponent field. A carry from the
    // rounding moves into the exponent field in the same way.
    let magnitude = (exponent.saturating_sub(897) << 23) + kept + u64::from(round_up);
    let magnitude = u32::try_from(magnitude).map_or(INFINITY, |m| m.min(INFINITY));
    f32::from_bits(sign | magnitude)
}

impl Float for f32 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const HALF: Self = 0.5;
    const NAN: Self = Self::NAN;
    const EPSILON: Self = Self::EPSILON;
    const MAX: Self = Self::MAX;
    const MIN_POSITIVE: Self = Self::MIN_POSITIVE;
    const MANTISSA_DIGITS: u32 = Self::MANTISSA_DIGITS;

    #[inline]
    fn from_f64(v: f64) -> Self {
        narrow(v)
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    #[inline]
    fn abs(self) -> Self {
        libm::fabsf(self)
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrtf(self)
    }
    #[inline]
    fn cbrt(self) -> Self {
        libm::cbrtf(self)
    }
    #[inline]
    fn powf(self, p: Self) -> Self {
        libm::powf(self, p)
    }
    #[inline]
    fn exp(self) -> Self {
        libm::expf(self)
    }
    #[inline]
    fn exp_m1(self) -> Self {
        libm::expm1f(self)
    }
    #[inline]
    fn ln(self) -> Self {
        libm::logf(self)
    }
    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1pf(self)
    }
    #[inline]
    fn is_nan(self) -> bool {
        Self::is_nan(self)
    }
    #[inline]
    fn is_finite(self) -> bool {
        Self::is_finite(self)
    }
}

impl Float for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const HALF: Self = 0.5;
    const NAN: Self = Self::NAN;
    const EPSILON: Self = Self::EPSILON;
    const MAX: Self = Self::MAX;
    const MIN_POSITIVE: Self = Self::MIN_POSITIVE;
    const MANTISSA_DIGITS: u32 = Self::MANTISSA_DIGITS;

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
    #[inline]
    fn abs(self) -> Self {
        libm::fabs(self)
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrt(self)
    }
    #[inline]
    fn cbrt(self) -> Self {
        libm::cbrt(self)
    }
    #[inline]
    fn powf(self, p: Self) -> Self {
        libm::pow(self, p)
    }
    #[inline]
    fn exp(self) -> Self {
        libm::exp(self)
    }
    #[inline]
    fn exp_m1(self) -> Self {
        libm::expm1(self)
    }
    #[inline]
    fn ln(self) -> Self {
        libm::log(self)
    }
    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1p(self)
    }
    #[inline]
    fn is_nan(self) -> bool {
        Self::is_nan(self)
    }
    #[inline]
    fn is_finite(self) -> bool {
        Self::is_finite(self)
    }
}

#[cfg(test)]
mod tests {
    use super::Float;

    fn narrow_bits(v: f64) -> u32 {
        <f32 as Float>::from_f64(v).to_bits()
    }

    /// Given two adjacent `f32` values, when `f64` values at and around their midpoint are
    /// converted, then each gives the nearer one, and the midpoint gives the even one.
    #[test]
    fn from_f64_rounds_to_nearest_ties_to_even() {
        const MAX_BITS: u32 = 0x7f7f_ffff;
        let edges = [0, 1, 0x007f_fffe, 0x007f_ffff, 0x0080_0000, MAX_BITS - 1];
        for low in (0..MAX_BITS).step_by(65_521).chain(edges) {
            let high = low + 1;
            let below = f64::from(f32::from_bits(low));
            let above = f64::from(f32::from_bits(high));
            let middle = f64::midpoint(below, above);
            let even = if low % 2 == 0 { low } else { high };
            for (value, expected) in [
                (below, low),
                (f64::from_bits(middle.to_bits() - 1), low),
                (middle, even),
                (f64::from_bits(middle.to_bits() + 1), high),
                (above, high),
            ] {
                assert_eq!(narrow_bits(value), expected, "{value:e}");
                assert_eq!(narrow_bits(-value), expected | 0x8000_0000, "-{value:e}");
            }
        }
    }

    /// Given values outside the finite range of `f32`, when they are converted, then they
    /// give infinity, zero or a quiet NaN with the sign kept.
    #[test]
    fn from_f64_handles_overflow_underflow_and_nan() {
        let infinity = f32::INFINITY.to_bits();
        let max = f64::from(f32::MAX);
        // Half of the last step of `f32::MAX` above it: the tie goes to infinity.
        let step = max - f64::from(f32::from_bits(f32::MAX.to_bits() - 1));
        let limit = max + step / 2.0;
        assert_eq!(
            narrow_bits(f64::from_bits(limit.to_bits() - 1)),
            f32::MAX.to_bits()
        );
        for huge in [limit, f64::MAX, f64::INFINITY] {
            assert_eq!(narrow_bits(huge), infinity);
            assert_eq!(narrow_bits(-huge), f32::NEG_INFINITY.to_bits());
        }
        for tiny in [0.0, f64::from_bits(1), f64::MIN_POSITIVE] {
            assert_eq!(narrow_bits(tiny), 0);
            assert_eq!(narrow_bits(-tiny), 0x8000_0000);
        }
        let nan = f64::from_bits(0xfff0_0000_2000_0000);
        assert_eq!(narrow_bits(nan), 0xffc0_0001);
    }

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::sqrt(9.0_f32), 3.0);
        assert_eq!(Float::cbrt(27.0_f64), 3.0);
        assert_eq!(Float::cbrt(-8.0_f32), -2.0);
        assert_eq!(Float::powf(2.0_f64, 10.0), 1024.0);
        assert_eq!(Float::powf(4.0_f32, 0.5), 2.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::exp_m1(0.0_f64), 0.0);
        assert_eq!(Float::ln_1p(0.0_f32), 0.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(<f64 as Float>::from_f64(0.1), 0.1_f64);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(<f64 as Float>::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert!(Float::is_finite(1.0_f64));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            (<f32 as Float>::ONE - <f32 as Float>::ZERO).to_bits(),
            1.0_f32.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
    }
}
