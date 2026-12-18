use utils::prelude::*;

/// Adding matching digits.
#[derive(Clone, Debug)]
pub struct Day01 {
    digits: Vec<u8>,
}

impl Day01 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        Ok(Self {
            digits: parser::digit().parse_all(input)?,
        })
    }

    #[must_use]
    pub fn part1(&self) -> u32 {
        self.digits
            .iter()
            .zip(self.digits.iter().cycle().skip(1))
            .map(|(&a, &b)| if a == b { u32::from(a) } else { 0 })
            .sum()
    }

    #[must_use]
    pub fn part2(&self) -> u32 {
        self.digits
            .iter()
            .zip(self.digits.iter().cycle().skip(self.digits.len() / 2))
            .map(|(&a, &b)| if a == b { u32::from(a) } else { 0 })
            .sum()
    }
}

examples!(Day01 -> (u32, u32) [
    {input: "1122", part1: 3},
    {input: "1111", part1: 4},
    {input: "1234", part1: 0},
    {input: "91212129", part1: 9},
    {input: "1212", part2: 6},
    {input: "1221", part2: 0},
    {input: "123425", part2: 4},
    {input: "123123", part2: 12},
    {input: "12131415", part2: 4},
]);
