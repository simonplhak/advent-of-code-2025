pub mod day_01;

use std::path::PathBuf;

use anyhow::{Result, bail};

use crate::Day;

const DATA_DIR: &str = "data/xmas_2026";

fn data_path(day: &Day, test: bool) -> PathBuf {
    PathBuf::from(format!(
        "{DATA_DIR}/{day}/{}.txt",
        match test {
            true => "test",
            false => "input",
        }
    ))
}

pub fn run(day: &Day, second: bool, test: bool) -> Result<String> {
    let path = data_path(day, test);
    let res = match day {
        Day::Day01 => match second {
            true => day_01::task_02(&path)?,
            false => day_01::task_01(&path)?,
        },
        day => bail!("{day} not implemented for 2026"),
    };
    Ok(res)
}
