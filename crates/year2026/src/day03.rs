use utils::geometry::Vec2;
use utils::grid;
use utils::prelude::*;

/// Counting rotated squares in a grid.
#[derive(Clone, Debug)]
pub struct Day03 {
    rows: usize,
    cols: usize,
    data: Vec<bool>,
    trees: Vec<Vec2<usize>>,
}

impl Day03 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let (rows, cols, data) = grid::parse(
            input,
            0,
            false,
            |b| b == b'#',
            |b| matches!(b, b'.' | b'#'),
            |_, _| Err("expected '.' or '#'"),
        )?;

        let trees = data
            .iter()
            .enumerate()
            .filter(|&(_, &x)| x)
            .map(|(index, _)| Vec2::new(index % cols, index / cols))
            .collect();

        Ok(Self {
            rows,
            cols,
            data,
            trees,
        })
    }

    #[must_use]
    pub fn part1(&self) -> u64 {
        let mut count = 0;
        for p in &self.trees {
            let top_left = p.x + p.y * self.cols;
            for size in 1..(self.cols - p.x).min(self.rows - p.y) {
                if self.data[top_left + size]
                    && self.data[top_left + (size * self.cols)]
                    && self.data[top_left + (size * self.cols) + size]
                {
                    count += 1;
                }
            }
        }
        count
    }

    #[must_use]
    pub fn part2(&self) -> u64 {
        let mut count = 0;
        for (i, &a) in self.trees.iter().enumerate() {
            let end_y = (a.y + a.x + 1).min(self.rows - 1);

            for &b in &self.trees[i + 1..] {
                if b.y >= end_y {
                    break;
                }
                if b.x <= a.x {
                    continue;
                }

                let delta = b - a;
                if delta.x < self.rows - b.y
                    && self.data[a.x - delta.y + (a.y + delta.x) * self.cols]
                    && self.data[b.x - delta.y + (b.y + delta.x) * self.cols]
                {
                    count += 1;
                }
            }
        }
        count
    }
}

examples!(Day03 -> (u64, u64) [
    {file: "day03_example0.txt", part1: 1, part2: 1},
    {file: "day03_example1.txt", part1: 1},
    {file: "day03_example2.txt", part1: 1},
    {file: "day03_example3.txt", part1: 1, part2: 5},
    {file: "day03_example4.txt", part1: 2},
    {file: "day03_example5.txt", part1: 2},
    {file: "day03_example6.txt", part1: 2},
    {file: "day03_example7.txt", part1: 2},
    {file: "day03_example8.txt", part1: 5},
    {file: "day03_example9.txt", part1: 30},
    {file: "day03_example10.txt", part2: 1},
    {file: "day03_example11.txt", part2: 1},
    {file: "day03_example12.txt", part2: 1},
    {file: "day03_example13.txt", part2: 6},
    {file: "day03_example14.txt", part2: 6},
    {file: "day03_example15.txt", part2: 196},
]);
