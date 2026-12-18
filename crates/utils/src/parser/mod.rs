//! Parser combinator library.

// #[inline(always)] is required to ensure parsers are inlined and optimized with their caller
#![allow(clippy::inline_always)]

mod base;
mod bits;
mod combinator;
mod error;
mod grid;
mod iterator;
mod leaf;
mod macros;
mod number;
mod one_of;
mod simple;
mod then;
mod tinystr;

pub use base::{ErrToken, ParseState, Parser, ParserResult, from_parser_fn};
pub use bits::{bitmask, bitmask_n};
pub use error::ParseError;
pub use grid::grid;
pub use iterator::{ParserIterator, ParserMatchesIterator};
pub use leaf::*;
pub use macros::LiteralPrefix;
pub use number::{
    digit, digits_range, i8, i16, i32, i64, i128, nonzero_i8, nonzero_i16, nonzero_i32,
    nonzero_i64, nonzero_i128, nonzero_u8, nonzero_u16, nonzero_u32, nonzero_u64, nonzero_u128,
    number_range, u8, u16, u32, u64, u128,
};
pub use one_of::one_of;
pub use simple::{
    byte, byte_lut, byte_matching, byte_one_of, byte_range, constant, eof, eol, noop, take_while,
    take_while1,
};
pub use tinystr::{tinystr, tinystr2, tinystr4, tinystr8};

pub use crate::parser_byte_map as byte_map;
pub use crate::parser_digits_range as digits_range;
pub use crate::parser_literal_map as literal_map;
pub use crate::parser_parsable_enum as parsable_enum;
pub use crate::parser_parse_tree as parse_tree;
