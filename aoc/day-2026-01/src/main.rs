use itertools::Itertools;
use std::{env, error::Error, fs, time::Instant};

fn part1(_input: &str) -> Option<String> {
    _input
        .lines()
        .into_iter()
        .map(|i| i.parse::<i32>().unwrap())
        .counts()
        .iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .take(3)
        .fold(1, |acc, x| acc * x.0)
        .to_string()
        .into()
}

fn part2(_input: &str) -> Option<String> {
    _input
        .lines()
        .into_iter()
        .map(|i| i.parse::<i32>().unwrap())
        .counts()
        .iter()
        .sorted_by(|a, b| a.1.cmp(&b.1))
        .take(3)
        .fold(1, |acc, x| acc * x.0)
        .to_string()
        .into()
}

fn main() -> Result<(), Box<dyn Error>> {
    // An explicit file bypasses downloading (useful for examples).
    let input = match env::args().nth(1) {
        Some(path) => fs::read_to_string(path)?,
        None => aoc_lib::init(2026, 1).join("\n"),
    };
    let start = Instant::now();
    println!(
        "Part 1: {} ({:?})",
        part1(&input).as_deref().unwrap_or("not implemented"),
        start.elapsed()
    );
    let start = Instant::now();
    println!(
        "Part 2: {} ({:?})",
        part2(&input).as_deref().unwrap_or("not implemented"),
        start.elapsed()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(include_str!("test.txt")),
            Some("186276".to_string()),
            "Part 1 mismatch: left = actual, right = expected"
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(include_str!("test.txt")),
            Some("193050".to_string()),
            "Part 2 mismatch: left = actual, right = expected"
        );
    }
}
