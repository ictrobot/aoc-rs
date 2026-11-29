use std::ops::Add;
use utils::bit::bitwise_count8;
use utils::geometry::Vec2;
use utils::parser::{LeafResult, ParseError};
use utils::prelude::*;

/// Simulating a cellular automaton on a hexagonal grid.
///
/// See <https://www.redblobgames.com/grids/hexagons/#neighbors-axial>, as used in 2017 day 11.
#[derive(Clone, Debug)]
pub struct Day24 {
    initial: Vec<u64>,
    cols: usize,
}

const DAYS: usize = 100;
const PADDING: usize = DAYS + 1;

impl Day24 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let endpoints = Self::direction
            .repeat_fold(parser::noop(), 1, Vec2::<i32>::ORIGIN, Vec2::add)
            .with_eol()
            .parse_all(input)?;

        let (min, max) = endpoints
            .iter()
            .fold((Vec2::MAX, Vec2::MIN), |(min, max), &point| {
                (min.component_min(point), max.component_max(point))
            });

        // Bitmasks with at least 1 bit of padding on each side after 100 days
        let cols = ((max.x - min.x) as usize + 1 + 2 * PADDING).div_ceil(64);
        let rows = (max.y - min.y) as usize + 1;
        let mut initial = vec![0u64; cols * rows];
        for point in endpoints {
            let position = point - min;
            let x = position.x as usize + PADDING;
            initial[position.y as usize * cols + x / 64] ^= 1 << (x % 64);
        }
        Ok(Self { initial, cols })
    }

    fn direction(input: &[u8]) -> LeafResult<'_, Vec2<i32>> {
        let (offset, rest) = match input {
            [b'e', rest @ ..] => (Vec2::new(1, 0), rest),
            [b'w', rest @ ..] => (Vec2::new(-1, 0), rest),
            [b'n', b'e', rest @ ..] => (Vec2::new(1, -1), rest),
            [b'n', b'w', rest @ ..] => (Vec2::new(0, -1), rest),
            [b's', b'e', rest @ ..] => (Vec2::new(0, 1), rest),
            [b's', b'w', rest @ ..] => (Vec2::new(-1, 1), rest),
            [b'n' | b's', rest @ ..] => {
                return Err((ParseError::ExpectedOneOfLiterals(&["e", "w"]), rest));
            }
            _ => {
                return Err((
                    ParseError::ExpectedOneOfLiterals(&["e", "w", "ne", "nw", "se", "sw"]),
                    input,
                ));
            }
        };
        Ok((offset, rest))
    }

    #[must_use]
    pub fn part1(&self) -> u32 {
        self.initial.iter().map(|m| m.count_ones()).sum()
    }

    #[must_use]
    pub fn part2(&self) -> u32 {
        let cols = self.cols;
        let padding = PADDING * cols;
        let mut first = vec![0; self.initial.len() + 2 * padding];
        let mut second = vec![0; first.len()];
        let (mut grid, mut next) = (&mut first, &mut second);

        let mut start = padding - cols;
        let mut end = grid.len() - start - 1;

        grid[padding..padding + self.initial.len()].copy_from_slice(&self.initial);

        for _ in 0..DAYS {
            let above = grid[start - cols..=end - cols + 1].array_windows();
            let middle = grid[start - 1..=end + 1].array_windows();
            let below = grid[start + cols - 1..=end + cols].array_windows();

            for (output, ((above, middle), below)) in next[start..=end]
                .iter_mut()
                .zip(above.zip(middle).zip(below))
            {
                let [above, top_right] = *above;
                let [left, middle, right] = *middle;
                let [bottom_left, below] = *below;

                let [ones, twos, fours, _] = bitwise_count8(&[
                    above,
                    (above >> 1) | (top_right << 63),
                    (middle << 1) | (left >> 63),
                    (middle >> 1) | (right << 63),
                    (below << 1) | (bottom_left >> 63),
                    below,
                    0,
                    0,
                ]);

                let at_least_three = (ones & twos) | fours;
                let exactly_one = ones & !at_least_three;
                let exactly_two = twos & !at_least_three;
                *output = exactly_two | (middle & exactly_one);
            }

            start -= cols * usize::from(next[start..start + cols].iter().any(|&mask| mask != 0));
            end += cols * usize::from(next[end + 1 - cols..=end].iter().any(|&mask| mask != 0));
            (grid, next) = (next, grid);
        }

        grid.iter().map(|m| m.count_ones()).sum()
    }
}

examples!(Day24 -> (u32, u32) [
    {file: "day24_example0.txt", part1: 10, part2: 2208},
]);
