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
            (0, Vec::new()),
            |(mut part1, mut masks), line| {
                part1 += Self::fewest_instructions(&line, &mut [0xFF; MAX_LENGTH]);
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
        Self::fewest_instructions(&self.masks, &mut vec![0xFF; self.masks.len()])
    }

    fn fewest_instructions(masks: &[u8], candidates: &mut [u8]) -> u32 {
        'length: for len in 1..masks.len() {
            candidates[..len].fill(0xFF);
            for chunk in masks.chunks(len) {
                let mut valid = true;
                for (candidate, &mask) in candidates.iter_mut().zip(chunk) {
                    *candidate &= mask;
                    valid &= *candidate != 0;
                }
                if !valid {
                    continue 'length;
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
