use crate::grid::Grid;
use crate::parser::then::Then2;
use crate::parser::{ParseError, ParseState, Parser, ParserResult, eol};
use std::iter::repeat_n;

#[derive(Copy, Clone)]
pub struct GridParser<P, T> {
    pub(super) parser: P,
    pub(super) padding: usize,
    pub(super) default_value: T,
}
impl<'i, P: Parser<'i, Output = T>, T: Clone> Parser<'i> for GridParser<P, T> {
    type Output = Grid<T>;
    type Then<N: Parser<'i>> = Then2<Self, N>;

    #[inline(always)]
    fn parse_ctx(
        &self,
        mut input: &'i [u8],
        state: &mut ParseState<'i>,
        commit: &mut bool,
        _: bool,
    ) -> ParserResult<'i, Self::Output> {
        let mut data = Vec::new();
        let (mut rows, mut cols) = (0, 0);

        let mut input_before_eol = input;
        loop {
            let mut c = 0;

            if rows > 0
                && let Some((row, remaining)) = input.split_at_checked(cols)
                && let Some(items) = self.parser.try_bytes(row)
            {
                data.extend(items);
                input = remaining;
                c = cols;
            }

            let token = loop {
                let (v, remaining) = match self.parser.parse_ctx(input, state, commit, false) {
                    Ok(v) => v,
                    Err(t) => break t,
                };
                if rows > 0 && c == cols {
                    return Err(state.error(ParseError::Expected("newline"), input));
                }

                data.push(v);
                input = remaining;
                c += 1;
            };

            if rows == 0 {
                if c == 0 {
                    return Err(token);
                }
                cols = c;

                if self.padding > 0 {
                    // Add the initial padding rows + padding for the start of the current row
                    let start = self.padding * (cols + 2 * self.padding) + self.padding;
                    data.splice(0..0, repeat_n(self.default_value.clone(), start));
                }
            } else if c == 0 {
                break;
            } else if c < cols {
                return Err(token);
            }
            rows += 1;

            // Add padding for the end of the current row, and the start of the next row
            data.resize(data.len() + 2 * self.padding, self.default_value.clone());

            input_before_eol = input;
            match eol().parse_ctx(input, state, commit, false) {
                Ok(((), remaining)) => input = remaining,
                Err(_) => break,
            }
        }

        // Add final padding rows, minus the already added padding for the start of a row
        let padded_cols = cols + 2 * self.padding;
        let padded_rows = rows + 2 * self.padding;
        data.resize(
            data.len() + padded_cols * self.padding - self.padding,
            self.default_value.clone(),
        );

        Ok(((padded_rows, padded_cols, data), input_before_eol))
    }
}

/// [`Parser`] for a 2D grid.
///
/// This is useful when the grid is only part of the input and needs combining with other parsers,
/// or when items are wider than one byte. [`grid::parse`](crate::grid::parse) should be preferred
/// when the grid is the entire input, and will usually be faster.
///
/// The provided parser must not match `'\r'` or `'\n'`.
/// Using a parser that implements [`try_bytes`](Parser::try_bytes), such as
/// [`byte_one_of`](super::byte_one_of), is recommended where possible to enable vectorization.
///
/// Returns (number of rows, number of columns, data) on success.
///
/// # Examples
/// ```
/// # use utils::parser::{self, Parser};
/// let parser = parser::grid(parser::byte_map!(b'.' => false, b'#' => true), 1, true);
/// assert_eq!(
///     parser.parse_first("#.\n.#\n\nabc").unwrap(),
///     ((4, 4, vec![
///         true, true, true, true,
///         true, true, false, true,
///         true, false, true, true,
///         true, true, true, true,
///     ]), &b"\n\nabc"[..])
/// );
/// assert!(parser.parse_complete("#.\n.##").is_err());
/// ```
///
/// ```
/// # use utils::parser::{self, Parser};
/// let parser = parser::grid(parser::u8().with_prefix(b'[').with_suffix(b']'), 0, 0);
/// assert_eq!(
///     parser.parse_complete("[1][2][3]\n[4][5][6]").unwrap(),
///     (2, 3, vec![1, 2, 3, 4, 5, 6]),
/// );
/// assert_eq!(
///     parser.parse_first("[1][2]\n[3][4] abc").unwrap(),
///     ((2, 2, vec![1, 2, 3, 4]), &b" abc"[..]),
/// );
/// ```
#[inline]
pub fn grid<P, T: Clone>(parser: P, padding: usize, default_value: T) -> GridParser<P, T> {
    GridParser {
        parser,
        padding,
        default_value,
    }
}
