//! Traits for using numbers as generic data types.

use std::fmt::Debug;
use std::iter::{Product, Sum};
use std::ops::{
    Add, AddAssign, BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Div, DivAssign,
    Mul, MulAssign, Neg, Not, Rem, RemAssign, Shl, ShlAssign, Shr, ShrAssign, Sub, SubAssign,
};

/// Trait implemented by the primitive number types, combining common supertraits.
pub trait Number:
    Copy
    + Debug
    + Default
    + PartialEq
    + PartialOrd
    + Add<Output = Self>
    + AddAssign
    + Div<Output = Self>
    + DivAssign
    + Mul<Output = Self>
    + MulAssign
    + Rem<Output = Self>
    + RemAssign
    + Sub<Output = Self>
    + SubAssign
    + Sum<Self>
    + for<'a> Sum<&'a Self>
    + Product<Self>
    + for<'a> Product<&'a Self>
{
    const ZERO: Self;
    const ONE: Self;
    const MIN: Self;
    const MAX: Self;

    #[must_use]
    fn abs(self) -> Self;
    #[must_use]
    fn rem_euclid(self, rhs: Self) -> Self;
    #[must_use]
    fn squared_diff(self, rhs: Self) -> Self;
}

/// Trait implemented by the primitive signed integer and floating point types.
pub trait Signed: Number + Neg<Output = Self> + From<i8> {
    const MINUS_ONE: Self;
}

/// Trait implemented by the primitive integer types.
pub trait Integer:
    Number
    + Not<Output = Self>
    + BitAnd<Output = Self>
    + BitAndAssign
    + BitOr<Output = Self>
    + BitOrAssign
    + BitXor<Output = Self>
    + BitXorAssign
    + Shl<Output = Self>
    + Shl<u32, Output = Self>
    + ShlAssign
    + ShlAssign<u32>
    + Shr<Output = Self>
    + Shr<u32, Output = Self>
    + ShrAssign
    + ShrAssign<u32>
    + TryInto<i128>
    + From<bool>
{
    type NonZero: Copy + TryFrom<Self> + Into<Self>;
    type Unsigned: UnsignedInteger<Signed = Self::Signed>;
    type Signed: SignedInteger<Unsigned = Self::Unsigned>;

    const BITS: u32;

    #[must_use]
    fn abs_diff(self, rhs: Self) -> Self::Unsigned;
    #[must_use]
    fn checked_add(self, rhs: Self) -> Option<Self>;
    #[must_use]
    fn checked_sub(self, rhs: Self) -> Option<Self>;
    #[must_use]
    fn checked_mul(self, rhs: Self) -> Option<Self>;
    #[must_use]
    fn count_ones(self) -> u32;
    #[must_use]
    fn isolate_lowest_one(self) -> Self;
    #[must_use]
    fn lowest_one(self) -> Option<u32>;
    #[must_use]
    fn trailing_ones(self) -> u32;
    #[must_use]
    fn trailing_zeros(self) -> u32;
    #[must_use]
    fn unsigned_abs(self) -> Self::Unsigned;
    #[must_use]
    fn saturating_sub_0(self, rhs: Self) -> Self::Unsigned;
}

/// Trait implemented by the primitive unsigned integer types.
pub trait UnsignedInteger:
    Integer<Unsigned = Self> + From<u8> + TryFrom<u128, Error: Debug>
{
    /// The maximum number of decimal digits which always fit in the type.
    const SAFE_DIGITS: usize;

    #[must_use]
    fn cast_signed(self) -> Self::Signed;

    #[must_use]
    fn is_power_of_two(self) -> bool;

    #[must_use]
    fn wrapping_add_signed(self, rhs: Self::Signed) -> Self;

    #[must_use]
    fn wrapping_sub(self, rhs: Self) -> Self;
}

/// Trait implemented by the primitive signed integer types.
pub trait SignedInteger: Integer<Signed = Self> + Signed {
    #[must_use]
    fn cast_unsigned(self) -> Self::Unsigned;
}

macro_rules! number_impl {
    (int => $($u:ident: $s:ident ),+) => {
        $(impl Number for $u {
            const ZERO: Self = 0;
            const ONE: Self = 1;
            const MIN: Self = Self::MIN;
            const MAX: Self = Self::MAX;

            #[inline]
            fn abs(self) -> Self {
                self // no-op for unsigned integers
            }

            #[inline]
            fn rem_euclid(self, rhs: Self) -> Self {
                self.rem_euclid(rhs)
            }

            #[inline]
            fn squared_diff(self, rhs: Self) -> Self {
                let diff = self.abs_diff(rhs);
                diff * diff
            }
        })+

        $(impl Integer for $u {
            type NonZero = std::num::NonZero<$u>;
            type Unsigned = $u;
            type Signed = $s;

            const BITS: u32 = $u::BITS;

            #[inline]
            fn abs_diff(self, rhs: Self) -> Self::Unsigned {
                self.abs_diff(rhs)
            }
            #[inline]
            fn checked_add(self, rhs: Self) -> Option<Self> {
                self.checked_add(rhs)
            }
            #[inline]
            fn checked_sub(self, rhs: Self) -> Option<Self> {
                self.checked_sub(rhs)
            }
            #[inline]
            fn checked_mul(self, rhs: Self) -> Option<Self> {
                self.checked_mul(rhs)
            }
            #[inline]
            fn count_ones(self) -> u32 {
                self.count_ones()
            }
            #[inline]
            fn isolate_lowest_one(self) -> Self {
                self.isolate_lowest_one()
            }
            #[inline]
            fn lowest_one(self) -> Option<u32> {
                self.lowest_one()
            }
            #[inline]
            fn trailing_ones(self) -> u32 {
                self.trailing_ones()
            }
            #[inline]
            fn trailing_zeros(self) -> u32 {
                self.trailing_zeros()
            }
            #[inline]
            fn unsigned_abs(self) -> Self::Unsigned {
                self // no-op for unsigned integers
            }
            #[inline]
            fn saturating_sub_0(self, rhs: Self) -> Self::Unsigned {
                self.saturating_sub(rhs)
            }
        })+

        $(impl UnsignedInteger for $u {
            const SAFE_DIGITS: usize = $u::MAX.ilog10() as usize;

            #[inline]
            fn cast_signed(self) -> Self::Signed {
                self.cast_signed()
            }

            #[inline]
            fn is_power_of_two(self) -> bool {
                self.is_power_of_two()
            }

            #[inline]
            fn wrapping_add_signed(self, rhs: Self::Signed) -> Self {
                self.wrapping_add_signed(rhs)
            }

            #[inline]
            fn wrapping_sub(self, rhs: Self) -> Self {
                self.wrapping_sub(rhs)
            }
        })+

        $(impl Number for $s {
            const ZERO: Self = 0;
            const ONE: Self = 1;
            const MIN: Self = Self::MIN;
            const MAX: Self = Self::MAX;

            #[inline]
            fn abs(self) -> Self {
                self.abs()
            }

            #[inline]
            fn rem_euclid(self, rhs: Self) -> Self {
                self.rem_euclid(rhs)
            }

            #[inline]
            fn squared_diff(self, rhs: Self) -> Self {
                let diff = self - rhs;
                diff * diff
            }
        })+

        $(impl Signed for $s {
            const MINUS_ONE: Self = -Self::ONE;
        })+

        $(impl Integer for $s {
            type NonZero = std::num::NonZero<$s>;
            type Unsigned = $u;
            type Signed = $s;

            const BITS: u32 = $s::BITS;

            #[inline]
            fn abs_diff(self, rhs: Self) -> Self::Unsigned {
                self.abs_diff(rhs)
            }
            #[inline]
            fn checked_add(self, rhs: Self) -> Option<Self> {
                self.checked_add(rhs)
            }
            #[inline]
            fn checked_sub(self, rhs: Self) -> Option<Self> {
                self.checked_sub(rhs)
            }
            #[inline]
            fn checked_mul(self, rhs: Self) -> Option<Self> {
                self.checked_mul(rhs)
            }
            #[inline]
            fn count_ones(self) -> u32 {
                self.count_ones()
            }
            #[inline]
            fn isolate_lowest_one(self) -> Self {
                self.isolate_lowest_one()
            }
            #[inline]
            fn lowest_one(self) -> Option<u32> {
                self.lowest_one()
            }
            #[inline]
            fn trailing_ones(self) -> u32 {
                self.trailing_ones()
            }
            #[inline]
            fn trailing_zeros(self) -> u32 {
                self.trailing_zeros()
            }
            #[inline]
            fn unsigned_abs(self) -> Self::Unsigned {
                self.unsigned_abs()
            }
            #[inline]
            #[expect(clippy::cast_sign_loss)]
            fn saturating_sub_0(self, rhs: Self) -> Self::Unsigned {
                // Equivalent to `self.saturating_sub(rhs).max(0) as $u`, but avoids overflow for
                // e.g. i32::MAX - i32::MIN
                let diff = (self as $u).wrapping_sub(rhs as $u);
                let mask = (0 as $u).wrapping_sub($u::from(self >= rhs));
                diff & mask
            }
        })+

        $(impl SignedInteger for $s {
            #[inline]
            fn cast_unsigned(self) -> Self::Unsigned {
                self.cast_unsigned()
            }
        })+
    };
    (float => $($t:ident),+) => {$(
        impl Number for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const MIN: Self = Self::NEG_INFINITY;
            const MAX: Self = Self::INFINITY;

            #[inline]
            fn abs(self) -> Self {
                self.abs()
            }

            #[inline]
            fn rem_euclid(self, rhs: Self) -> Self {
                self.rem_euclid(rhs)
            }

            #[inline]
            fn squared_diff(self, rhs: Self) -> Self {
                let diff = self - rhs;
                diff * diff
            }
        }

        impl Signed for $t {
            const MINUS_ONE: Self = -Self::ONE;
        }
    )+};
}
number_impl! {int => u8: i8, u16: i16, u32: i32, u64: i64, u128: i128, usize: isize}
number_impl! {float => f32, f64}

/// Checks if the provided unsigned integer `n` is a prime number.
///
/// # Examples
/// ```
/// # use utils::number::is_prime;
/// assert_eq!(is_prime(7901u32), true);
/// assert_eq!(is_prime(2147483647u32), true);
/// assert_eq!(is_prime(4294967291u32), true);
/// assert_eq!(is_prime(6u32), false);
/// assert_eq!(is_prime(123u32), false);
/// ```
#[inline]
#[must_use]
pub fn is_prime<T: UnsignedInteger>(n: T) -> bool {
    if n <= T::ONE {
        return false;
    }
    if n == T::from(2) || n == T::from(3) {
        return true;
    }
    if n % T::from(2) == T::ZERO || n % T::from(3) == T::ZERO {
        return false;
    }

    let mut i = T::from(5);
    while let Some(square) = i.checked_mul(i)
        && square <= n
    {
        if n % i == T::ZERO || n % (i + T::from(2)) == T::ZERO {
            return false;
        }

        if let Some(next) = i.checked_add(T::from(6)) {
            i = next;
        } else {
            break;
        }
    }

    true
}

/// Computes the sum of the divisors for unsigned integer `n`.
///
/// Returns `None` if the sum overflows.
///
/// # Examples
/// ```
/// # use utils::number::sum_of_divisors;
/// assert_eq!(sum_of_divisors(5u32), Some(6));
/// assert_eq!(sum_of_divisors(32u32), Some(63));
/// assert_eq!(sum_of_divisors(50u32), Some(93));
/// assert_eq!(sum_of_divisors(857_656_800u32), None);
/// assert_eq!(sum_of_divisors(857_656_800u64), Some(4_376_251_152));
/// ```
#[inline]
#[must_use]
pub fn sum_of_divisors<T: UnsignedInteger>(n: T) -> Option<T> {
    if n <= T::ONE {
        return Some(n);
    }

    let mut sum = T::ZERO;
    let mut d = T::ONE;
    while let Some(square) = d.checked_mul(d)
        && square <= n
    {
        if n % d == T::ZERO {
            sum = sum.checked_add(d)?;

            let q = n / d;
            if q != d {
                sum = sum.checked_add(q)?;
            }
        }

        d += T::ONE;
    }

    Some(sum)
}

/// Computes the greatest common divisor (GCD) using the Euclidean algorithm.
///
/// # Examples
/// ```
/// # use utils::number::gcd;
/// assert_eq!(gcd(252, 105), 21);
/// assert_eq!(gcd(-12, 8), -4);
/// ```
#[inline]
#[must_use]
pub fn gcd<T: Integer>(mut a: T, mut b: T) -> T {
    while b != T::ZERO {
        (a, b) = (b, a % b);
    }
    a
}

/// Computes the extended greatest common divisor.
///
/// Returns `(gcd, s, t)` such that `gcd = s * a + t * b`.
///
/// Unlike [`gcd`], this function is only defined for signed integers as the `s` and `t`
/// coefficients may be negative.
///
/// # Examples
/// ```
/// # use utils::number::egcd;
/// assert_eq!(egcd(252, 105), (21, -2, 5));
/// assert_eq!((252 * -2) + (105 * 5), 21);
/// ```
#[inline]
#[must_use]
pub fn egcd<T: SignedInteger>(mut a: T, mut b: T) -> (T, T, T) {
    let (mut x0, mut x1, mut y0, mut y1) = (T::ONE, T::ZERO, T::ZERO, T::ONE);

    while b != T::ZERO {
        let q = a / b;
        (a, b) = (b, a % b);
        (x0, x1) = (x1, x0 - q * x1);
        (y0, y1) = (y1, y0 - q * y1);
    }

    (a, x0, y0)
}

/// Computes the lowest common multiple (LCM).
///
/// # Examples
/// ```
/// # use utils::number::lcm;
/// assert_eq!(lcm(6, 4), 12);
/// assert_eq!(lcm(21, 6), 42);
/// ```
#[inline]
#[must_use]
pub fn lcm<T: Integer>(a: T, b: T) -> T {
    if a == T::ZERO || b == T::ZERO {
        return T::ZERO;
    }

    (a / gcd(a, b)).abs() * b.abs()
}

/// Computes the modular inverse of `a` modulo `b` if it exists.
///
/// # Examples
/// ```
/// # use utils::number::mod_inverse;
/// assert_eq!(mod_inverse(3, 5), Some(2));
/// assert_eq!((3 * 2) % 5, 1);
///
/// assert_eq!(mod_inverse(10, 23), Some(7));
/// assert_eq!((10 * 7) % 23, 1);
///
/// assert_eq!(mod_inverse(2, 8), None);
/// ```
#[inline]
#[must_use]
pub fn mod_inverse<T: SignedInteger>(a: T, b: T) -> Option<T> {
    let (gcd, x, _) = egcd(a, b);
    if gcd == T::ONE {
        Some(x.rem_euclid(b))
    } else {
        None
    }
}

/// Solves a system of simultaneous congruences using the Chinese Remainder Theorem.
///
/// This function finds the smallest non-negative integer `x` where `x % modulus = residue` for each
/// provided (residue, modulus) pair.
///
/// # Examples
/// ```
/// # use utils::number::chinese_remainder;
/// assert_eq!(chinese_remainder([1, 2, 3], [5, 7, 11]), Some(366));
/// assert_eq!(366 % 5, 1);
/// assert_eq!(366 % 7, 2);
/// assert_eq!(366 % 11, 3);
/// ```
#[inline]
#[must_use]
pub fn chinese_remainder<T: SignedInteger>(
    residues: impl IntoIterator<Item = T>,
    moduli: impl IntoIterator<Item = T, IntoIter: Clone>,
) -> Option<T> {
    let moduli = moduli.into_iter();
    let product = moduli.clone().product();

    let mut sum = T::ZERO;
    for (residue, modulus) in residues.into_iter().zip(moduli) {
        let p = product / modulus;
        sum += residue * mod_inverse(p, modulus)? * p;
    }

    Some(sum.rem_euclid(product))
}

/// Calculates `base.pow(exponent) % modulus`.
///
/// # Examples
/// ```
/// # use utils::number::mod_pow;
/// assert_eq!(mod_pow::<u64>(2, 10, 1000), 24);
/// assert_eq!(mod_pow::<u64>(65, 100000, 2147483647), 1085966926);
/// ```
#[inline]
#[must_use]
pub fn mod_pow<T: UnsignedInteger>(base: T, exponent: T, modulus: T) -> T {
    let mut result = T::ONE;
    let mut base = base % modulus;
    let mut exponent = exponent;

    while exponent > T::ZERO {
        if exponent % T::from(2) == T::ONE {
            result = (result * base) % modulus;
        }
        exponent >>= 1;
        base = (base * base) % modulus;
    }

    result
}
