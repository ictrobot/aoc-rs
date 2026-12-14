use utils::prelude::*;

/// Applying conditional instructions to every number.
#[derive(Clone, Debug)]
pub struct Day11 {
    instructions: Vec<(Operation, Option<Condition>)>,
}

#[derive(Copy, Clone, Debug)]
enum Operation {
    Add(i64),
    SubFrom(i64),
}

#[derive(Copy, Clone, Debug)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

impl Day11 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let op = parser::parse_tree!(
            ("acc = ") =>> {
                ("acc + ", x @ parser::i64()) => Operation::Add(x),
                (x @ parser::i64(), " - acc") => Operation::SubFrom(x),
            },
        );
        let cond = parser::parse_tree!(
            (" if acc ") =>> {
                ("< ", y @ parser::i64()) => Condition::LessThan(y),
                ("> ", y @ parser::i64()) => Condition::GreaterThan(y),
            },
        );

        Ok(Self {
            instructions: op.then(cond.optional()).parse_lines(input)?,
        })
    }

    #[must_use]
    pub fn part1(&self) -> i64 {
        let mut acc = 2026;
        for (op, cond) in &self.instructions {
            if cond.is_none_or(|c| c.matches(acc)) {
                acc = op.apply(acc);
            }
        }
        acc
    }

    #[must_use]
    pub fn part2(&self) -> i64 {
        let mut limit = 2026;
        for &(Operation::Add(x) | Operation::SubFrom(x), _) in &self.instructions {
            limit += x.abs();
        }

        let mut changes = vec![(-limit, 1), (limit + 1, -1)];
        for &(op, cond) in &self.instructions {
            let mut total = 0;
            for (acc, delta) in &mut changes {
                if cond.is_none_or(|c| c.matches(*acc)) {
                    total += *delta;
                    (*acc, *delta) = op.apply_change(*acc, *delta);
                }
            }

            let boundary = match cond {
                None => continue,
                Some(Condition::LessThan(y)) => y,
                Some(Condition::GreaterThan(y)) => y + 1,
            };
            changes.push((boundary, total));
            changes.push(op.apply_change(boundary, -total));
        }

        changes
            .iter()
            .filter(|&&(acc, _)| acc <= 2026)
            .map(|&(_, delta)| delta)
            .sum()
    }
}

impl Operation {
    fn apply(self, acc: i64) -> i64 {
        match self {
            Operation::Add(x) => acc + x,
            Operation::SubFrom(x) => x - acc,
        }
    }

    fn apply_change(self, acc: i64, delta: i64) -> (i64, i64) {
        match self {
            Operation::Add(x) => (acc + x, delta),
            Operation::SubFrom(x) => (x - acc + 1, -delta),
        }
    }
}

impl Condition {
    fn matches(self, acc: i64) -> bool {
        match self {
            Condition::LessThan(y) => acc < y,
            Condition::GreaterThan(y) => acc > y,
        }
    }
}

examples!(Day11 -> (i64, i64) [
    {file: "day11_example0.txt", part1: 3545, part2: 40},
]);
