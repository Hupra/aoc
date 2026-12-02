use itertools::{Itertools, repeat_n};
use std::{collections::HashMap, env, error::Error, fs, iter::once, time::Instant};

fn solve(vc: &Vec<char>) -> Option<String> {
    let order = "roygbv";
    let n = order.len();

    let dist: HashMap<(char, char), usize> = (0..n)
        .flat_map(|i| {
            let s = order.chars().nth(i).unwrap();
            (1..=n).map(move |j| {
                let k = (i + j) % n;
                let t = order.chars().nth(k).unwrap();
                ((s, t), j)
            })
        })
        .collect();

    vc.iter()
        .zip(vc.iter().skip(1))
        .map(|(&a, &b)| dist.get(&(a, b)))
        .sum::<Option<usize>>()
        .map(|v| v.to_string())
}

fn part1(_input: &str) -> Option<String> {
    let chars: Vec<char> = once('r').chain(_input.chars()).collect();
    solve(&chars)
}

fn part2(_input: &str) -> Option<String> {
    let chars: Vec<char> = once('r').chain(_input.chars()).collect();

    // Reorder the chars to maximize distance
    // These two 'let' lines are the only change from p1
    let counts = chars.iter().counts();
    let chars = "rvbgyo"
        .chars()
        .flat_map(|c| repeat_n(c, counts.get(&c).copied().unwrap_or(0)))
        .collect::<Vec<char>>();

    solve(&chars)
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
            Some("11".to_string()),
            "Part 1 mismatch: left = actual, right = expected"
        );
    }

    #[test]
    fn part2_example() {
        // Replace None with Some("answer".to_string()) when the example is available.
        assert_eq!(
            part2(include_str!("test2.txt")),
            Some("103".to_string()),
            "Part 2 mismatch: left = actual, right = expected"
        );
    }
}
