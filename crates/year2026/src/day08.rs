use utils::prelude::*;

/// Extracting passwords from a repeating pattern.
#[derive(Clone, Debug)]
pub struct Day08<'a> {
    seed: &'a [u8],
    start: u64,
    length: u32,
}

impl<'a> Day08<'a> {
    pub fn new(input: &'a str, _: InputType) -> Result<Self, InputError> {
        let (seed, start, length) = parser::take_while1(u8::is_ascii_lowercase)
            .map_res(|s| {
                if s.len() < 2 {
                    return Err("expected at least two seed letters");
                }
                Ok(s)
            })
            .with_prefix("Seed: ")
            .with_eol()
            .then(
                parser::nonzero_u32()
                    .map(|n| u64::from(n.get()) - 1)
                    .with_prefix("Password start: ")
                    .with_eol(),
            )
            .then(parser::u32().with_prefix("Password length: ").with_eol())
            .parse_complete(input)?;

        Ok(Self {
            seed,
            start,
            length,
        })
    }

    #[must_use]
    pub fn part1(&self) -> String {
        self.password(self.start)
    }

    #[must_use]
    pub fn part2(&self) -> String {
        self.password(self.start + 100_000_000_000_000)
    }

    fn password(&self, start: u64) -> String {
        let seed_len = self.seed.len() as u64;
        let mut password = String::with_capacity(self.length as usize);
        for mut index in start..start + u64::from(self.length) {
            while index >= seed_len {
                // Step n starts at offset n * (n - 1) / 2 after the seed and is copied from
                // n - 1..=2 * n - 2 reversed
                let offset = index - seed_len;
                let step = (8 * offset + 1).isqrt().div_ceil(2);
                let step_start = step * (step - 1) / 2;
                index = (2 * step - 2) - (offset - step_start);
            }
            password.push(char::from(self.seed[index as usize]));
        }
        password
    }
}

examples!(Day08<'_> -> (&'static str, &'static str) [
    {
        input: "Seed: abcde\nPassword start: 60\nPassword length: 8",
        part1: "dceacbed",
        part2: "edebcaac"
    },
]);
