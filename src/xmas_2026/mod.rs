pub mod day_01;
pub mod day_02;

use std::path::PathBuf;

use anyhow::{Result, bail};

use crate::Day;

const DATA_DIR: &str = "data/xmas_2026";

fn data_path(day: &Day, test: bool) -> PathBuf {
    if matches!(day, Day::Day02) && test {
        PathBuf::from(format!(
            "{DATA_DIR}/{day}/{}_2.txt",
            match test {
                true => "test",
                false => "input",
            }
        ))
    } else {
        PathBuf::from(format!(
            "{DATA_DIR}/{day}/{}.txt",
            match test {
                true => "test",
                false => "input",
            }
        ))
    }
}

pub fn run(day: &Day, second: bool, test: bool) -> Result<String> {
    let path = data_path(day, test);
    let res = match day {
        Day::Day01 => match second {
            true => day_01::task_02(&path)?,
            false => day_01::task_01(&path)?,
        },
        Day::Day02 => match second {
            true => day_02::task_02(&path)?,
            false => day_02::task_01(&path)?,
        },
        day => bail!("{day} not implemented for 2026"),
    };
    Ok(res)
}
