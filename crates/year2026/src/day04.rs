use utils::prelude::*;

/// Finding the shortest repeating pattern in strings with wildcards.
#[derive(Clone, Debug)]
pub struct Day04 {
    part1: u32,
    masks: Vec<u8>,
}

const MAX_LENGTH: usize = 16;

impl Day04 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let (part1, masks) = parser::byte_map!(
            b'r' => 1u8,
            b'o' => 2,
            b'y' => 4,
            b'g' => 8,
            b'b' => 16,
            b'v' => 32,
            b'?' => 0xFF,
        )
        .repeat_arrayvec::<MAX_LENGTH, _>(parser::noop(), 1)
        .with_eol()
        .repeat_fold(
            parser::noop(),
            1,
            (0, Vec::with_capacity(input.len())),
            |(mut part1, mut masks), line| {
                part1 += Self::fewest_instructions::<1>(&line, &mut [0; MAX_LENGTH]);
                masks.extend_from_slice(&line);
                (part1, masks)
            },
        )
        .parse_complete(input)?;

        Ok(Self { part1, masks })
    }

    #[must_use]
    pub fn part1(&self) -> u32 {
        self.part1
    }

    #[must_use]
    pub fn part2(&self) -> u32 {
        Self::fewest_instructions::<64>(&self.masks, &mut vec![0; self.masks.len()])
    }

    fn fewest_instructions<const CHUNK: usize>(masks: &[u8], possible: &mut [u8]) -> u32 {
        'length: for len in 1..masks.len() {
            let (first, rest) = masks.split_at(len);
            let (second, rest) = rest.split_at(len.min(rest.len()));

            // Check valid every CHUNK so the inner loop can be vectorized and still stop early
            for ((possible, first), second) in possible
                .chunks_mut(CHUNK)
                .zip(first.chunks(CHUNK))
                .zip(second.chunks(CHUNK))
            {
                let mut valid = true;
                for ((p, &a), &b) in possible.iter_mut().zip(first).zip(second) {
                    // Use = instead of &= to reset possible without a separate pass
                    *p = a & b;
                    valid &= *p != 0;
                }
                if !valid {
                    continue 'length;
                }
            }

            for rest in rest.chunks(len) {
                for (possible, chunk) in possible.chunks_mut(CHUNK).zip(rest.chunks(CHUNK)) {
                    let mut valid = true;
                    for (p, &a) in possible.iter_mut().zip(chunk) {
                        *p &= a;
                        valid &= *p != 0;
                    }
                    if !valid {
                        continue 'length;
                    }
                }
            }

            return len as u32;
        }
        masks.len() as u32
    }
}

examples!(Day04 -> (u32, u32) [
    {file: "day04_example0.txt", part1: 16},
    {file: "day04_example1.txt", part2: 16},
]);
