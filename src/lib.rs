pub mod utils;
pub mod y2015;
pub mod y2022;
pub mod y2023;
pub mod y2024;
pub mod y2025;
pub mod y2026;

use anyhow::Context;
use colored::Colorize;
use std::fs;

/// Read the input file for a given year and day.
fn read_input(year: u32, day: u32) -> anyhow::Result<String> {
    let input = fs::read_to_string(format!("data/inputs/{}/day{:02}.input.txt", year, day))
        .context(format!(
            "could not read the input file for year {} day {}",
            year, day
        ))?;
    Ok(input)
}

/// Run the solution for a given year and day.
pub fn run(year: u32, day: u32) -> anyhow::Result<()> {
    let input = read_input(year, day)?;

    println!(
        "{}",
        format!("Advent of Code {year} | Day {day:02}")
            .bold()
            .cyan()
    );

    match (year, day) {
        // Advent of Code 2015
        (2015, 1) => y2015::day01::Day01::new(input).run(),
        (2015, 2) => y2015::day02::Day02::new(input).run(),
        (2015, 3) => y2015::day03::Day03::new(input).run(),
        (2015, 4) => y2015::day04::Day04::new(input).run(),
        (2015, 5) => y2015::day05::Day05::new(input).run(),
        (2015, 6) => y2015::day06::Day06::new(input).run(),
        // Advent of Code 2022
        (2022, 1) => y2022::day01::Day01::new(input).run(),
        (2022, 2) => y2022::day02::Day02::new(input).run(),
        (2022, 3) => y2022::day03::Day03::new(input).run(),
        (2022, 4) => y2022::day04::Day04::new(input).run(),
        (2022, 5) => y2022::day05::Day05::new(input).run(),
        (2022, 6) => y2022::day06::Day06::new(input).run(),
        // Advent of Code 2023
        (2023, 1) => y2023::day01::Day01::new(input).run(),
        (2023, 2) => y2023::day02::Day02::new(input).run(),
        // Advent of Code 2024
        (2024, 1) => y2024::day01::Day01::new(input).run(),
        (2024, 2) => y2024::day02::Day02::new(input).run(),
        (2024, 3) => y2024::day03::Day03::new(input).run(),
        (2024, 4) => y2024::day04::Day04::new(input).run(),
        (2024, 5) => y2024::day05::Day05::new(input).run(),
        (2024, 6) => y2024::day06::Day06::new(input).run(),
        (2024, 7) => y2024::day07::Day07::new(input).run(),
        (2024, 8) => y2024::day08::Day08::new(input).run(),
        (2024, 9) => y2024::day09::Day09::new(input).run(),
        (2024, 10) => y2024::day10::Day10::new(input).run(),
        (2024, 11) => y2024::day11::Day11::new(input).run(),
        (2024, 12) => y2024::day12::Day12::new(input).run(),
        (2024, 13) => y2024::day13::Day13::new(input).run(),
        (2024, 14) => y2024::day14::Day14::new(input).run(),
        (2024, 15) => y2024::day15::Day15::new(input).run(),
        (2024, 16) => y2024::day16::Day16::new(input).run(),
        (2024, 17) => y2024::day17::Day17::new(input).run(),
        (2024, 18) => y2024::day18::Day18::new(input).run(),
        (2024, 19) => y2024::day19::Day19::new(input).run(),
        (2024, 20) => y2024::day20::Day20::new(input).run(),
        (2024, 21) => y2024::day21::Day21::new(input).run(),
        (2024, 22) => y2024::day22::Day22::new(input).run(),
        (2024, 23) => y2024::day23::Day23::new(input).run(),
        (2015, 7) => y2015::day07::Day07::new(input).run(),
        (2015, 8) => y2015::day08::Day08::new(input).run(),
        (2024, 24) => y2024::day24::Day24::new(input).run(),
        (2024, 25) => y2024::day25::Day25::new(input).run(),
        // Advent of Code 2025
        (2025, 1) => y2025::day01::Day01::new(input).run(),
        (2025, 2) => y2025::day02::Day02::new(input).run(),
        (2025, 3) => y2025::day03::Day03::new(input).run(),
        (2025, 4) => y2025::day04::Day04::new(input).run(),
        (2025, 5) => y2025::day05::Day05::new(input).run(),
        (2025, 6) => y2025::day06::Day06::new(input).run(),
        (2025, 7) => y2025::day07::Day07::new(input).run(),
        (2025, 8) => y2025::day08::Day08::new(input).run(),
        (2025, 9) => y2025::day09::Day09::new(input).run(),
        (2025, 10) => y2025::day10::Day10::new(input).run(),
        (2025, 11) => y2025::day11::Day11::new(input).run(),
        (2025, 12) => y2025::day12::Day12::new(input).run(),
        // Advent of Code 2026
        (2026, 1) => {
            run_part("Part 1", || y2026::day01::part_one(&input));
            run_part("Part 2", || y2026::day01::part_two(&input));
        }
        (2026, 2) => {
            run_part("Part 1", || y2026::day02::part_one(&input));
            run_part("Part 2", || y2026::day02::part_two(&input));
        }
        (2026, 3) => {
            run_part("Part 1", || y2026::day03::part_one(&input));
            run_part("Part 2", || y2026::day03::part_two(&input));
        }
        (2026, 4) => {
            run_part("Part 1", || y2026::day04::part_one(&input));
            run_part("Part 2", || y2026::day04::part_two(&input));
        }
        (2026, 5) => {
            run_part("Part 1", || y2026::day05::part_one(&input));
            run_part("Part 2", || y2026::day05::part_two(&input));
        }
        // -- marker --
        // Marker used to programmatically insert new match arms for new days.
        _ => println!("No implementation for year {year} day {day}"),
    }

    Ok(())
}

const LIB_RS: &str = "src/lib.rs";

/// Generate a new day file and runner for each part in [`run`]
/// for a given year and day.
pub fn generate(year: u32, day: u32) -> anyhow::Result<()> {
    let day_file = format!("src/y{year}/day{day:02}.rs");
    let mod_file = format!("src/y{year}/mod.rs");

    // Template for the new day file with placeholders for both parts and tests.
    let day_template = r##"pub fn part_one(input: &str) -> String {
    todo!()
}

pub fn part_two(input: &str) -> String {
    "".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = r#""#;

    #[test]
    fn part_one_example() {
        assert_eq!(part_one(DATA), "");
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two(DATA), "");
    }
}
"##;

    if std::path::Path::new(&day_file).exists() {
        anyhow::bail!("Solution file for year {year} day {day:02} already exists: {day_file}");
    }

    let mod_entry = format!("pub mod day{day:02};");
    let mut mod_content = fs::read_to_string(&mod_file).unwrap_or_default();
    let mut lib_content = fs::read_to_string(LIB_RS)?;
    let insertion_marker = "        // -- marker --";
    let pos = lib_content
        .find(insertion_marker)
        .context("could not find insertion marker in src/lib.rs")?;

    println!(
        "{}",
        format!("Generated {year} | Day {day:02}").bold().cyan()
    );

    fs::create_dir_all(format!("src/y{year}")).context("failed to create year folder")?;
    fs::write(&day_file, day_template).context("failed to write day file")?;

    println!("  {}  {day_file}", "created".green());

    if !mod_content.contains(&mod_entry) {
        mod_content.push_str(&format!("{mod_entry}\n"));
        fs::write(&mod_file, mod_content).context("could not update mod.rs")?;
        println!("  {}  {mod_file}", "updated".blue());
    }

    let new_match_arm = format!(
            "        ({year}, {day}) => {{\n            run_part(\"Part 1\", || y{year}::day{day:02}::part_one(&input));\n            run_part(\"Part 2\", || y{year}::day{day:02}::part_two(&input));\n        }}"
        );

    lib_content.insert_str(pos, &format!("{new_match_arm}\n"));
    fs::write(LIB_RS, lib_content)?;
    println!("  {}  {LIB_RS}", "updated".blue());

    Ok(())
}

const ADVENT_OF_CODE_URL: &str = "https://adventofcode.com";
const USER_AGENT: &str = "aoc (github.com/omfj/aoc)";
const SESSION_TOKEN_ENV: &str = "SESSION_TOKEN";

/// Fetch the input for a given year and day from the Advent of Code website.
/// Insert the input into the appropriate file in `data/inputs/{year}/day{day}.input.txt`.
pub fn fetch(year: u32, day: u32) -> anyhow::Result<()> {
    let input_path = format!("data/inputs/{year}/day{day:02}.input.txt");
    let session_token = std::env::var(SESSION_TOKEN_ENV)
        .unwrap_or_default()
        .trim()
        .to_string();
    if session_token.is_empty() || session_token.len() != 128 {
        anyhow::bail!("{SESSION_TOKEN_ENV} environment variable is not set or is invalid format.");
    }

    let url = format!("{ADVENT_OF_CODE_URL}/{year}/day/{day}/input");

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .get(&url)
        .header("Cookie", format!("session={session_token}"))
        .header("User-Agent", USER_AGENT)
        .call()?;

    if !response.status().is_success() {
        anyhow::bail!("Failed to fetch input: HTTP {}", response.status());
    }

    let input = response.body_mut().read_to_string()?;

    if input.contains("Puzzle inputs differ by user.") {
        anyhow::bail!("Failed to fetch input: Invalid session token or access denied.");
    }

    fs::create_dir_all(format!("data/inputs/{year}")).context("failed to create inputs folder")?;
    fs::write(&input_path, input).context("failed to write input file")?;

    println!("{}", format!("Fetched {year} | Day {day:02}").bold().cyan());
    println!("  {}    {input_path}", "saved".green());

    Ok(())
}

/// Old trait used for running Advent of Code days.
///
/// This is no longer used, but is kept because I don't want to break existing code that
/// already uses it. Might be removed in the future.
pub trait AdventDay {
    fn new(input: String) -> Self;
    fn part_one(&self) -> String;
    fn part_two(&self) -> String;
    fn run(&self) {
        run_part("Part 1", || self.part_one());
        run_part("Part 2", || self.part_two());
    }
}

/// Run a part of the solution and print the result along with the elapsed time.
///
/// A part can return anything that implements `std::fmt::Display`.
///
/// If the part is not implemented, it will print a message indicating that.
fn run_part<T>(part: &str, f: impl FnOnce() -> T)
where
    T: std::fmt::Display,
{
    let start = std::time::Instant::now();
    let output = f().to_string();
    let elapsed = start.elapsed();

    if output.is_empty() {
        println!("  {}  {}", part.bold(), "not implemented".yellow());
    } else {
        let mut lines = output.lines();
        println!(
            "  {}  {}  {}",
            part.bold(),
            lines.next().unwrap_or_default().green(),
            format!("({elapsed:?})").dimmed()
        );
        for line in lines {
            println!("          {line}");
        }
    }
}
