#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "unsafe"), forbid(unsafe_code))]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss
)]

utils::year!(2026 => year2026, ${
    1 => day01::Day01,
    2 => day02::Day02,
    3 => day03::Day03,
    4 => day04::Day04,
    5 => day05::Day05,
    6 => day06::Day06,
    7 => day07::Day07,
    8 => day08::Day08<'_>,
    9 => day09::Day09,
    10 => day10::Day10,
    11 => day11::Day11,
    12 => day12::Day12,
});
