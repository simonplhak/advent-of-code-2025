pub mod day_01;
pub mod day_02;
pub mod day_03;
pub mod day_04;
pub mod day_05;
pub mod day_06;
pub mod day_07;
pub mod day_08;
pub mod day_09;
pub mod day_10;
pub mod day_11;
pub mod day_12;

use std::path::PathBuf;

use anyhow::Result;

use crate::Day;

const DATA_DIR: &str = "data/xmas_2025";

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
        Day::Day02 => match second {
            true => day_02::task_02(&path)?,
            false => day_02::task_01(&path)?,
        },
        Day::Day03 => match second {
            true => day_03::task_02(&path)?,
            false => day_03::task_01(&path)?,
        },
        Day::Day04 => match second {
            true => day_04::task_02(&path)?,
            false => day_04::task_01(&path)?,
        },
        Day::Day05 => match second {
            true => day_05::task_02(&path)?,
            false => day_05::task_01(&path)?,
        },
        Day::Day06 => match second {
            true => day_06::task_02(&path)?,
            false => day_06::task_01(&path)?,
        },
        Day::Day07 => match second {
            true => day_07::task_02(&path)?,
            false => day_07::task_01(&path)?,
        },
        Day::Day08 => match second {
            true => day_08::task_02(&path)?,
            false => day_08::task_01(
                &path,
                match test {
                    true => 10,
                    false => 1000,
                },
            )?,
        },
        Day::Day09 => match second {
            true => day_09::task_02(&path)?,
            false => day_09::task_01(&path)?,
        },
        Day::Day10 => match second {
            true => day_10::task_02(&path)?,
            false => day_10::task_01(&path)?,
        },
        Day::Day11 => {
            let path = match (test, second) {
                (true, true) => PathBuf::from(format!("{DATA_DIR}/day_11/test-02.txt")),
                (true, false) => PathBuf::from(format!("{DATA_DIR}/day_11/test-01.txt")),
                (false, _) => path,
            };
            match second {
                true => day_11::task_02(&path)?,
                false => day_11::task_01(&path)?,
            }
        }
        Day::Day12 => day_12::task_01(&path)?,
    };
    Ok(res)
}
