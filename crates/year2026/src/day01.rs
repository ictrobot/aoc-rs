use std::cmp::Reverse;
use utils::prelude::*;

/// Finding the most and least common numbers.
#[derive(Clone, Debug)]
pub struct Day01 {
    part1: u32,
    part2: u32,
}

impl Day01 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let mut counts = [0u32; 1000];
        for item in parser::digits_range!(0..=999usize)
            .with_eol()
            .parse_iterator(input)
        {
            counts[item?] += 1;
        }

        let mut most = [(0, 0); 3];
        let mut least = [(u32::MAX, 0); 3];
        for (id, &count) in counts.iter().enumerate() {
            if count > most[0].0 {
                most[0] = (count, id as u32);
                most.sort_unstable_by_key(|&(x, _)| x);
            }

            let key = count.wrapping_sub(1);
            if key < least[0].0 {
                least[0] = (key, id as u32);
                least.sort_unstable_by_key(|&(x, _)| Reverse(x));
            }
        }

        Ok(Self {
            part1: most.iter().map(|&(_, id)| id).product(),
            part2: least.iter().map(|&(_, id)| id).product(),
        })
    }

    #[must_use]
    pub fn part1(&self) -> u32 {
        self.part1
    }

    #[must_use]
    pub fn part2(&self) -> u32 {
        self.part2
    }
}

examples!(Day01 -> (u32, u32) [
    {file: "day01_example0.txt", part1: 186276, part2: 193050},
]);
