//! Bit manipulation helpers.

use crate::number::UnsignedInteger;

/// Iterator which yields all the set or unset bits in a provided number.
pub struct BitIterator<T: UnsignedInteger> {
    n: T,
}

impl<T: UnsignedInteger> BitIterator<T> {
    /// Returns an iterator that yields the positions and values of all the set bits in the provided
    /// number.
    ///
    /// # Examples
    /// ```
    /// # use utils::bit::BitIterator;
    /// assert_eq!(
    ///     BitIterator::ones(0b1001_1101u8).collect::<Vec<(u32, u8)>>(),
    ///     vec![
    ///         (0, 1),
    ///         (2, 4),
    ///         (3, 8),
    ///         (4, 16),
    ///         (7, 128),
    ///     ],
    /// );
    /// ```
    pub fn ones(n: T) -> Self {
        BitIterator { n }
    }

    /// Returns an iterator that yields the positions and values of all the unset bits in the
    /// provided number.
    ///
    /// # Examples
    /// ```
    /// # use utils::bit::BitIterator;
    /// assert_eq!(
    ///     BitIterator::zeroes(0b1001_1101u8).collect::<Vec<(u32, u8)>>(),
    ///     vec![
    ///         (1, 2),
    ///         (5, 32),
    ///         (6, 64),
    ///     ],
    /// );
    /// ```
    pub fn zeroes(n: T) -> Self {
        BitIterator { n: !n }
    }
}

impl<T: UnsignedInteger> Iterator for BitIterator<T> {
    type Item = (u32, T);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let position = self.n.lowest_one()?;
        let value = self.n.isolate_lowest_one();
        self.n ^= value;
        Some((position, value))
    }
}

/// Computes the population count for each bit position across 4 input masks.
///
/// Returns three masks `[bit0, bit1, bit2]` that encode, per bit position, the 3-bit count
/// of how many of the 4 inputs have that bit set.
///
/// For example, if a given bit is set in 3 inputs, then that bit would be set in `bit0` and `bit1`.
/// If a given bit is set in all 4 inputs, then that bit would only be set in `bit2`.
///
/// # Examples
/// ```
/// # use utils::bit::bitwise_count4;
/// let [bit0, bit1, bit2] = bitwise_count4::<u8>(&[
///     0b10000,
///     0b11000,
///     0b11100,
///     0b11110,
/// ]);
/// assert_eq!(bit0, 0b01010);
/// assert_eq!(bit1, 0b01100);
/// assert_eq!(bit2, 0b10000);
/// ```
#[inline]
#[must_use]
pub fn bitwise_count4<T: UnsignedInteger>(m: &[T; 4]) -> [T; 3] {
    let (sum, carry1) = carry_save_adder(m[0], m[1], m[2]);
    let (bit0, carry2) = carry_save_adder(sum, m[3], T::ZERO);
    let (bit1, bit2) = carry_save_adder(carry1, carry2, T::ZERO);
    [bit0, bit1, bit2]
}

/// Computes the population count for each bit position across 8 input masks.
///
/// Returns four masks `[bit0, bit1, bit2, bit3]` that encode, per bit position, the 4-bit count
/// of how many of the 8 inputs have that bit set.
///
/// For example, if a given bit is set in 5 inputs, then that bit would be set in `bit0` and `bit2`.
/// If a given bit is set in all 8 inputs, then that bit would only be set in `bit3`.
///
/// # Examples
/// ```
/// # use utils::bit::bitwise_count8;
/// let [bit0, bit1, bit2, bit3] = bitwise_count8::<u16>(&[
///                  0b100000000,
///                  0b110000000,
///                  0b111000000,
///                  0b111100000,
///                  0b111110000,
///                  0b111111000,
///                  0b111111100,
///                  0b111111110,
/// ]);
/// assert_eq!(bit0, 0b010101010);
/// assert_eq!(bit1, 0b011001100);
/// assert_eq!(bit2, 0b011110000);
/// assert_eq!(bit3, 0b100000000);
/// ```
///
/// ```
/// # use utils::bit::bitwise_count8;
/// let [bit0, bit1, bit2, bit3] = bitwise_count8::<u64>(&[
///                  0b00111000_01001000_10000111_11111111_10111000_11100010_00110010_01010011,
///                  0b01110000_00100111_01011101_11011000_10001100_00011000_10100101_00110010,
///                  0b00000101_11010011_10110011_10000000_00000000_11110110_00000101_11111010,
///                  0b01101001_01001100_00111001_01101100_00110111_00101011_00010101_10011101,
///                  0b00011100_11101111_00111111_01101011_00011101_01011110_11101101_10101101,
///                  0b10111100_11101111_00001001_10100100_01010110_10101011_01011000_11111100,
///                  0b11110110_00010001_11101111_00101101_01110111_10000011_11110110_10101011,
///                  0b01110001_01100010_01111101_01001000_01011001_10110100_11100110_11100000,
/// ]);
/// assert_eq!(bit0, 0b00000011_10000011_11110100_01100001_01100110_11100101_00100010_00011100);
/// assert_eq!(bit1, 0b10110001_11010000_11001000_00011011_11110010_01000111_00001110_10100100);
/// assert_eq!(bit2, 0b01111100_01101111_00111110_11101100_00011101_10111010_11110101_11111011);
/// assert_eq!(bit3, 0b00000000_00000000_00000001_00000000_00000000_00000000_00000000_00000000);
/// ```
#[inline]
#[must_use]
pub fn bitwise_count8<T: UnsignedInteger>(m: &[T; 8]) -> [T; 4] {
    let (s1, c1) = carry_save_adder(m[0], m[1], m[2]);
    let (s2, c2) = carry_save_adder(m[3], m[4], m[5]);
    let (s3, c3) = carry_save_adder(m[6], m[7], T::ZERO);
    let (s4, c4) = carry_save_adder(c1, c2, c3);
    let (bit0, c5) = carry_save_adder(s1, s2, s3);
    let (bit1, c6) = carry_save_adder(s4, c5, T::ZERO);
    let (bit2, bit3) = carry_save_adder(c4, c6, T::ZERO);
    [bit0, bit1, bit2, bit3]
}

/// Computes the population count for each bit position across 3 input masks.
///
/// Returns two masks `(bit0, bit1)` that encode, per bit position, the 2-bit count of how many of
/// the 3 inputs have that bit set.
///
/// For example, if a given bit is set in all 3 inputs, then that bit would be set in both `bit0`
/// and `bit1`.
///
/// # Examples
/// ```
/// # use utils::bit::carry_save_adder;
/// let (bit0, bit1) = carry_save_adder::<u8>(
///     0b1000,
///     0b1100,
///     0b1110,
/// );
/// assert_eq!(bit0, 0b1010);
/// assert_eq!(bit1, 0b1100);
/// ```
#[inline]
#[must_use]
pub fn carry_save_adder<T: UnsignedInteger>(a: T, b: T, c: T) -> (T, T) {
    let sum_ab = a ^ b;
    let carry_ab = a & b;
    let sum_abc = sum_ab ^ c;
    let carry_abc = carry_ab | (sum_ab & c);
    (sum_abc, carry_abc)
}

/// Finds the unique bit for each non-zero mask.
///
/// Repeatedly assigns each mask with one remaining bit to that bit. The provided function is called
/// with each assigned mask's index and bit position. The masks array is overwritten in place.
///
/// Returns the number of assigned bits, or [`None`] if no unique assignment exists.
///
/// # Examples
/// ```
/// # use utils::bit::assign_unique;
/// let mut assigned = [None; 4];
/// let count = assign_unique::<u8>(&mut [0b011, 0b001, 0b111, 0b000], |i, bit| {
///     assigned[i] = Some(bit);
/// });
/// assert_eq!(count, Some(3));
/// assert_eq!(assigned, [Some(1), Some(0), Some(2), None]);
///
/// assert_eq!(assign_unique::<u8>(&mut [0b011, 0b011], |_, _| {}), None);
/// assert_eq!(assign_unique::<u8>(&mut [0b001, 0b001, 0b010], |_, _| {}), None);
/// ```
#[inline]
pub fn assign_unique<T: UnsignedInteger>(
    masks: &mut [T],
    mut f: impl FnMut(usize, u32),
) -> Option<usize> {
    let mut assigned = T::ZERO;

    loop {
        let previous = assigned;
        let mut done = true;

        for (index, mask) in masks.iter_mut().enumerate() {
            if *mask == T::ZERO {
                continue;
            }

            let remaining = *mask & !assigned;
            if remaining.is_power_of_two() {
                assigned |= remaining;
                *mask = T::ZERO;
                f(index, remaining.trailing_zeros());
            } else {
                done = false;
            }
        }

        if done {
            return Some(assigned.count_ones() as usize);
        }
        if assigned == previous {
            return None;
        }
    }
}

/// Packs a string made of two different bytes into a bitmask.
///
/// Bytes in the input matching the first provided byte are mapped to 0 bits, and bytes matching the
/// second provided byte are mapped to 1 bits. The input must not contain any other bytes.
///
/// The first input byte is put in the least significant bit of the first output byte.
///
/// # Panics
///
/// This function panics if the string is longer than 8 * N.
///
/// # Examples
/// ```
/// # use utils::bit::pack_bitmask;
/// assert_eq!(pack_bitmask::<2>(b"#.###.....#", b".#"), [0b0001_1101, 0b100]);
/// assert_eq!(u32::from_le_bytes(pack_bitmask(b"#.##", b".#")), 0b1101);
/// ```
#[inline]
#[must_use]
pub fn pack_bitmask<const N: usize>(bytes: &[u8], &[zero, one]: &[u8; 2]) -> [u8; N] {
    assert!(bytes.len() <= 8 * N, "expected at most {} bytes", 8 * N);
    debug_assert!(bytes.iter().all(|&b| b == zero || b == one));

    let mut bitmask = [0; N];
    let (chunks, rest) = bytes.as_chunks::<8>();
    for (bits, chunk) in bitmask.iter_mut().zip(chunks) {
        (*bits, _) = pack_chunk(*chunk, zero, one);
    }
    if let Some(bits) = bitmask.get_mut(chunks.len()) {
        let shift = (zero ^ one).trailing_zeros();
        *bits = rest
            .iter()
            .rfold(0, |bits, &b| (bits << 1) | (((b ^ zero) >> shift) & 1));
    }
    bitmask
}

#[inline]
pub(crate) fn pack_chunk(chunk: [u8; 8], zero: u8, one: u8) -> (u8, bool) {
    const LOW_BITS: u64 = 0x0101_0101_0101_0101;
    let xor = zero ^ one;

    // XORing with `zero` turns valid bytes into either 0 or `zero ^ one`
    let difference = u64::from_le_bytes(chunk) ^ (u64::from(zero) * LOW_BITS);
    let ones = (difference >> xor.trailing_zeros()) & LOW_BITS;

    // Multiply the low bits of each byte into a single u8
    let bits = (ones.wrapping_mul(0x0102_0408_1020_4080) >> 56) as u8;
    (bits, difference == ones * u64::from(xor))
}
