use std::num::NonZeroU32;
use utils::prelude::*;

/// Finding every possible number using a list of operations.
#[derive(Clone, Debug)]
pub struct Day05 {
    buttons: Vec<Button>,
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(NonZeroU32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Day05 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let digit = parser::digit().map(u32::from);
        let label = parser::parse_tree!(
            ("*", a @ digit) => Button::Multiply(a),
            ("/", a @ parser::byte_range(b'1'..=b'9')) => {
                Button::Divide(NonZeroU32::new(u32::from(a - b'0')).unwrap())
            },
            ("oct") => Button::Octal,
            ("bksp") => Button::Backspace,
            (a @ digit) =>> {
                ("->".commit(), b @ digit) => Button::Replace(a, b),
                (parser::noop()) => Button::Append(a),
            },
        );
        let button = label.with_prefix(b'[').with_suffix(b']');

        Ok(Self {
            buttons: button.repeat(b' ', 1).parse_complete(input)?,
        })
    }

    #[must_use]
    pub fn part1(&self) -> u32 {
        self.sum_reachable::<1_000>(3)
    }

    #[must_use]
    pub fn part2(&self) -> u32 {
        self.sum_reachable::<10_000>(usize::MAX)
    }

    fn sum_reachable<const LIMIT: usize>(&self, max_presses: usize) -> u32 {
        let mut seen = [false; LIMIT];
        seen[0] = true;
        let mut values = Vec::with_capacity(LIMIT);
        values.push(0);

        let mut start = 0;
        for _ in 0..max_presses {
            let end = values.len();
            if start == end {
                break;
            }

            for i in start..end {
                let value = values[i];
                for &button in &self.buttons {
                    let next = button.press(value);
                    if (next as usize) < LIMIT && !seen[next as usize] {
                        seen[next as usize] = true;
                        values.push(next);
                    }
                }
            }

            start = end;
        }

        values.into_iter().sum()
    }
}

impl Button {
    fn press(self, value: u32) -> u32 {
        match self {
            Self::Append(a) => value * 10 + a,
            Self::Multiply(a) => value * a,
            Self::Divide(a) => value / a,
            Self::Replace(a, b) => Self::map_digits::<10>(value, |d| if d == a { b } else { d }),
            Self::Octal => Self::map_digits::<8>(value, |d| d),
            Self::Backspace => value / 10,
        }
    }

    fn map_digits<const RADIX: u32>(mut value: u32, f: impl Fn(u32) -> u32) -> u32 {
        let mut result = 0;
        let mut pow = 1;
        loop {
            result += f(value % RADIX) * pow;
            value /= RADIX;
            if value == 0 {
                return result;
            }
            pow *= 10;
        }
    }
}

examples!(Day05 -> (u32, u32) [
    {input: "[9] [*9] [/2] [1->9] [oct] [bksp]", part1: 4268, part2: 35332647},
]);
