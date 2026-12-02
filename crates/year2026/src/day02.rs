use utils::prelude::*;

/// Counting steps around a dial.
#[derive(Clone, Debug)]
pub struct Day02 {
    part1: u32,
    part2: u32,
}

impl Day02 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        // Part 2 visits furthest first, taking 6 steps per color minus the max distance from red
        let (last, laps, max_dist) = parser::byte_map!(
            b'r' => 0u32,
            b'o' => 5,
            b'y' => 4,
            b'g' => 3,
            b'b' => 2,
            b'v' => 1,
        )
        .repeat_fold(
            parser::noop(),
            1,
            (0, 0, 0),
            |(previous, laps, max_dist), dist| {
                (dist, laps + u32::from(dist >= previous), max_dist.max(dist))
            },
        )
        .parse_complete(input)?;

        Ok(Self {
            part1: 6 * laps - last,
            part2: 6 * input.len() as u32 - max_dist,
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

examples!(Day02 -> (u32, u32) [
    {input: "roygbv", part1: 11},
    {input: "vbgyor", part1: 30},
    {input: "vvvvvv", part1: 35},
    {input: "rybryb", part2: 32},
    {input: "vrvbvg", part2: 33},
    {input: "groovyyoyo", part2: 55},
    {input: "roygbvroygbvroygbv", part2: 103},
]);
