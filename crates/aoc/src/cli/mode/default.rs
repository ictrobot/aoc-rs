use crate::cli::{Arguments, UsageError};
use std::env;
use std::error::Error;
use std::io::{IsTerminal, stdout};
use std::time::{Duration, Instant};

#[expect(clippy::print_stdout)]
pub fn main(args: &Arguments) -> Result<(), Box<dyn Error>> {
    if !args.extra_args.is_empty() {
        return Err(UsageError::TooManyArguments.into());
    }

    let puzzles = args.matching_puzzles();
    if puzzles.is_empty() {
        return Err(UsageError::NoSupportedPuzzles.into());
    }

    let use_color = stdout().is_terminal() && env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());

    println!("Puzzle  │ Answer                                                    │ Time      ");
    println!("────────┼───────────────────────────────────────────────────────────┼───────────");
    let mut total = Duration::default();
    for (i, (date, f)) in puzzles.into_iter().enumerate() {
        let year = date.year();
        let day = date.day();

        let input = args
            .read_input(date)
            .map_err(|(path, err)| format!("{year:#} {day:#}: failed to read {path:?}: {err}"))?;

        let start = Instant::now();
        let (part1, part2) = f(&input).map_err(|err| format!("{year:#} {day:#}: {err}"))?;
        let elapsed = start.elapsed();
        total += elapsed;

        // Hack to treat "🎄" as two columns wide
        // ("🎄" is 1 wide in Unicode 8 but 2 wide in Unicode 9+)
        let part1_width = if part1 == "🎄" { 56 } else { 57 };
        let part2_width = if part2 == "🎄" { 56 } else { 57 };

        let (line_start, line_end) = if use_color && i % 2 == 1 {
            ("\x1B[48;5;236m", "\x1B[49m")
        } else {
            ("", "")
        };

        println!(
            "{line_start}{year:#} {day:#} │ {part1:<part1_width$} │ {}{line_end}",
            format_duration(elapsed)
        );
        println!("{line_start}        │ {part2:<part2_width$} │           {line_end}");
    }

    println!("────────┼───────────────────────────────────────────────────────────┼───────────");
    println!(
        "                                                                    │ {}",
        format_duration(total),
    );

    Ok(())
}

fn format_duration(d: Duration) -> String {
    let (unit, multiplier) = if d.as_micros() < 1000 {
        ("µ", 1_000_000.)
    } else {
        ("m", 1_000.)
    };

    let float = d.as_secs_f64() * multiplier;
    let precision = if float < 1000. { 3 } else { 0 };
    format!("{float:7.precision$} {unit}s")
}
