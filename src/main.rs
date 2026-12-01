mod utils;
mod xmas_2025;
mod xmas_2026;
use std::fmt::Display;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "cli_app", version = "1.0", about = "", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Day,

    /// Advent of Code year to run, e.g. 2025
    #[arg(short = 'x', long = "xmas")]
    year: u16,

    #[arg(short, long)]
    second: bool,

    #[arg(short, long)]
    test: bool,
}

#[derive(Subcommand, Debug)]
pub(crate) enum Day {
    Day01,
    Day02,
    Day03,
    Day04,
    Day05,
    Day06,
    Day07,
    Day08,
    Day09,
    Day10,
    Day11,
    Day12,
}

impl Display for Day {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Day::Day01 => write!(f, "day_01"),
            Day::Day02 => write!(f, "day_02"),
            Day::Day03 => write!(f, "day_03"),
            Day::Day04 => write!(f, "day_04"),
            Day::Day05 => write!(f, "day_05"),
            Day::Day06 => write!(f, "day_06"),
            Day::Day07 => write!(f, "day_07"),
            Day::Day08 => write!(f, "day_08"),
            Day::Day09 => write!(f, "day_09"),
            Day::Day10 => write!(f, "day_10"),
            Day::Day11 => write!(f, "day_11"),
            Day::Day12 => write!(f, "day_12"),
        }
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let res = match cli.year {
        2025 => xmas_2025::run(&cli.command, cli.second, cli.test)?,
        2026 => xmas_2026::run(&cli.command, cli.second, cli.test)?,
        year => bail!("year {year} not implemented"),
    };
    println!("{:?}: {}", cli.command, res);
    Ok(())
}
