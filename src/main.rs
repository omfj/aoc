use clap::{Parser, Subcommand};
use jiff::ZonedDateTime;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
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

fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let cli = Args::parse();

    match cli.command {
        Commands::Run(date) => aoc::run(date.year, date.day)?,
        Commands::Generate(date) => aoc::generate(date.year, date.day)?,
        Commands::Fetch(date) => aoc::fetch_input(date.year, date.day)?,
    };

    Ok(())
}
