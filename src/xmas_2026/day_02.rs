use anyhow::Result;
use std::{fs, path::Path};

use crate::utils::CountMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn index(&self) -> usize {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }

    fn travel(&self, next: &Self) -> usize {
        let curr = self.index();
        let next = next.index();
        if curr < next {
            next - curr
        } else {
            6 - curr.abs_diff(next)
        }
    }
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("invalid value: {value}"),
        }
    }
}

fn load_data(data_path: &Path) -> Result<Vec<Waypoint>> {
    let content = fs::read_to_string(data_path)?;
    Ok(content.chars().map(Into::into).collect())
}

pub fn task_01(data_path: &Path) -> Result<String> {
    let waypoints = load_data(data_path)?;
    dbg!(&waypoints);
    let (_, res) = waypoints
        .into_iter()
        .fold((Waypoint::Red, 0), |(curr, dist), next| {
            dbg!((&curr, dist), &next);
            let dist = dist + curr.travel(&next);
            (next, dist)
        });
    Ok(format!("Answer: {}", res))
}

pub fn task_02(data_path: &Path) -> Result<String> {
    let waypoints = load_data(data_path)?;
    let mut count_map = CountMap::from_iter(waypoints);
    let mut curr = Waypoint::Red;
    let mut dist = 0;

    let find_next = |count_map: &mut CountMap<Waypoint>, curr: Waypoint| {
        let next = count_map
            .map
            .keys()
            .copied()
            .max_by_key(|waypoint| curr.travel(waypoint))?;
        count_map.remove(&next).map(|count| (next, count))
    };
    while let Some((next, count)) = find_next(&mut count_map, curr) {
        dist += (count - 1) * 6 + curr.travel(&next);
        curr = next;
    }
    Ok(format!("Answer: {}", dist))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn violet2red() {
        let current = Waypoint::Violet;
        let next = Waypoint::Red;
        assert_eq!(current.travel(&next), 1);
    }

    #[test]
    fn green2red() {
        let current = Waypoint::Green;
        let next = Waypoint::Red;
        assert_eq!(current.travel(&next), 3);
    }

    #[test]
    fn red2green() {
        let current = Waypoint::Red;
        let next = Waypoint::Green;
        assert_eq!(current.travel(&next), 3);
    }

    #[test]
    fn red2red() {
        let current = Waypoint::Red;
        let next = Waypoint::Red;
        assert_eq!(current.travel(&next), 6);
    }

    #[test]
    fn violet2violet() {
        let current = Waypoint::Violet;
        let next = Waypoint::Violet;
        assert_eq!(current.travel(&next), 6);
    }

    #[test]
    fn red2orange() {
        let current = Waypoint::Red;
        let next = Waypoint::Orange;
        assert_eq!(current.travel(&next), 1);
    }

    #[test]
    fn red2blue() {
        let current = Waypoint::Red;
        let next = Waypoint::Blue;
        assert_eq!(current.travel(&next), 4);
    }
}
