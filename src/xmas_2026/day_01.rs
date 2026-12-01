use anyhow::Result;
use std::path::Path;

use crate::utils::{CountMap, read_lines};

fn load_data(data_path: &Path) -> Result<Vec<usize>> {
    read_lines(data_path)?
        .iter()
        .map(|line| Ok(line.parse()?))
        .collect()
}

pub fn task_01(data_path: &Path) -> Result<String> {
    let ids = load_data(data_path)?;
    let freq = CountMap::from_iter(ids);
    let res = freq
        .get_k_top(3)
        .into_iter()
        .map(|(k, _)| k)
        .product::<usize>();
    Ok(format!("Answer: {}", res))
}

pub fn task_02(data_path: &Path) -> Result<String> {
    let ids = load_data(data_path)?;
    let freq = CountMap::from_iter(ids);
    let res = freq
        .get_k_min(3)
        .into_iter()
        .map(|(k, _)| k)
        .product::<usize>();
    Ok(format!("Answer: {}", res))
}
