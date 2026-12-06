use utils::bit::{BitIterator, pack_bitmask};
use utils::geometry::Vec2;
use utils::grid;
use utils::prelude::*;

/// Counting rotated squares in a grid.
///
/// The key optimization is that for a tree at A, increasing dx moves B right, C down and D along a
/// diagonal, so row, column and diagonal bitmasks can check 56 at a time.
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
    size: usize,
    trees: Vec<Vec2<usize>>,
    row_bits: Vec<[u8; BYTES]>,
    col_bits: Vec<[u8; BYTES]>,
    diag_bits: Vec<[u8; BYTES]>,
}

const MAX_SIZE: usize = 192;
const BYTES: usize = (MAX_SIZE + 64) / 8;

impl Day03 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let mut row_bits = Vec::new();
        let (size, cols) = grid::for_each_row(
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

                row_bits.push(pack_bitmask(row_bytes, b".#"));
                Ok(())
            },
        )?;
        if size != cols {
            return Err(InputError::new(input, 0, "expected square grid"));
        }

        let mut trees = Vec::new();
        let mut col_bits = vec![[0; BYTES]; size];
        let mut diag_bits = vec![[0; BYTES]; 2 * size - 1];
        for (y, row) in row_bits.iter().enumerate() {
            for (word, bytes) in row.as_chunks::<8>().0.iter().enumerate() {
                for (bit, _) in BitIterator::ones(u64::from_le_bytes(*bytes)) {
                    let p = Vec2::new(64 * word + bit as usize, y);
                    trees.push(p);

                    // Reverse columns so increasing dy moves to the next column
                    col_bits[size - 1 - p.x][p.y / 8] |= 1 << (p.y % 8);

                    let (diag, index) = Self::diagonal(size, p);
                    diag_bits[diag][index / 8] |= 1 << (index % 8);
                }
            }
        }

        Ok(Self {
            size,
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
        self.count_squares(self.size)
    }

    fn count_squares(&self, max_dy: usize) -> u64 {
        let mut count = 0;
        for &a in &self.trees {
            let (max_right, max_down) = (self.size - 1 - a.x, self.size - 1 - a.y);
            let (diag, index) = Self::diagonal(self.size, a);

            for dx in (1..=max_right.min(max_down)).step_by(56) {
                let row_masks = &self.row_bits[a.y..self.size - dx];
                let col_masks = &self.col_bits[self.size - 1 - a.x..];
                let diagonal_masks = &self.diag_bits[diag..];

                // Increasing dy moves B, C and D to the next bitmask in each list
                for ((row, col), diagonal) in row_masks
                    .iter()
                    .zip(col_masks)
                    .zip(diagonal_masks)
                    .take(max_dy + 1)
                {
                    let squares = Self::bits_from(row, a.x + dx)
                        & Self::bits_from(col, a.y + dx)
                        & Self::bits_from(diagonal, index + dx);
                    if squares != 0 {
                        count += u64::from(squares.count_ones());
                    }
                }
            }
        }
        count
    }

    // Even diagonals are numbered before odd ones, so each step down and left is the same index
    // in the next diagonal
    //
    // diag         index
    // 2 6 1 5 0    0 0 1 1 2
    // 7 2 6 1 5    0 1 1 2 2
    // 3 7 2 6 1    1 1 2 2 3
    // 8 3 7 2 6    1 2 2 3 3
    // 4 8 3 7 2    2 2 3 3 4
    fn diagonal(size: usize, p: Vec2<usize>) -> (usize, usize) {
        let diag = size - 1 + p.y - p.x;
        (diag / 2 + diag % 2 * size, p.x.midpoint(p.y))
    }

    fn bits_from(bitmask: &[u8; BYTES], start: usize) -> u64 {
        let index = start / 8;
        let bits = u64::from_le_bytes(bitmask[index..index + 8].try_into().unwrap());
        (bits >> (start % 8)) & ((1 << 56) - 1)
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
