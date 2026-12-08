use core::fmt;
use std::{
    env, fs,
    path::Path,
    println,
    time::{Duration, Instant},
};

#[derive(Debug)]
pub enum AocError {
    Allsorts,
    BadArgs(String),
    NoSolution { year: u16, day: u8 },
}

struct Report {
    part1: String,
    part2: String,
    part1_time: Duration,
    part2_time: Duration,
    parse_time: Duration,
    total_time: Duration,
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Part 1: {} ({:?}), Part 2: {} ({:?}), Parsed: ({:?}), Total: ({:?})",
            self.part1,
            self.part1_time,
            self.part2,
            self.part2_time,
            self.parse_time,
            self.total_time
        )
    }
}

macro_rules! solutions {
    ($($year:literal => { $($day:literal => $module:ident),* $(,)? }),* $(,)?) => {
        $($( pub mod $module; )*)*

        fn run(year: u16, day: u8, input: &str) -> Result<Report, AocError> {
            match (year, day) {
                $($(
                    ($year, $day) => {
                        use crate::$module::{parse, part1, part2};
                        let start = Instant::now();
                        let parsed_input = parse(input);
                        let after_parsed_input = Instant::now();
                        let part1_answer = part1(&parsed_input);
                        let after_part1 = Instant::now();
                        let part2_answer = part2(&parsed_input);
                        let after_part2 = Instant::now();

                        Ok(Report {
                            part1: part1_answer.to_string(),
                            part2: part2_answer.to_string(),
                            part1_time: after_part1 - after_parsed_input,
                            part2_time: after_part2-after_part1,
                            parse_time: after_parsed_input - start,
                            total_time: after_part2 - start
                        })
                    }
                )*)*
                _ => Err(AocError::NoSolution {year, day})
            }
        }
    };
}

// TODO: Fix previous solutions up
solutions! {
    2026 => {
        1 => year2026day01,
        2 => year2026day02,
        3 => year2026day03,
    },
}

fn parse_args() -> Result<(u16, u8), AocError> {
    let usage = || AocError::BadArgs("usage: cargo run -- <year> <day>".to_owned());
    let args: Vec<String> = env::args().skip(1).collect();

    match args.as_slice() {
        [year, day] => Ok((
            year.parse().map_err(|_| usage())?,
            day.parse().map_err(|_| usage())?,
        )),
        _ => Err(usage()),
    }
}

fn main() -> Result<(), AocError> {
    let (year, day) = parse_args()?;
    let input = get_input(year, day)?;
    let report = run(year, day, &input)?;
    println!("{year}-{day:02}  {report}");
    Ok(())
}

fn get_input(year: u16, day: u8) -> Result<String, AocError> {
    let path_string = format!("./inputs/{year}/{day:0>2}.txt");
    let path = Path::new(&path_string);
    let result = fs::read_to_string(path).map(|s| s.trim().to_owned());
    result.map_err(|_e| AocError::Allsorts)
}
