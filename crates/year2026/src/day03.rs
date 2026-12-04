use utils::geometry::Vec2;
use utils::grid;
use utils::prelude::*;

/// Counting rotated squares in a grid.
///
/// The key optimization is that for a tree at A, increasing dx moves B right, C down and D along a
/// diagonal, so row, column and diagonal bitmasks can check 64 at a time.
///
/// For example, with A at (2, 0), dy = 1 and dx from 1 to 3:
///
/// ```text
///   0 1 2 3 4 5 6
/// 0 . . A . . . .
/// 1 . C . B B B .
/// 2 . C D . . . .
/// 3 . C . D . . .
/// 4 . . . . D . .
/// ```
#[derive(Clone, Debug)]
pub struct Day03 {
    rows: usize,
    cols: usize,
    trees: Vec<Vec2<usize>>,
    row_bits: Vec<[u64; WORDS]>,
    col_bits: Vec<[u64; WORDS]>,
    diag_bits: Vec<[u64; WORDS]>,
}

const MAX_SIZE: usize = 192;
const WORDS: usize = MAX_SIZE / 64 + 1;

impl Day03 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let mut trees = Vec::new();
        let (rows, cols) = grid::for_each_row(
            input,
            |b| matches!(b, b'.' | b'#'),
            || "expected '.' or '#'",
            |row, cols, row_bytes| {
                if row == 0 && cols > MAX_SIZE {
                    return Err(InputError::new(
                        input,
                        row_bytes,
                        format!("expected at most {MAX_SIZE} columns"),
                    ));
                }
                if row == MAX_SIZE {
                    return Err(InputError::new(
                        input,
                        row_bytes,
                        format!("expected at most {MAX_SIZE} rows"),
                    ));
                }

                for (col, &b) in row_bytes.iter().enumerate() {
                    if b == b'#' {
                        trees.push(Vec2::new(col, row));
                    }
                }
                Ok(())
            },
        )?;

        let mut row_bits = vec![[0; WORDS]; rows];
        let mut col_bits = vec![[0; WORDS]; cols];
        let mut diag_bits = vec![[0; WORDS]; rows + cols - 1];
        for p in &trees {
            row_bits[p.y][p.x / 64] |= 1 << (p.x % 64);
            col_bits[p.x][p.y / 64] |= 1 << (p.y % 64);
            diag_bits[rows - 1 + p.x - p.y][p.x / 64] |= 1 << (p.x % 64);
        }

        Ok(Self {
            rows,
            cols,
            trees,
            row_bits,
            col_bits,
            diag_bits,
        })
    }

    #[must_use]
    pub fn part1(&self) -> u64 {
        self.count_squares(0)
    }

    #[must_use]
    pub fn part2(&self) -> u64 {
        self.count_squares(self.rows)
    }

    fn count_squares(&self, max_dy: usize) -> u64 {
        let mut count = 0;
        for &a in &self.trees {
            let (max_left, max_right, max_down) = (a.x, self.cols - 1 - a.x, self.rows - 1 - a.y);
            for dx in (1..=max_right.min(max_down)).step_by(64) {
                for dy in 0..=max_left.min(max_down - dx).min(max_dy) {
                    let b = Vec2::new(a.x + dx, a.y + dy);
                    let c = Vec2::new(a.x - dy, a.y + dx);
                    let d = Vec2::new(a.x + dx - dy, a.y + dx + dy);

                    let squares = Self::bits_from(&self.row_bits[b.y], b.x)
                        & Self::bits_from(&self.col_bits[c.x], c.y)
                        & Self::bits_from(&self.diag_bits[self.rows - 1 + d.x - d.y], d.x);
                    if squares != 0 {
                        count += u64::from(squares.count_ones());
                    }
                }
            }
        }
        count
    }

    fn bits_from(bitmask: &[u64; WORDS], start: usize) -> u64 {
        let index = start / 64;
        ((u128::from(bitmask[index + 1]) << 64 | u128::from(bitmask[index])) >> (start % 64)) as u64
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
