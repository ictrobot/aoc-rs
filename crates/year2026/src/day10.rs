use std::collections::VecDeque;
use utils::array::ArrayVec;
use utils::grid;
use utils::hash::FastMap;
use utils::prelude::*;
use utils::queue::BucketQueue;

/// Finding the shortest sequence of moves for multiple mazes at once.
#[derive(Clone, Debug)]
pub struct Day10 {
    regions: Vec<Region>,
}

#[derive(Clone, Debug)]
struct Region {
    cols: usize,
    robots: ArrayVec<usize, MAX_ROBOTS>,
    dist: Vec<u32>,
}

const MAX_ROBOTS: usize = 16;

impl Day10 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let blank_line = if input
            .split_once('\n')
            .is_some_and(|(first, _)| first.ends_with('\r'))
        {
            "\r\n\r\n"
        } else {
            "\n\n"
        };

        let mut regions = Vec::new();
        let mut queue = VecDeque::new();
        for region in input.split(blank_line) {
            let mut robots = ArrayVec::<_, MAX_ROBOTS>::new();
            let mut shelters = ArrayVec::<_, MAX_ROBOTS>::new();
            let (rows, cols, grid) = grid::parse(
                region,
                0,
                0,
                |b| b,
                |b| matches!(b, b'.' | b'#'),
                |i, b| match b {
                    b'@' => robots
                        .push(i)
                        .map(|()| b)
                        .map_err(|_| format!("expected at most {MAX_ROBOTS} robots")),
                    b'S' => shelters
                        .push(i)
                        .map(|()| b)
                        .map_err(|_| format!("expected at most {MAX_ROBOTS} shelters")),
                    _ => Err("expected '.', '#', '@' or 'S'".to_string()),
                },
            )?;

            if !grid::is_enclosed(rows, cols, &grid, |&b| b == b'#') {
                return Err(InputError::new(
                    input,
                    region,
                    "expected region to be enclosed by '#'",
                ));
            }
            if grid.len() > usize::from(u16::MAX) {
                return Err(InputError::new(input, region, "grid too large"));
            }
            if robots.is_empty() {
                return Err(InputError::new(
                    input,
                    region,
                    "expected at least one robot",
                ));
            }
            if robots.len() != shelters.len() {
                return Err(InputError::new(
                    input,
                    region,
                    "expected matching robot and shelter counts",
                ));
            }

            let mut dist = vec![u32::MAX; grid.len()];
            for &shelter in &shelters {
                let mut robots_reached = 0;
                dist[shelter] = 0;
                queue.push_back((shelter, 0));

                // Don't stop early to check for other robots or shelters in the same area
                while let Some((index, steps)) = queue.pop_front() {
                    match grid[index] {
                        b'@' => robots_reached += 1,
                        b'S' if index != shelter => {
                            return Err(InputError::new(
                                input,
                                region,
                                "expected each shelter in a separate area",
                            ));
                        }
                        _ => {}
                    }

                    for next in [index - 1, index + 1, index - cols, index + cols] {
                        if grid[next] != b'#' && dist[next] == u32::MAX {
                            queue.push_back((next, steps + 1));
                            dist[next] = steps + 1;
                        }
                    }
                }

                if robots_reached != 1 {
                    return Err(InputError::new(
                        input,
                        region,
                        "expected one robot in each shelter's area",
                    ));
                }
            }

            regions.push(Region { cols, robots, dist });
        }

        Ok(Self { regions })
    }

    #[must_use]
    pub fn part1(&self) -> u64 {
        self.regions
            .iter()
            .map(|region| {
                region
                    .robots
                    .iter()
                    .map(|&robot| u64::from(region.dist[robot]))
                    .sum::<u64>()
            })
            .product()
    }

    #[must_use]
    pub fn part2(&self) -> u64 {
        self.regions
            .iter()
            .map(|region| u64::from(region.min_instructions()))
            .product()
    }
}

impl Region {
    fn min_instructions(&self) -> u32 {
        let mut start = [0u16; MAX_ROBOTS];
        for (position, &robot) in start.iter_mut().zip(&self.robots) {
            *position = robot as u16;
        }

        let mut queue = BucketQueue::<_, 3>::new();
        let mut best = FastMap::with_capacity(131_072);
        queue.push(self.remaining(&start) as usize, (start, 0));
        best.insert(start, 0);

        while let Some((state, moves)) = queue.pop() {
            if best[&state] < moves {
                continue;
            }
            if self.remaining(&state) == 0 {
                return moves;
            }

            for offset in [-(self.cols as isize), 1, self.cols as isize, -1] {
                let mut next = state;
                for position in &mut next[..self.robots.len()] {
                    let index = (*position as usize).wrapping_add_signed(offset);
                    if self.dist[index] != u32::MAX {
                        *position = index as u16;
                    }
                }
                if next == state {
                    continue;
                }

                let entry = best.entry(next).or_insert(u32::MAX);
                if moves + 1 < *entry {
                    *entry = moves + 1;
                    queue.push(
                        (moves + 1 + self.remaining(&next)) as usize,
                        (next, moves + 1),
                    );
                }
            }
        }

        panic!("no solution found")
    }

    #[inline]
    fn remaining(&self, state: &[u16; MAX_ROBOTS]) -> u32 {
        state[..self.robots.len()]
            .iter()
            .map(|&index| self.dist[index as usize])
            .max()
            .unwrap()
    }
}

examples!(Day10 -> (u64, u64) [
    {file: "day10_example0.txt", part1: 48384, part2: 11424},
]);
