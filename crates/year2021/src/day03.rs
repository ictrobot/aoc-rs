use utils::prelude::*;

/// Finding the most common bits in a list of numbers.
///
/// Using prefix counts allows part 2 to find the numbers using one lookup per bit.
#[derive(Clone, Debug)]
pub struct Day03 {
    prefix_counts: Vec<u32>,
    width: u32,
}

impl Day03 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        // Parses lines in the reverse bit order to binary numbers
        let number = parser::bitmask::<u16>(b"01");
        let ((_, width), _) = number.parse_first(input)?;

        let mut prefix_counts = vec![0u32; 1 << width];
        for item in number.with_consumed().with_eol().parse_iterator(input) {
            let ((bits, len), line) = item?;
            if len != width {
                return Err(InputError::new(
                    input,
                    line,
                    "expected numbers to be the same length",
                ));
            }
            prefix_counts[usize::from(bits)] += 1;
        }

        for bit in (0..width).rev().map(|i| 1 << i) {
            // Using prefix + bit instead of prefix | bit allows the loop to be vectorized
            for prefix in 0..bit {
                prefix_counts[prefix] += prefix_counts[prefix + bit];
            }
        }

        Ok(Self {
            prefix_counts,
            width,
        })
    }

    #[must_use]
    pub fn part1(&self) -> u32 {
        let half = self.prefix_counts[0] / 2;

        let mut gamma = 0;
        for bit in (0..self.width).map(|i| 1 << i) {
            let ones = self.prefix_counts[bit..bit * 2].iter().sum::<u32>();
            gamma = (gamma << 1) | u32::from(ones > half);
        }

        let epsilon = !gamma & ((1 << self.width) - 1);
        gamma * epsilon
    }

    #[must_use]
    pub fn part2(&self) -> u32 {
        let oxygen = self.rating(|zeroes, ones| zeroes <= ones);
        let co2 = self.rating(|zeroes, ones| zeroes > ones);
        oxygen * co2
    }

    fn rating(&self, f: impl Fn(u32, u32) -> bool) -> u32 {
        let (mut prefix, mut remaining) = (0, self.prefix_counts[0]);
        for bit in (0..self.width).map(|i| 1 << i) {
            let ones = self.prefix_counts[prefix + bit];
            let zeroes = remaining - ones;
            let one = ones != 0 && (zeroes == 0 || f(zeroes, ones));

            if one {
                remaining = ones;
                prefix += bit;
            } else {
                remaining = zeroes;
            }
        }

        (prefix.reverse_bits() >> (usize::BITS - self.width)) as u32
    }
}

examples!(Day03 -> (u32, u32) [
    {file: "day03_example0.txt", part1: 198, part2: 230},
]);
