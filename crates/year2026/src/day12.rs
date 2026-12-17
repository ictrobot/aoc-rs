use std::collections::VecDeque;
use utils::geometry::Direction;
use utils::prelude::*;

/// Finding the shortest path through a recursive grid.
///
/// Assumes each expanded room can be treated as an enclosed room with a doorway in the middle on
/// each side, and the paths through each recursive grid don't loop.
#[derive(Clone, Debug)]
pub struct Day12 {
    rooms: Vec<Room>,
    cols: usize,
    start: usize,
}

#[derive(Clone, Debug)]
struct Room {
    name: u8,
    recursive_grid: Vec<u8>,
    mundane_distances: [[u64; 4]; 4],
}

impl Day12 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let name = parser::byte_matching(u8::is_ascii_alphanumeric);
        let rooms = name
            .with_prefix("Room \"")
            .with_suffix("\":")
            .with_eol()
            .with_eol()
            .then(parser::grid(name, 1, 0).with_eol().with_eol())
            .then(parser::grid(
                parser::byte_map!(b'#' => false, b'.' => true),
                1,
                false,
            ))
            .map_res(
                |(name, (rows, cols, grid), (mundane_rows, mundane_cols, mundane))| {
                    if rows != cols || mundane_rows != cols || mundane_cols != cols {
                        return Err("expected two square grids of the same size");
                    }
                    if cols.is_multiple_of(2) {
                        return Err("expected odd size grids");
                    }
                    Ok(Room {
                        name,
                        recursive_grid: grid,
                        mundane_distances: Self::mundane_distances(&mundane, cols)?,
                    })
                },
            )
            .with_consumed()
            .with_eol()
            .with_eol()
            .parse_lines(input)?;

        let mut room_indexes = [u8::MAX; 256];
        for (i, (room, room_str)) in rooms.iter().enumerate() {
            if room_indexes[usize::from(room.name)] != u8::MAX {
                return Err(InputError::new(input, *room_str, "duplicate room name"));
            }
            room_indexes[usize::from(room.name)] = i as u8;
        }

        let start = room_indexes[usize::from(b'T')];
        if start == u8::MAX {
            return Err(InputError::new(input, 0, "expected T room"));
        }

        let mut rooms = rooms.into_iter().map(|(room, _)| room).collect::<Vec<_>>();
        let grid_len = rooms[0].recursive_grid.len();
        room_indexes[0] = rooms.len() as u8;
        rooms.push(Room {
            name: 0,
            recursive_grid: vec![0; grid_len],
            mundane_distances: [[u64::MAX; 4]; 4],
        });

        for room in &mut rooms {
            if room.recursive_grid.len() != grid_len {
                return Err(InputError::new(
                    input,
                    0,
                    "expected all grids to be the same size",
                ));
            }
            for b in &mut room.recursive_grid {
                *b = room_indexes[usize::from(*b)];
            }
            if room.recursive_grid.contains(&u8::MAX) {
                return Err(InputError::new(input, 0, "undefined room"));
            }
        }

        Ok(Self {
            rooms,
            cols: grid_len.isqrt(),
            start: usize::from(start),
        })
    }

    #[must_use]
    pub fn part1(&self) -> u64 {
        let mut stack = Vec::new();
        let mut dist_matrices = self
            .rooms
            .iter()
            .map(|r| r.mundane_distances)
            .collect::<Vec<_>>();

        for _ in 0..9 {
            dist_matrices = self
                .rooms
                .iter()
                .map(|room| self.expand(&room.recursive_grid, &dist_matrices, &mut stack))
                .collect();
        }

        let steps = dist_matrices[self.start][Direction::Left as usize][Direction::Right as usize];
        assert_ne!(steps, u64::MAX, "no solution found");
        steps
    }

    #[must_use]
    pub fn part2(&self) -> &'static str {
        "🎄"
    }

    fn expand(
        &self,
        grid: &[u8],
        dist_matrices: &[[[u64; 4]; 4]],
        stack: &mut Vec<(usize, usize, u64)>,
    ) -> [[u64; 4]; 4] {
        let cols = self.cols;
        let offsets = [-(cols as isize), 1, cols as isize, -1];
        let doorways = Self::doorways(cols);

        // Only searching from 3 doorways is ~25% faster
        let mut dist_matrix = [[u64::MAX; 4]; 4];
        for (from, &start) in doorways.iter().enumerate().take(3) {
            stack.push((start, from, 0));

            while let Some((index, side, steps)) = stack.pop() {
                let room_distances = &dist_matrices[usize::from(grid[index])][side];
                for (d, &distance) in room_distances.iter().enumerate() {
                    if d == side || distance == u64::MAX {
                        continue;
                    }

                    if index == doorways[d] {
                        dist_matrix[from][d] = steps + distance;
                        dist_matrix[d][from] = steps + distance;
                    }

                    let next = index.wrapping_add_signed(offsets[d]);
                    stack.push((next, d ^ 2, steps + distance + 1));
                }
            }
        }
        dist_matrix
    }

    fn mundane_distances(maze: &[bool], cols: usize) -> Result<[[u64; 4]; 4], &'static str> {
        let doorways = Self::doorways(cols);

        for i in 1..=cols - 2 {
            let middle = i == cols / 2;
            for index in [
                cols + i,
                i * cols + cols - 2,
                (cols - 2) * cols + i,
                i * cols + 1,
            ] {
                if maze[index] != middle {
                    return Err("expected enclosed room with a doorway in the middle on each side");
                }
            }
        }

        let mut dist_matrix = [[u64::MAX; 4]; 4];
        let mut distances = vec![u64::MAX; maze.len()];
        let mut queue = VecDeque::new();
        for (from, &start) in doorways.iter().enumerate().take(3) {
            distances.fill(u64::MAX);
            distances[start] = 0;
            queue.push_back(start);

            while let Some(index) = queue.pop_front() {
                for next in [index - cols, index + 1, index + cols, index - 1] {
                    if maze[next] && distances[next] == u64::MAX {
                        distances[next] = distances[index] + 1;
                        queue.push_back(next);
                    }
                }
            }

            for (to, &end) in doorways.iter().enumerate() {
                dist_matrix[from][to] = distances[end];
                dist_matrix[to][from] = distances[end];
            }
        }

        Ok(dist_matrix)
    }

    fn doorways(cols: usize) -> [usize; 4] {
        [
            cols + cols / 2,              // Up
            (cols / 2) * cols + cols - 2, // Right
            (cols - 2) * cols + cols / 2, // Down
            (cols / 2) * cols + 1,        // Left
        ]
    }
}

examples!(Day12 -> (u64, &'static str) [
    {file: "day12_example0.txt", part1: 19472200},
]);
