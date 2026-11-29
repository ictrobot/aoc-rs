use crate::cli::{Arguments, UsageError};
use std::error::Error;
use std::fs;
use std::io::ErrorKind;

#[expect(clippy::print_stdout)]
pub fn main(args: &Arguments) -> Result<(), Box<dyn Error>> {
    if !args.extra_args.is_empty() {
        return Err(UsageError::TooManyArguments.into());
    }

    let puzzles = args.matching_puzzles();
    if puzzles.is_empty() {
        return Err(UsageError::NoSupportedPuzzles.into());
    }

    for (date, f) in puzzles {
        let year = date.year();
        let day = date.day();

        let input = args
            .read_input(date)
            .map_err(|(path, err)| format!("{year:#} {day:#}: failed to read {path:?}: {err}"))?;
        let (part1, part2) = f(&input).map_err(|err| format!("{year:#} {day:#}: {err}"))?;

        for (part, answer) in [(1, part1), (2, part2)] {
            if part == 2 && answer == "🎄" {
                continue;
            }

            let mut path = args.inputs_dir();
            path.push(format!("year{year:#}"));
            path.push(format!("day{day:#}-part{part}.txt"));
            let name = path.display();

            match fs::read_to_string(&path) {
                Ok(saved) if saved == answer => {}
                Ok(saved) => {
                    return Err(format!(
                        "{year:#} {day:#}: part {part} answer {answer:?} doesn't match {saved:?} saved in {name}"
                    )
                    .into());
                }
                Err(err) if err.kind() == ErrorKind::NotFound => {
                    fs::write(&path, &answer).map_err(|err| {
                        format!("{year:#} {day:#}: failed to write {name}: {err}")
                    })?;
                    println!("{year:#} {day:#}: saved part {part} answer {answer} to {name}");
                }
                Err(err) => {
                    return Err(format!("{year:#} {day:#}: failed to read {name}: {err}").into());
                }
            }
        }
    }

    Ok(())
}
