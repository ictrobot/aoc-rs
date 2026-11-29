use utils::hash::FastMap;
use utils::number::{chinese_remainder, mod_pow};
use utils::prelude::*;

/// Finding the shared secret of a key exchange.
///
/// The handshake is Diffie-Hellman key exchange, so finding the loop size is a discrete logarithm.
/// See <https://en.wikipedia.org/wiki/Pohlig%E2%80%93Hellman_algorithm>, which splits it into a
/// smaller logarithm for each prime factor of `MODULUS - 1`, and
/// <https://en.wikipedia.org/wiki/Baby-step_giant-step>, which finds each one in around
/// `sqrt(factor)` steps.
#[derive(Clone, Debug)]
pub struct Day25 {
    card_public_key: u64,
    door_public_key: u64,
}

const MODULUS: u64 = 20_201_227;
const ORDER: u64 = MODULUS - 1;
const ORDER_FACTORS: [u64; 4] = [2, 3, 29, 116_099];
const _: () = {
    let [a, b, c, d] = ORDER_FACTORS;
    assert!(a * b * c * d == ORDER);
};

// 7 is a primitive root, so its powers cycle through every value in 1..MODULUS
const SUBJECT_NUMBER: u64 = 7;

impl Day25 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let [card_public_key, door_public_key] = parser::number_range(1..=ORDER)
            .repeat_n(parser::eol())
            .parse_complete(input)?;

        Ok(Self {
            card_public_key,
            door_public_key,
        })
    }

    #[must_use]
    pub fn part1(&self) -> u64 {
        let loop_size = Self::pohlig_hellman(SUBJECT_NUMBER, self.card_public_key);
        mod_pow(self.door_public_key, loop_size, MODULUS)
    }

    #[must_use]
    pub fn part2(&self) -> &'static str {
        "🎄"
    }

    // https://en.wikipedia.org/wiki/Pohlig%E2%80%93Hellman_algorithm#The_general_algorithm
    fn pohlig_hellman(g: u64, h: u64) -> u64 {
        let x = ORDER_FACTORS.map(|p_i| {
            let g_i = mod_pow(g, ORDER / p_i, MODULUS);
            let h_i = mod_pow(h, ORDER / p_i, MODULUS);

            // x_i can be found using baby_step_giant_step instead of the prime-power algorithm as
            // the factors are distinct primes
            Self::baby_step_giant_step(g_i, h_i, p_i).cast_signed()
        });

        chinese_remainder(x, ORDER_FACTORS.map(u64::cast_signed))
            .expect("factors are coprime")
            .cast_unsigned()
    }

    // https://en.wikipedia.org/wiki/Baby-step_giant-step#The_algorithm
    fn baby_step_giant_step(alpha: u64, beta: u64, n: u64) -> u64 {
        let m = (n - 1).isqrt() + 1;

        let mut table = FastMap::with_capacity(m as usize);
        let mut alpha_j = 1;
        for j in 0..m {
            table.insert(alpha_j, j);
            alpha_j = alpha_j * alpha % MODULUS;
        }

        let alpha_inv_m = mod_pow(alpha, n - m, MODULUS);

        let mut gamma = beta;
        for i in 0..m {
            if let Some(&j) = table.get(&gamma) {
                return i * m + j;
            }
            gamma = gamma * alpha_inv_m % MODULUS;
        }

        unreachable!("beta is a power of alpha");
    }
}

examples!(Day25 -> (u64, &'static str) [
    {input: "5764801\n17807724", part1: 14897079},
]);
