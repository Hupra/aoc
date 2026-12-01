#!/usr/bin/env python3
"""Create a Rust puzzle package without overwriting existing solutions."""
import argparse
from datetime import date
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("day", type=int, choices=range(1, 26))
parser.add_argument("--year", type=int, default=date.today().year)
args = parser.parse_args()
if args.year < 2015:
    parser.error("year must be 2015 or later")
root = Path(__file__).resolve().parents[1]
name = f"day-{args.year}-{args.day:02}"
package = root / "aoc" / name
try:
    package.mkdir()
except FileExistsError:
    parser.exit(1, f"Refusing to overwrite {package}\n")
(package / "src").mkdir()
(package / "Cargo.toml").write_text(f'''[package]
name = "{name}"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
aoc-lib = {{ path = "../aoc-lib" }}
itertools = "0.15.0"
''')
(package / "src" / "test.txt").write_text("")
(package / "src" / "main.rs").write_text(f'''use itertools::Itertools;
use std::{{env, error::Error, fs, time::Instant}};

fn part1(_input: &str) -> Option<String> {{
    None // TODO: solve part 1
}}

fn part2(_input: &str) -> Option<String> {{
    None // TODO: solve part 2
}}

fn main() -> Result<(), Box<dyn Error>> {{
    // An explicit file bypasses downloading (useful for examples).
    let input = match env::args().nth(1) {{
        Some(path) => fs::read_to_string(path)?,
        None => aoc_lib::init({args.year}, {args.day}).join("\\n"),
    }};
    let start = Instant::now();
    println!(
        "Part 1: {{}} ({{:?}})",
        part1(&input).as_deref().unwrap_or("not implemented"),
        start.elapsed()
    );
    let start = Instant::now();
    println!(
        "Part 2: {{}} ({{:?}})",
        part2(&input).as_deref().unwrap_or("not implemented"),
        start.elapsed()
    );
    Ok(())
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn part1_example() {{
        // Paste the example into test.txt and replace None with Some("answer".to_string()).
        assert_eq!(
            part1(include_str!("test.txt")),
            None,
            "Part 1 mismatch: left = actual, right = expected"
        );
    }}

    #[test]
    fn part2_example() {{
        // Replace None with Some("answer".to_string()) when the example is available.
        assert_eq!(
            part2(include_str!("test.txt")),
            None,
            "Part 2 mismatch: left = actual, right = expected"
        );
    }}
}}
''')
print(f"Created {package}")
print(f"cargo run -p {name} --release")
