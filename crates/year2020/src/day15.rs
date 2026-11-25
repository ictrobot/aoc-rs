use utils::hash::FastMap;
use utils::prelude::*;

/// Generating a sequence from previous occurrences.
#[derive(Clone, Debug)]
pub struct Day15 {
    starting: Vec<u32>,
}

#[derive(Clone, Debug, Default)]
#[repr(align(64))]
struct Bucket {
    entries: [u32; BUCKET_CAPACITY],
}

const DENSE_THRESHOLD: u32 = 65_536;
const SPARSE_THRESHOLD: u32 = 1_048_576;
const BUCKET_BITS: u32 = 18;
const BUCKET_CAPACITY: usize = 16;
const TURN_BITS: u32 = 25;
const TURN_MASK: u32 = (1 << TURN_BITS) - 1;

impl Day15 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        Ok(Self {
            starting: parser::digits_range!(0..=2019)
                .repeat(b',', 1)
                .parse_complete(input)?,
        })
    }

    #[must_use]
    pub fn part1(&self) -> u32 {
        self.number_at::<2020>()
    }

    #[must_use]
    pub fn part2(&self) -> u32 {
        self.number_at::<30_000_000>()
    }

    #[inline]
    fn number_at<const TARGET: u32>(&self) -> u32 {
        if TARGET as usize <= self.starting.len() {
            return self.starting[TARGET as usize - 1];
        }

        let sparse_buckets = if TARGET > SPARSE_THRESHOLD {
            1 << BUCKET_BITS
        } else {
            0
        };
        let mut sparse = vec![Bucket::default(); sparse_buckets];
        let mut sparse_lengths = vec![0u8; sparse_buckets];
        let mut sparse_overflow = FastMap::new();

        let mut dense = vec![0u32; TARGET.min(SPARSE_THRESHOLD) as usize];
        let mut seen = vec![0u64; TARGET.div_ceil(64) as usize];

        for (turn, &number) in self.starting[..self.starting.len() - 1].iter().enumerate() {
            dense[number as usize] = turn as u32 + 1;
        }

        let mut number = *self.starting.last().unwrap();
        let mut turn = self.starting.len() as u32;
        let mut last_zero = self
            .starting
            .iter()
            .rposition(|&n| n == 0)
            .map_or(0, |i| i as u32 + 1);

        while turn < TARGET {
            let seen_index = number as usize / 64;
            let seen_bit = 1 << (number % 64);

            // Using Option lets the previously seen branches jump to `number = turn - previous`
            // without checking for zero again
            let previous = if number < DENSE_THRESHOLD {
                let previous = std::mem::replace(&mut dense[number as usize], turn);
                (previous != 0).then_some(previous)
            } else if number < SPARSE_THRESHOLD {
                // Track seen numbers in a bitset to reduce random timestamp reads
                if seen[seen_index] & seen_bit == 0 {
                    seen[seen_index] |= seen_bit;
                    dense[number as usize] = turn;
                    None
                } else {
                    Some(std::mem::replace(&mut dense[number as usize], turn))
                }
            } else {
                // Store rarely repeated numbers sparsely to shrink the timestamp array
                let bucket = (number % (1 << BUCKET_BITS)) as usize;
                let high_bits = number >> BUCKET_BITS;
                let packed = (high_bits << TURN_BITS) | turn;

                if seen[seen_index] & seen_bit == 0 {
                    seen[seen_index] |= seen_bit;

                    let len = &mut sparse_lengths[bucket];
                    let index = usize::from(*len);
                    if index < BUCKET_CAPACITY {
                        sparse[bucket].entries[index] = packed;
                        *len += 1;
                    } else {
                        std::hint::cold_path();
                        sparse_overflow.insert(number, turn);
                    }

                    None
                } else {
                    // Compare every entry so the loop can be vectorized
                    // All sparse numbers have nonzero high_bits so empty entries can't match
                    let mut matches = 0u32;
                    for (i, &entry) in sparse[bucket].entries.iter().enumerate() {
                        matches |= u32::from((entry >> TURN_BITS) == high_bits) << i;
                    }

                    let previous = if matches > 0 {
                        let index = matches.trailing_zeros() as usize;
                        std::mem::replace(&mut sparse[bucket].entries[index], packed) & TURN_MASK
                    } else {
                        std::hint::cold_path();
                        sparse_overflow
                            .insert(number, turn)
                            .expect("expected previously seen number")
                    };

                    Some(previous)
                }
            };

            if let Some(previous) = previous {
                number = turn - previous;
                turn += 1;
            } else {
                turn += 1;

                if last_zero > 0 {
                    number = turn - last_zero;
                } else {
                    std::hint::cold_path();
                    turn += 1;
                    number = 1;
                }

                last_zero = turn;
                turn += 1;
            }
        }

        if turn == TARGET {
            number
        } else {
            // Target was a zero processed as part of the double turn
            0
        }
    }
}

examples!(Day15 -> (u32, u32) [
    {input: "0,3,6", part1: 436, part2: 175594},
    {input: "1,3,2", part1: 1, part2: 2578},
    {input: "2,1,3", part1: 10, part2: 3544142},
    {input: "1,2,3", part1: 27, part2: 261214},
    {input: "2,3,1", part1: 78, part2: 6895259},
    {input: "3,2,1", part1: 438, part2: 18},
    {input: "3,1,2", part1: 1836, part2: 362},
]);
