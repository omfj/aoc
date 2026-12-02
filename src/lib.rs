pub mod y2015;
pub mod y2022;
pub mod y2023;
pub mod y2024;
pub mod y2025;
pub mod y2026;

fn read_input(year: u32, day: u32) -> String {
    std::fs::read_to_string(format!("data/inputs/{}/day{:02}.input.txt", year, day)).unwrap_or_else(
        |_| {
            panic!(
                "could not read the input file for year {} day {}",
                year, day
            )
        },
    )
}

pub struct Runner;

impl Runner {
    pub fn run(year: u32, day: u32) {
        let input = read_input(year, day);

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
            _ => println!("No implementation for year {} day {}", year, day),
        }
    }

    pub fn generate(year: u32, day: u32) {
        let day_file = format!("src/y{}/day{:02}.rs", year, day);
        let mod_file = format!("src/y{}/mod.rs", year);
        let lib_file = "src/lib.rs";

        let day_template = format!(
            r##"pub fn part_one(input: &str) -> String {{
    todo!()
}}

pub fn part_two(input: &str) -> String {{
    "".to_string()
}}

#[cfg(test)]
mod tests {{
    use super::*;

    const DATA: &str = r#""#;

    #[test]
    fn part_one_example() {{
        assert_eq!(part_one(DATA), "");
    }}

    #[test]
    fn part_two_example() {{
        assert_eq!(part_two(DATA), "");
    }}
}}
"##,
        );

        if std::path::Path::new(&day_file).exists() {
            eprintln!("Day file {} already exists!", day_file);
            return;
        }

        std::fs::create_dir_all(format!("src/y{}", year)).expect("Failed to create year directory");
        std::fs::write(&day_file, day_template).expect("Failed to write day file");
        println!("Created {}", day_file);

        let mod_entry = format!("pub mod day{:02};", day);
        let mut mod_content = std::fs::read_to_string(&mod_file).unwrap_or_else(|_| String::new());
        if !mod_content.contains(&mod_entry) {
            mod_content.push_str(&format!("{}\n", mod_entry));
            std::fs::write(&mod_file, mod_content).expect("Failed to update mod.rs");
            println!("Updated {}", mod_file);
        }

        let new_match_arm = format!(
            "        ({year}, {day}) => {{\n            run_part(\"Part 1\", || y{year}::day{day:02}::part_one(&input));\n            run_part(\"Part 2\", || y{year}::day{day:02}::part_two(&input));\n        }},"
        );

        let mut lib_content = std::fs::read_to_string(lib_file).expect("Failed to read lib.rs");
        let insertion_marker =
            "        _ => println!(\"No implementation for year {} day {}\", year, day),";
        if let Some(pos) = lib_content.find(insertion_marker) {
            lib_content.insert_str(pos, &format!("{}\n", new_match_arm));
            std::fs::write(lib_file, lib_content).expect("Failed to update lib.rs");
            println!("Updated {}", lib_file);
        } else {
            eprintln!("Could not find insertion marker in lib.rs!");
        }

        println!("Day {:02} setup complete! File created: {}", day, day_file);
    }

    pub fn fetch_input(year: u32, day: u32) {
        let session_token = std::env::var("SESSION_TOKEN")
            .unwrap_or_default()
            .trim()
            .to_string();
        if session_token.is_empty() || session_token.len() != 128 {
            eprintln!("SESSION_TOKEN environment variable is not set or is invalid format.");
            return;
        }

        let url = format!("https://adventofcode.com/{year}/day/{day}/input");

        let agent: ureq::Agent = ureq::Agent::config_builder()
            .max_redirects(0)
            .http_status_as_error(false)
            .build()
            .into();
        let mut response = agent
            .get(&url)
            .header("Cookie", format!("session={}", session_token))
            .header("User-Agent", "aoc (github.com/omfj/aoc)")
            .call()
            .expect("Failed to send request");

        if !response.status().is_success() {
            eprintln!("Failed to fetch input: HTTP {}", response.status());
            return;
        }

        let input = response
            .body_mut()
            .read_to_string()
            .expect("Failed to parse text");

        if input.contains("Puzzle inputs differ by user.") {
            eprintln!("Failed to fetch input: Invalid session token or access denied.");
            return;
        }

        let input_path = format!("data/inputs/{}/day{:02}.input.txt", year, day);
        std::fs::create_dir_all(format!("data/inputs/{}", year))
            .expect("Failed to create input directory");
        std::fs::write(&input_path, input).expect("Failed to write input file");
        println!(
            "Input for year {} day {} saved to {}",
            year, day, input_path
        );
    }
}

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
        println!("{} not implemented", part);
    } else {
        println!("{}: {} ({:?})", part, output, elapsed);
    }
}
