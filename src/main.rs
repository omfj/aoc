use clap::{Parser, Subcommand};
use colored::Colorize;
use jiff::ZonedDateTime;
use std::process::ExitCode;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// Disable colored output
    #[arg(long, global = true)]
    no_color: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, Parser)]
pub struct Date {
    #[arg(short, long, default_value_t = ZonedDateTime::now().year() as u32)]
    pub year: u32,

    #[arg(short, long, default_value_t = ZonedDateTime::now().day() as u32)]
    pub day: u32,
}

#[derive(Subcommand, Clone)]
enum Commands {
    /// Run a day
    Run(Date),

    /// Generates a new day
    Generate(Date),

    /// Fetch the input for a day
    /// Requires SESSION_TOKEN env variable to be set
    Fetch(Date),
}

fn main() -> ExitCode {
    dotenvy::dotenv().ok();
    let cli = Args::parse();
    if cli.no_color {
        colored::control::set_override(false);
    }

    let (action, date, result) = match cli.command {
        Commands::Run(date) => ("Run", date.clone(), aoc::run(date.year, date.day)),
        Commands::Generate(date) => ("Generate", date.clone(), aoc::generate(date.year, date.day)),
        Commands::Fetch(date) => ("Fetch", date.clone(), aoc::fetch(date.year, date.day)),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "{}",
                format!("{action} {} | Day {:02}", date.year, date.day)
                    .bold()
                    .cyan()
            );
            eprintln!("  {}  {error}", "error".bold().red());
            for cause in error.chain().skip(1) {
                eprintln!("         {cause}");
            }
            ExitCode::FAILURE
        }
    }
}
