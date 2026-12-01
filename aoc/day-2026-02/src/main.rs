use itertools::Itertools;
use std::{env, error::Error, fs, time::Instant};

fn part1(_input: &str) -> Option<String> {
    None // TODO: solve part 1
}

fn part2(_input: &str) -> Option<String> {
    None // TODO: solve part 2
}

fn main() -> Result<(), Box<dyn Error>> {
    // An explicit file bypasses downloading (useful for examples).
    let input = match env::args().nth(1) {
        Some(path) => fs::read_to_string(path)?,
        None => aoc_lib::init(2026, 2).join("\n"),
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
        // Paste the example into test.txt and replace None with Some("answer".to_string()).
        assert_eq!(
            part1(include_str!("test.txt")),
            None,
            "Part 1 mismatch: left = actual, right = expected"
        );
    }

    #[test]
    fn part2_example() {
        // Replace None with Some("answer".to_string()) when the example is available.
        assert_eq!(
            part2(include_str!("test.txt")),
            None,
            "Part 2 mismatch: left = actual, right = expected"
        );
    }
}
