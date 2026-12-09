use utils::grid;
use utils::prelude::*;

/// Connecting tiles in a grid to form a loop.
#[derive(Clone, Debug)]
pub struct Day09 {
    cols: usize,
    grid: Vec<u8>,
    offsets: [isize; 4],
    traces: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
enum Tile {
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

const ALL_TILES: u8 = 0b0011_1111;

const PRINT_TIMES: [u64; 6] = [2, 3, 5, 7, 11, 13];

const CONNECTS: [u8; 4] = [
    (1 << Tile::Vertical as u8) | (1 << Tile::UpRight as u8) | (1 << Tile::UpLeft as u8),
    (1 << Tile::Horizontal as u8) | (1 << Tile::DownRight as u8) | (1 << Tile::UpRight as u8),
    (1 << Tile::Vertical as u8) | (1 << Tile::DownRight as u8) | (1 << Tile::DownLeft as u8),
    (1 << Tile::Horizontal as u8) | (1 << Tile::DownLeft as u8) | (1 << Tile::UpLeft as u8),
];

impl Day09 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let (_, cols, mut grid) = grid::parse(
            input,
            1,
            0,
            |b| match b {
                b'.' => ALL_TILES,
                b'|' => 1 << Tile::Vertical as u8,
                b'-' => 1 << Tile::Horizontal as u8,
                b'F' => 1 << Tile::DownRight as u8,
                b'7' => 1 << Tile::DownLeft as u8,
                b'L' => 1 << Tile::UpRight as u8,
                b'J' => 1 << Tile::UpLeft as u8,
                _ => 0,
            },
            |b| matches!(b, b'#' | b'.' | b'|' | b'-' | b'F' | b'7' | b'L' | b'J'),
            |_, _| Err("expected '#', '.', '|', '-', 'F', '7', 'L' or 'J'"),
        )?;
        let offsets = [-(cols as isize), 1, cols as isize, -1];
        let traces = grid.iter().filter(|&&mask| mask != 0).count();

        // Updating every position twice first is ~30% faster
        for _ in 0..2 {
            for index in cols..grid.len() - cols {
                grid[index] = Self::possible(&grid, offsets, index, usize::MAX);
            }
        }

        let mut stack = (0..grid.len())
            .filter(|&i| grid[i].count_ones() > 1)
            .collect::<Vec<_>>();
        while let Some(index) = stack.pop() {
            let mask = Self::possible(&grid, offsets, index, usize::MAX);
            if mask == grid[index] {
                continue;
            }
            grid[index] = mask;

            for offset in offsets {
                let next = index.wrapping_add_signed(offset);
                if grid[next].count_ones() > 1 {
                    stack.push(next);
                }
            }
        }

        if grid.iter().filter(|&&mask| mask != 0).count() != traces {
            return Err(InputError::new(input, 0, "expected a valid mainboard"));
        }

        Ok(Self {
            cols,
            grid,
            offsets,
            traces,
        })
    }

    #[must_use]
    pub fn part1(&self) -> u64 {
        self.print_time(&self.grid)
    }

    #[must_use]
    pub fn part2(&self) -> u64 {
        let mut grid = self.grid.clone();

        // Store the index of the unknown trace at the other end of each path
        let mut ends = (0..grid.len()).collect::<Vec<_>>();
        let mut connections = 0;
        for (index, &mask) in grid.iter().enumerate() {
            // Only check right and down so each connection is only counted once
            for d in [1, 2] {
                if mask != 0 && (mask & !CONNECTS[d]) == 0 {
                    let next = index.wrapping_add_signed(self.offsets[d]);
                    let (end1, end2) = (ends[index], ends[next]);
                    ends[end1] = end2;
                    ends[end2] = end1;
                    connections += 1;
                }
            }
        }

        let mut stack = (0..grid.len())
            .filter(|&i| grid[i].count_ones() > 1)
            .collect::<Vec<_>>();
        while let Some(index) = stack.pop() {
            if grid[index].count_ones() <= 1 {
                continue;
            }

            let other_end = if connections + 1 == self.traces {
                // Only the final connection should connect both ends of a path
                usize::MAX
            } else {
                ends[index]
            };

            let mask = Self::possible(&grid, self.offsets, index, other_end);
            if mask == grid[index] {
                continue;
            }
            assert_ne!(mask, 0, "no solution found");
            grid[index] = mask;

            for (d, &offset) in self.offsets.iter().enumerate() {
                let next = index.wrapping_add_signed(offset);
                if grid[next].count_ones() > 1 {
                    stack.push(next);

                    if mask.is_power_of_two() && (mask & CONNECTS[d]) != 0 {
                        let (end1, end2) = (ends[index], ends[next]);
                        ends[end1] = end2;
                        ends[end2] = end1;
                        connections += 1;
                        stack.extend([end1, end2]);
                    }
                }
            }
        }

        assert_eq!(connections, self.traces, "no solution found");

        self.print_time(&grid)
    }

    #[inline]
    fn possible(grid: &[u8], offsets: [isize; 4], index: usize, other_end: usize) -> u8 {
        let mut mask = grid[index];
        for (d, &offset) in offsets.iter().enumerate() {
            let next = index.wrapping_add_signed(offset);
            let (to, from) = (CONNECTS[d], CONNECTS[d ^ 2]);
            if grid[next] & from == 0 {
                mask &= !to;
            } else if grid[next] & !from == 0 {
                mask &= to;
            } else if next == other_end {
                mask &= !to;
            }
        }
        mask
    }

    fn print_time(&self, grid: &[u8]) -> u64 {
        let mut total = 0;
        for (y, row) in grid.chunks_exact(self.cols).enumerate() {
            for (x, &mask) in row.iter().enumerate() {
                if mask.is_power_of_two() {
                    let factor = (y + 1000 * (x - 1)) as u64;
                    total += PRINT_TIMES[mask.trailing_zeros() as usize] * factor;
                }
            }
        }
        total
    }
}

examples!(Day09 -> (u64, u64) [
    {file: "day09_example0.txt", part1: 290521, part2: 662985},
    {file: "day09_example1.txt", part1: 50104},
    {file: "day09_example2.txt", part1: 1853455, part2: 2663193},
]);
