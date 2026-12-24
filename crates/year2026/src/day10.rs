use std::collections::VecDeque;
use utils::array::ArrayVec;
use utils::grid;
use utils::hash::FastMap;
use utils::prelude::*;
use utils::queue::BucketQueue;

/// Finding the shortest sequence of moves for multiple mazes at once.
///
/// The key optimization is to precompute the minimum number of moves needed by each pair of robots.
/// The maximum across all pairs gives a lower bound for A*.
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
        let mut regions = Vec::new();
        let mut queue = VecDeque::new();
        for item in parser::grid(parser::byte_one_of(b"#.@S"), 0, 0)
            .with_consumed()
            .with_eol()
            .with_eol()
            .parse_iterator(input)
        {
            let ((rows, cols, grid), region) = item?;

            let mut robots = ArrayVec::<_, MAX_ROBOTS>::new();
            let mut shelters = ArrayVec::<_, MAX_ROBOTS>::new();
            for (i, &b) in grid.iter().enumerate() {
                let result = match b {
                    b'@' => robots.push(i),
                    b'S' => shelters.push(i),
                    _ => continue,
                };
                if result.is_err() {
                    return Err(InputError::new(
                        input,
                        region,
                        format!("expected at most {MAX_ROBOTS} robots and shelters"),
                    ));
                }
            }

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
                        if grid[next] == b'#' {
                            continue;
                        }
                        if dist[next] == u32::MAX {
                            queue.push_back((next, steps + 1));
                            dist[next] = steps + 1;
                        } else if dist[next] > steps {
                            return Err(InputError::new(input, region, "expected no loops"));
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
        let (grid_node_ids, node_count, dist_matrix) = self.build_dist_matrix();

        let remaining = |state: &[u16; MAX_ROBOTS]| {
            let mut max = 0;
            for (i, &a) in state[..self.robots.len()].iter().enumerate() {
                max = max.max(self.dist[a as usize]);

                let node = grid_node_ids[a as usize];
                for &b in &state[..i] {
                    max = max.max(dist_matrix[node * node_count + grid_node_ids[b as usize]]);
                }
            }
            max
        };

        let mut start = [0u16; MAX_ROBOTS];
        for (position, &robot) in start.iter_mut().zip(&self.robots) {
            *position = robot as u16;
        }

        let mut queue = BucketQueue::<_, 3>::new();
        let mut best = FastMap::with_capacity(4096);
        queue.push(remaining(&start) as usize, (start, 0));
        best.insert(start, 0);

        while let Some((score, (state, moves))) = queue.pop_entry() {
            if best[&state] < moves {
                continue;
            }
            if remaining(&state) == 0 {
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

                let next_remaining = remaining(&next);
                if next_remaining == u32::MAX {
                    continue;
                }

                let entry = best.entry(next).or_insert(u32::MAX);
                if moves + 1 < *entry {
                    *entry = moves + 1;

                    // Limiting next_score to score..=score+2 still gives a lower bound and means
                    // a bucket queue can be used
                    let next_score = (moves + 1 + next_remaining) as usize;
                    queue.push(next_score.min(score + 2), (next, moves + 1));
                }
            }
        }

        panic!("no solution found")
    }

    fn build_dist_matrix(&self) -> (Vec<usize>, usize, Vec<u32>) {
        let offsets = [-(self.cols as isize), 1, self.cols as isize, -1];

        // Each maze has one valid path from the robot to the shelter. Merge branches off the path
        // into one node per path position.
        let mut grid_node_ids = vec![usize::MAX; self.dist.len()];
        let mut branch_nodes = Vec::new();
        let mut shelters = Vec::with_capacity(self.robots.len());
        let mut stack = Vec::new();
        for &robot in &self.robots {
            let shelter = branch_nodes.len();
            shelters.push(shelter);
            branch_nodes.resize(shelter + self.dist[robot] as usize + 1, usize::MAX);

            let mut index = robot;
            'path: loop {
                grid_node_ids[index] = shelter + self.dist[index] as usize;
                stack.push(index);
                if self.dist[index] == 0 {
                    break;
                }

                for offset in offsets {
                    let next = index.wrapping_add_signed(offset);
                    if self.dist[next] < self.dist[index] {
                        index = next;
                        continue 'path;
                    }
                }
                unreachable!("bfs succeeded, so there must be a path");
            }

            while let Some(index) = stack.pop() {
                for offset in offsets {
                    let next = index.wrapping_add_signed(offset);
                    if self.dist[next] != u32::MAX && grid_node_ids[next] == usize::MAX {
                        let node = grid_node_ids[index];
                        if branch_nodes[node] == usize::MAX {
                            branch_nodes[node] = branch_nodes.len();
                            branch_nodes.push(branch_nodes.len());
                        }

                        grid_node_ids[next] = branch_nodes[node];
                        stack.push(next);
                    }
                }
            }
        }
        let node_count = branch_nodes.len();

        // Each node can be reached from at most itself and one other node per direction
        // previous[node][direction] = nodes a robot can move from
        let mut previous: Vec<[ArrayVec<u16, 2>; 4]> = vec![Default::default(); node_count];
        for (index, &node) in grid_node_ids.iter().enumerate() {
            if node == usize::MAX {
                continue;
            }

            for (d, &offset) in offsets.iter().enumerate() {
                let mut next = index.wrapping_add_signed(offset);
                if self.dist[next] == u32::MAX {
                    next = index;
                }

                if !previous[grid_node_ids[next]][d].contains(&(node as u16)) {
                    previous[grid_node_ids[next]][d].push(node as u16).unwrap();
                }
            }
        }

        // Reverse BFS from each pair of shelters
        let mut dist_matrix = vec![u32::MAX; node_count * node_count];
        let mut queue = vec![(0, 0); dist_matrix.len() / 2 + 1];
        let (mut head, mut tail) = (0, 0);
        for (i, &a) in shelters.iter().enumerate() {
            for &b in &shelters[..i] {
                dist_matrix[a * node_count + b] = 0;
                queue[tail] = (a as u16, b as u16);
                tail += 1;
            }
        }
        while head < tail {
            let (a, b) = queue[head];
            head += 1;

            let moves = dist_matrix[a as usize * node_count + b as usize] + 1;
            for d in 0..4 {
                for &next_a in &previous[a as usize][d] {
                    for &next_b in &previous[b as usize][d] {
                        let next = next_a as usize * node_count + next_b as usize;

                        // Write the pair then advance the tail only if it is new
                        queue[tail] = (next_a, next_b);
                        tail += usize::from(dist_matrix[next] == u32::MAX);
                        dist_matrix[next] = dist_matrix[next].min(moves);
                    }
                }
            }
        }

        (grid_node_ids, node_count, dist_matrix)
    }
}

examples!(Day10 -> (u64, u64) [
    {file: "day10_example0.txt", part1: 48384, part2: 11424},
]);
