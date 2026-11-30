use utils::prelude::*;

/// Counting increasing pairs of numbers.
#[derive(Clone, Debug)]
pub struct Day01 {
    measurements: Vec<u32>,
}

impl Day01 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        Ok(Self {
            measurements: parser::u32().parse_lines(input)?,
        })
    }

    #[must_use]
    pub fn part1(&self) -> usize {
        self.measurements
            .array_windows()
            .filter(|[a, b]| a < b)
            .count()
    }

    #[must_use]
    pub fn part2(&self) -> usize {
        self.measurements
            .array_windows()
            .filter(|[a, _, _, d]| a < d)
            .count()
    }
}

examples!(Day01 -> (usize, usize) [
    {input: "199\n200\n208\n210\n200\n207\n240\n269\n260\n263", part1: 7, part2: 5},
]);
