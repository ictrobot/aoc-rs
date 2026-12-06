use utils::array::ArrayVec;
use utils::geometry::Vec2;
use utils::prelude::*;

/// Finding grid positions from a graph.
///
/// See also [2020 Day 20](../year2020/struct.Day20.html).
#[derive(Clone, Debug)]
pub struct Day06 {
    part1: u16,
    positions: Vec<u16>,
    size: usize,
    part2_lights: [Vec2<i32>; 3],
    part2_target: u16,
}

impl Day06 {
    pub fn new(input: &str, input_type: InputType) -> Result<Self, InputError> {
        let id = parser::digits_range!(1..=9999);
        let wires = id
            .with_suffix(b'-')
            .then(id.repeat_arrayvec::<4, _>(b',', 1))
            .with_consumed()
            .with_eol();

        let mut lights: Vec<ArrayVec<u16, 4>> = Vec::new();
        for item in wires.parse_iterator(input) {
            let ((light, neighbors), line) = item?;

            let max = usize::from(light.max(*neighbors.iter().max().unwrap()));
            if max >= lights.len() {
                lights.resize(max + 1, ArrayVec::new());
            }

            for &neighbor in &neighbors {
                if lights[usize::from(light)].push(neighbor).is_err()
                    || lights[usize::from(neighbor)].push(light).is_err()
                {
                    return Err(InputError::new(
                        input,
                        line,
                        "expected at most 4 wires per light",
                    ));
                }
            }
        }

        let count = lights.iter().filter(|n| !n.is_empty()).count();
        let size = count.isqrt();
        if size * size != count || size.is_multiple_of(2) {
            return Err(InputError::new(
                input,
                0,
                "expected an odd square number of lights",
            ));
        }

        let Some(corner) = lights.iter().position(|n| n.len() == 2) else {
            return Err(InputError::new(input, 0, "expected a corner light"));
        };

        let mut positions = vec![u16::MAX; lights.len()];
        let mut grid = Vec::with_capacity(count);
        for y in 0..size {
            for x in 0..size {
                let i = y * size + x;
                let Some(&light) = (match (x, y) {
                    (0, 0) => Some(&(corner as u16)),
                    (_, 0) => {
                        let left = &lights[usize::from(grid[i - 1])];
                        left.iter().find(|&&n| {
                            positions[usize::from(n)] == u16::MAX
                                && lights[usize::from(n)].len() < 4
                        })
                    }
                    (0, _) => {
                        let above = &lights[usize::from(grid[i - size])];
                        above
                            .iter()
                            .find(|&&n| positions[usize::from(n)] == u16::MAX)
                    }
                    _ => {
                        let left = &lights[usize::from(grid[i - 1])];
                        let above = &lights[usize::from(grid[i - size])];
                        left.iter()
                            .find(|&&n| positions[usize::from(n)] == u16::MAX && above.contains(&n))
                    }
                }) else {
                    return Err(InputError::new(input, 0, "expected a square grid of wires"));
                };

                positions[usize::from(light)] = i as u16;
                grid.push(light);
            }
        }

        let (part2_lights, part2_target) = match input_type {
            InputType::Example => ([Vec2::new(11, 20), Vec2::new(10, 22), Vec2::new(12, 20)], 7),
            InputType::Real => (
                [Vec2::new(47, 30), Vec2::new(29, 59), Vec2::new(56, 35)],
                2026,
            ),
        };

        Ok(Self {
            part1: grid[grid.len() / 2],
            positions,
            size,
            part2_lights,
            part2_target,
        })
    }

    #[must_use]
    pub fn part1(&self) -> u16 {
        self.part1
    }

    #[must_use]
    pub fn part2(&self) -> String {
        let positions = [1, 2, 3, self.part2_target].map(|id| {
            if let Some(&i) = self.positions.get(usize::from(id))
                && i != u16::MAX
            {
                return Vec2::new(
                    (usize::from(i) % self.size) as i32,
                    (usize::from(i) / self.size) as i32,
                );
            }
            panic!("part 2 requires light {id}")
        });

        let current = [positions[1] - positions[0], positions[2] - positions[0]];
        let expected = [
            self.part2_lights[1] - self.part2_lights[0],
            self.part2_lights[2] - self.part2_lights[0],
        ];

        let orientation = (0..8)
            .find(|&o| current.map(|v| Self::orient(v, o)) == expected)
            .expect("no solution found: no matching orientation");

        let pos = self.part2_lights[0] + Self::orient(positions[3] - positions[0], orientation);
        format!("{},{}", pos.x, pos.y)
    }

    fn orient(mut p: Vec2<i32>, orientation: u32) -> Vec2<i32> {
        if orientation & 1 != 0 {
            // Flip horizontally
            p.x = -p.x;
        }
        if orientation & 2 != 0 {
            // Flip vertically
            p.y = -p.y;
        }
        if orientation & 4 != 0 {
            // Transpose
            (p.x, p.y) = (p.y, p.x);
        }
        p
    }
}

examples!(Day06 -> (u16, &'static str) [
    {file: "day06_example0.txt", part1: 6, part2: "12,22"},
]);
