use utils::prelude::*;

/// Finding the shortest repeating pattern in strings with wildcards.
#[derive(Clone, Debug)]
pub struct Day04 {
    part1: u32,
    masks: Vec<u8>,
}

const MAX_LENGTH: usize = 16;
const PART2_CHUNK: usize = 64;

impl Day04 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let barcode = parser::byte_map!(
            b'r' => 1u8,
            b'o' => 2,
            b'y' => 4,
            b'g' => 8,
            b'b' => 16,
            b'v' => 32,
            b'?' => 0xFF,
        )
        .repeat_arrayvec::<MAX_LENGTH, _>(parser::noop(), 1)
        .with_eol();

        let mut part1 = 0;
        let mut masks = Vec::with_capacity(input.len() + PART2_CHUNK);
        for item in barcode.parse_iterator(input) {
            let barcode = item?;
            part1 += Self::fewest_instructions::<1>(&barcode);
            masks.extend_from_slice(&barcode);
        }

        masks.extend_from_slice(&[0xFF; PART2_CHUNK - 1]);

        Ok(Self { part1, masks })
    }

    #[must_use]
    pub fn part1(&self) -> u32 {
        self.part1
    }

    #[must_use]
    pub fn part2(&self) -> u32 {
        Self::fewest_instructions::<PART2_CHUNK>(&self.masks)
    }

    fn fewest_instructions<const CHUNK: usize>(masks: &[u8]) -> u32 {
        let n = masks.len() + 1 - CHUNK;
        'length: for len in 1..n {
            for start in (0..len).step_by(CHUNK) {
                let mut possible = *masks[start..].first_chunk::<CHUNK>().unwrap();
                for offset in (start + len..).step_by(len) {
                    let Some(row) = masks.get(offset..offset + CHUNK) else {
                        break;
                    };

                    let mut valid = true;
                    for (possible, &mask) in possible.iter_mut().zip(row) {
                        *possible &= mask;
                        valid &= *possible != 0;
                    }
                    if !valid {
                        continue 'length;
                    }
                }
            }

            return len as u32;
        }
        n as u32
    }
}

examples!(Day04 -> (u32, u32) [
    {file: "day04_example0.txt", part1: 16},
    {file: "day04_example1.txt", part2: 16},
]);
