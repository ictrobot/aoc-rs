use std::fmt::Write;
use utils::bit::assign_unique;
use utils::hash::IndexedMap;
use utils::prelude::*;
use utils::str::TinyStr8;

/// Inferring labels from intersecting lists.
#[derive(Clone, Debug)]
pub struct Day21 {
    ingredient_foods: IndexedMap<TinyStr8, u64>,
    allergen_foods: Vec<u64>,
}

const MAX_FOODS: usize = 64;
const MAX_ALLERGENS: usize = 64;

impl Day21 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let food = parser::tinystr8(u8::is_ascii_lowercase)
            .repeat(b' ', 1)
            .then(
                parser::take_while1(u8::is_ascii_lowercase)
                    .repeat(", ", 1)
                    .with_prefix(" (contains ")
                    .with_suffix(b')'),
            )
            .with_consumed()
            .with_eol();

        let mut ingredient_foods = IndexedMap::with_capacity(256);
        let mut allergen_foods = IndexedMap::new();
        for (food_id, item) in food.parse_iterator(input).enumerate() {
            let ((ingredient_names, allergen_names), line) = item?;
            if food_id == MAX_FOODS {
                return Err(InputError::new(input, line, "too many foods"));
            }

            let bit = 1u64 << food_id;
            for name in ingredient_names {
                let index = ingredient_foods.intern(name);
                if ingredient_foods[index] & bit != 0 {
                    return Err(InputError::new(input, line, "duplicate ingredient"));
                }
                ingredient_foods[index] |= bit;
            }
            for name in allergen_names {
                let index = allergen_foods.intern(name);
                if index == MAX_ALLERGENS {
                    return Err(InputError::new(input, name, "too many allergens"));
                }
                if allergen_foods[index] & bit != 0 {
                    return Err(InputError::new(input, name, "duplicate allergen"));
                }
                allergen_foods[index] |= bit;
            }
        }
        if ingredient_foods.is_empty() {
            return Err(InputError::new(input, 0, "expected at least one food"));
        }

        let mut allergens = allergen_foods.into_vec();
        allergens.sort_unstable_by_key(|&(name, _)| name);

        Ok(Self {
            ingredient_foods,
            allergen_foods: allergens.into_iter().map(|(_, foods)| foods).collect(),
        })
    }

    #[must_use]
    pub fn part1(&self) -> u32 {
        self.ingredient_foods
            .values()
            .filter(|&&foods| self.allergen_foods.iter().all(|&a| foods & a != a))
            .map(|foods| foods.count_ones())
            .sum()
    }

    #[must_use]
    pub fn part2(&self) -> String {
        let mut possible = vec![0u64; self.ingredient_foods.len()];
        for (allergen, &foods) in self.allergen_foods.iter().enumerate() {
            for (mask, &present) in possible.iter_mut().zip(self.ingredient_foods.values()) {
                if present & foods == foods {
                    *mask |= 1 << allergen;
                }
            }
        }

        let mut dangerous = vec![None; self.allergen_foods.len()];
        let count = assign_unique(&mut possible, |ingredient, allergen| {
            dangerous[allergen as usize] = self.ingredient_foods.key_of(ingredient);
        });
        assert_eq!(
            count,
            Some(self.allergen_foods.len()),
            "no solution found: allergens can't be uniquely assigned"
        );

        dangerous
            .into_iter()
            .flatten()
            .fold(String::new(), |mut acc, name| {
                if !acc.is_empty() {
                    acc.push(',');
                }
                write!(&mut acc, "{name}").unwrap();
                acc
            })
    }
}

examples!(Day21 -> (u32, &'static str) [
    {file: "day21_example0.txt", part1: 5, part2: "mxmxvkd,sqjhc,fvjkl"},
]);
