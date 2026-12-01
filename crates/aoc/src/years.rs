//! Implementation for [`all_puzzles!`](crate::all_puzzles!).
//!
//! Each of the year crates is re-exported below if the corresponding feature is enabled, or a
//! placeholder crate with the [`utils::puzzles_noop!`] no-op `puzzles!` macro if it is not.
//! The `puzzles!` macros are then chained together by [`all_puzzles!`](crate::all_puzzles!).
//!
//! This main advantage of this approach over passing `#[cfg(feature = ?)]` attributes to the
//! callback is that it prevents disabled years from being expanded at all, which should speed up
//! compilation.
//!
//! Running `cargo xtask update` will automatically update the list of re-exports.

// xtask update re-exports
#[cfg(not(feature = "year2015"))]
pub mod year2015 {
    pub use ::utils::puzzles_noop as puzzles;
}
#[cfg(not(feature = "year2016"))]
pub mod year2016 {
    pub use ::utils::puzzles_noop as puzzles;
}
#[cfg(not(feature = "year2017"))]
pub mod year2017 {
    pub use ::utils::puzzles_noop as puzzles;
}
#[cfg(not(feature = "year2018"))]
pub mod year2018 {
    pub use ::utils::puzzles_noop as puzzles;
}
#[cfg(not(feature = "year2019"))]
pub mod year2019 {
    pub use ::utils::puzzles_noop as puzzles;
}
#[cfg(not(feature = "year2020"))]
pub mod year2020 {
    pub use ::utils::puzzles_noop as puzzles;
}
#[cfg(not(feature = "year2021"))]
pub mod year2021 {
    pub use ::utils::puzzles_noop as puzzles;
}
#[cfg(not(feature = "year2024"))]
pub mod year2024 {
    pub use ::utils::puzzles_noop as puzzles;
}
#[cfg(not(feature = "year2025"))]
pub mod year2025 {
    pub use ::utils::puzzles_noop as puzzles;
}
#[cfg(not(feature = "year2026"))]
pub mod year2026 {
    pub use ::utils::puzzles_noop as puzzles;
}
#[cfg(feature = "year2015")]
pub use ::year2015;
#[cfg(feature = "year2016")]
pub use ::year2016;
#[cfg(feature = "year2017")]
pub use ::year2017;
#[cfg(feature = "year2018")]
pub use ::year2018;
#[cfg(feature = "year2019")]
pub use ::year2019;
#[cfg(feature = "year2020")]
pub use ::year2020;
#[cfg(feature = "year2021")]
pub use ::year2021;
#[cfg(feature = "year2024")]
pub use ::year2024;
#[cfg(feature = "year2025")]
pub use ::year2025;
#[cfg(feature = "year2026")]
pub use ::year2026;

/// Macro which invokes a callback macro with a list of all implemented puzzle solutions.
///
/// This macro chains `puzzles!` macros in the re-exported year modules. The callback macro will be
/// called once with all the solutions, which makes it easy to generate match statements or arrays.
///
/// Running `cargo xtask update` will automatically update the chain of year macros.
///
/// # Examples
///
/// Simple `main` function to run all examples:
///
/// ```
/// # use aoc::all_puzzles;
/// # use utils::PuzzleExamples;
/// # use utils::input::InputType;
/// #
/// macro_rules! callback {
///     ($(
///         $y:literal => $year:ident{$(
///             $d:literal => $day:ident,
///         )*}
///     )*) => {$($(
///         println!("{} {}", $y, $d);
///         for (input_str, p1, p2) in aoc::$year::$day::EXAMPLES {
///             let solution = aoc::$year::$day::new(input_str, InputType::Example).unwrap();
///             println!("  parse({input_str}) = {solution:?}");
///             if (p1.is_some()) { println!("  part1(...) = {}", solution.part1()); }
///             if (p2.is_some()) { println!("  part2(...) = {}", solution.part2()); }
///         }
///     )*)*};
/// }
/// all_puzzles!(callback);
/// ```
///
/// Generating a match statement:
///
/// ```
/// # use aoc::all_puzzles;
/// # use utils::date::Date;
/// # use utils::{PuzzleExamples, PuzzleDate};
/// #
/// fn example_count(date: Date) -> Option<usize> {
///     macro_rules! callback {
///         ($(
///             $y:literal => $year:ident{$(
///                 $d:literal => $day:ident,
///             )*}
///         )*) => {
///             match date {
///                 $($(
///                     aoc::$year::$day::DATE => Some(aoc::$year::$day::EXAMPLES.len()),
///                 )*)*
///                 _ => None,
///             }
///         };
///     }
///     all_puzzles!{callback}
/// }
/// ```
#[macro_export]
macro_rules! all_puzzles {
    ($callback:path $(,$arg:tt)*$(,)?) => {
        $crate::utils::puzzles_noop!{
            [
                // xtask update all_puzzles
                $crate::year2015::puzzles,
                $crate::year2016::puzzles,
                $crate::year2017::puzzles,
                $crate::year2018::puzzles,
                $crate::year2019::puzzles,
                $crate::year2020::puzzles,
                $crate::year2021::puzzles,
                $crate::year2024::puzzles,
                $crate::year2025::puzzles,
                $crate::year2026::puzzles,

                $callback
            ]
            $($arg)*
        }
    };
}
