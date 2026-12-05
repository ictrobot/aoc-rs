use std::num::NonZeroU32;
use utils::bit::BitIterator;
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
            (b'*', a @ digit) => Button::Multiply(a),
            (b'/', a @ parser::byte_range(b'1'..=b'9')) => {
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
        self.sum_reachable(1_000, 3)
    }

    #[must_use]
    pub fn part2(&self) -> u32 {
        self.sum_reachable(10_000, usize::MAX)
    }

    fn sum_reachable(&self, limit: u32, max_presses: usize) -> u32 {
        let mut seen = [0u64; u16::MAX.div_ceil(64) as usize];
        seen[0] = 1;
        let mut queue = Vec::with_capacity(limit as usize);
        queue.push(0);

        let mut pressed_mask = seen;
        let mut pressed = Vec::with_capacity(limit as usize);

        let mut sum = 0;
        for _ in 0..max_presses {
            if queue.is_empty() {
                break;
            }

            for &button in &self.buttons {
                button.press(&queue, &mut pressed, limit);
                for &value in &pressed {
                    pressed_mask[usize::from(value / 64)] |= 1 << (value % 64);
                }
            }

            queue.clear();

            for (i, (seen, &pressed_mask)) in seen
                .iter_mut()
                .zip(&pressed_mask)
                .take(limit.div_ceil(64) as usize)
                .enumerate()
            {
                for (bit, _) in BitIterator::ones(pressed_mask & !*seen) {
                    let value = i as u32 * 64 + bit;
                    queue.push(value as u16);
                    sum += value;
                }
                *seen = pressed_mask;
            }
        }
        sum
    }
}

impl Button {
    fn press(self, values: &[u16], pressed: &mut Vec<u16>, limit: u32) {
        match self {
            Self::Append(a) => Self::map(values, pressed, limit, |v| v * 10 + a),
            Self::Multiply(a) => Self::map(values, pressed, limit, |v| v * a),
            Self::Divide(a) => {
                // For v < 10,000 and a <= 9, (v * reciprocal) >> 16 = v / a
                let reciprocal = (1u32 << 16).div_ceil(a.get());
                Self::map(values, pressed, limit, |v| (v * reciprocal) >> 16);
            }
            Self::Replace(a, b) => Self::map(values, pressed, limit, |v| {
                let mut pows = 0;
                for pow in [1, 10, 100, 1000] {
                    // Skip leading zeros, using v | 1 so 0 still has 1 digit
                    if v / pow % 10 == a && (v | 1) >= pow {
                        pows += pow;
                    }
                }
                v + b * pows - a * pows
            }),
            Self::Octal => Self::map(values, pressed, limit, |mut v| {
                let mut result = 0;
                let mut pow = 1;
                for _ in 0..4 {
                    result += (v % 8) * pow;
                    v /= 8;
                    pow *= 10;
                }
                result + v * pow
            }),
            Self::Backspace => Self::map(values, pressed, limit, |v| v / 10),
        }
    }

    #[inline]
    fn map(values: &[u16], pressed: &mut Vec<u16>, limit: u32, f: impl Fn(u32) -> u32) {
        let len = values.partition_point(|&v| f(u32::from(v)) < limit);
        pressed.clear();
        pressed.extend(values[..len].iter().map(|&v| f(u32::from(v)) as u16));
    }
}

examples!(Day05 -> (u32, u32) [
    {input: "[9] [*9] [/2] [1->9] [oct] [bksp]", part1: 4268, part2: 35332647},
]);
