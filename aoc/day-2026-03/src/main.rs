use itertools::Itertools;
use std::{cmp::min, env, error::Error, fs, time::Instant};

fn is_square(i: usize, j: usize, d: usize, m: &Vec<Vec<char>>) -> bool {
    d > 0 && m[i][j] == m[i + d][j] && m[i][j] == m[i][j + d] && m[i][j] == m[i + d][j + d]
}

fn part1(_input: &str) -> Option<String> {
    let m = _input
        .lines()
        .map(|s| s.chars().collect::<Vec<char>>())
        .collect::<Vec<_>>();

    let i_n = m.len();
    let j_n = m[0].len();

    let pos = (0..i_n - 1)
        .flat_map(|i| (0..j_n - 1).map(move |j| (i, j)))
        .filter(|(i, j)| m[*i][*j] == '#')
        .map(|(i, j)| (i, j, min(i_n - i - 1, j_n - j - 1)))
        .flat_map(|(i, j, max_d)| (1..=max_d).map(move |d| (i, j, d)))
        .filter(|(i, j, d)| is_square(*i, *j, *d, &m))
        .count();

    Some(pos.to_string())
}

fn part2(_input: &str) -> Option<String> {
    let m = _input
        .lines()
        .map(|s| s.chars().collect::<Vec<char>>())
        .collect::<Vec<_>>();

    let i_n = m.len();
    let j_n = m[0].len();

    let mut pos = (0..i_n)
        .flat_map(|i| (0..j_n).map(move |j| (i, j)))
        .filter(|(i, j)| m[*i][*j] == '#')
        .collect::<Vec<_>>();

    pos.sort();

    let mut count = 0;

    for i in 0..pos.len() {
        for j in i + 1..pos.len() {
            let s1 = pos[i];
            let s2 = pos[j];
            let d1 = manhattan_distance(s1, s2);

            for k in j + 1..pos.len() {
                let s4 = pos[k];
                let d4 = manhattan_distance(s4, s1);

                if d1 != d4 {
                    continue;
                }

                for l in k + 1..pos.len() {
                    let s3 = pos[l];

                    let d2 = manhattan_distance(s2, s3);
                    let d3 = manhattan_distance(s3, s4);

                    let x1 = manhattan_distance(s1, s3);
                    let x2 = manhattan_distance(s2, s4);
                    if d1 == d2 && d1 == d3 && x1 == x2 {
                        count += 1;
                    }
                }
            }
        }
    }

    Some(count.to_string())
}

fn manhattan_distance(p1: (usize, usize), p2: (usize, usize)) -> usize {
    let (i1, j1) = p1;
    let (i2, j2) = p2;
    ((i1 as isize - i2 as isize).abs() + (j1 as isize - j2 as isize).abs()) as usize
}

fn main() -> Result<(), Box<dyn Error>> {
    // An explicit file bypasses downloading (useful for examples).
    let input = match env::args().nth(1) {
        Some(path) => fs::read_to_string(path)?,
        None => aoc_lib::init(2026, 3).join("\n"),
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
            Some("30".to_string()),
            "Part 1 mismatch: left = actual, right = expected"
        );
    }

    #[test]
    fn part2_example() {
        // Replace None with Some("answer".to_string()) when the example is available.
        assert_eq!(
            part2(include_str!("test2.txt")),
            Some("196".to_string()),
            "Part 2 mismatch: left = actual, right = expected"
        );
    }
}
