use utils::array::ArrayVec;
use utils::geometry::Vec2;
use utils::hash::IndexedSet;
use utils::prelude::*;
use utils::str::TinyStr8;

/// Solving a linear system of relative positions.
///
/// Assumes there is always a name with only one remaining instruction, so the system can be solved
/// using <https://en.wikipedia.org/wiki/Triangular_matrix#Forward_and_back_substitution>.
#[derive(Clone, Debug)]
pub struct Day07 {
    part1: Vec2<f64>,
    part2: Option<Vec2<f64>>,
}

impl Day07 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let name = parser::tinystr8(u8::is_ascii_uppercase);
        let point = parser::i32().repeat_n(b',').map(Vec2::from);
        let line = parser::parse_tree!(
            (n @ name, " is ") =>> {
                // n = position
                ("at ", position @ point) => ([(n, 1), (n, 0), (n, 0)], position),
                // n - a = delta
                (delta @ point, " from ", a @ name) => ([(n, 1), (a, -1), (n, 0)], delta),
                // 2n - a - b = origin
                ("between ", a @ name, " and ", b @ name) => ([(n, 2), (a, -1), (b, -1)], Vec2::ORIGIN),
            },
        )
        .with_eol();

        let mut indexes = IndexedSet::new();
        let mut instructions = Vec::new();
        for item in line.parse_iterator(input) {
            let (terms, point) = item?;
            let terms = terms.map(|(name, c)| (indexes.intern(name), c));
            instructions.push((terms, point));
        }
        let Some(shovel) = indexes.index_of(&TinyStr8::from_const(b"SHOVEL")) else {
            return Err(InputError::new(input, 0, "expected SHOVEL instruction"));
        };

        let mut name_instructions = vec![ArrayVec::<usize, 3>::new(); indexes.len()];
        for (i, (terms, _)) in instructions.iter().enumerate() {
            for &(n, c) in terms {
                if c != 0 && name_instructions[n].push(i).is_err() {
                    return Err(InputError::new(input, 0, "too many instructions"));
                }
            }
        }

        let mut remaining = name_instructions
            .iter()
            .map(|u| u.len())
            .collect::<Vec<_>>();
        let mut stack = (0..indexes.len())
            .filter(|&n| remaining[n] == 1)
            .collect::<Vec<_>>();
        let mut visited = vec![false; instructions.len()];
        let mut order = Vec::with_capacity(instructions.len());
        while let Some(name) = stack.pop() {
            let Some(&i) = name_instructions[name].iter().find(|&&i| !visited[i]) else {
                continue;
            };
            visited[i] = true;

            let (terms, _) = &instructions[i];
            let j = terms
                .iter()
                .position(|&(n, c)| n == name && c != 0)
                .unwrap();
            order.push((i, j));

            for &(n, c) in terms {
                if c != 0 {
                    remaining[n] -= 1;
                    if remaining[n] == 1 {
                        stack.push(n);
                    }
                }
            }
        }
        if order.len() != instructions.len() {
            return Err(InputError::new(
                input,
                0,
                "expected a valid instruction sequence",
            ));
        }

        // https://en.wikipedia.org/wiki/Triangular_matrix#Forward_and_back_substitution
        let mut locations = vec![Vec2::<f64>::ORIGIN; indexes.len()];
        for (i, j) in order.into_iter().rev() {
            let (terms, point) = instructions[i];

            let mut point = point.cast::<f64>();
            for (n, c) in terms {
                point -= locations[n] * f64::from(c);
            }

            let (name, c) = terms[j];
            locations[name] = point / f64::from(c);
        }

        Ok(Self {
            part1: locations[shovel],
            part2: indexes
                .index_of(&TinyStr8::from_const(b"X"))
                .map(|x| locations[x]),
        })
    }

    #[must_use]
    pub fn part1(&self) -> String {
        format!("{},{}", self.part1.x, self.part1.y)
    }

    #[must_use]
    pub fn part2(&self) -> String {
        let p = self.part2.expect("part 2 requires a location named X");
        format!("{},{}", p.x, p.y)
    }
}

examples!(Day07 -> (&'static str, &'static str) [
    {file: "day07_example0.txt", part1: "10185,13797"},
]);
