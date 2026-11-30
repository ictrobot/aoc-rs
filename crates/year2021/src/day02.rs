use utils::prelude::*;

/// Following movement commands.
#[derive(Clone, Debug)]
pub struct Day02 {
    part1: i32,
    part2: i32,
}

parser::parsable_enum! {
    enum Direction {
        "forward" => Forward,
        "down" => Down,
        "up" => Up,
    }
}

impl Day02 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let commands = Direction::PARSER
            .with_suffix(b' ')
            .then(parser::digit().map(i32::from))
            .with_eol()
            .parse_iterator(input);

        let (mut horizontal, mut part1_depth) = (0, 0);
        let (mut part2_depth, mut aim) = (0, 0);
        for item in commands {
            let (direction, value) = item?;
            match direction {
                Direction::Forward => {
                    horizontal += value;
                    part2_depth += value * aim;
                }
                Direction::Down => {
                    part1_depth += value;
                    aim += value;
                }
                Direction::Up => {
                    part1_depth -= value;
                    aim -= value;
                }
            }
        }

        Ok(Self {
            part1: horizontal * part1_depth,
            part2: horizontal * part2_depth,
        })
    }

    #[must_use]
    pub fn part1(&self) -> i32 {
        self.part1
    }

    #[must_use]
    pub fn part2(&self) -> i32 {
        self.part2
    }
}

examples!(Day02 -> (i32, i32) [
    {input: "forward 5\ndown 5\nforward 8\nup 3\ndown 8\nforward 2", part1: 150, part2: 900},
]);
