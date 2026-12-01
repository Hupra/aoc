# Advent of Code

Personal Rust solutions. The current starter is **2026**, using Rust 2024 edition.
Previous years remain in the workspace unchanged.

## Setup

Install Rust with rustup, then from this directory:

```sh
rustup update stable
cargo test
```

`rust-toolchain.toml` selects stable with rustfmt, Clippy, rust-src and
rust-analyzer. Setup was verified with Rust 1.100.1. Commit `Cargo.lock`
for reproducible dependency versions. VS Code users should install
`rust-lang.rust-analyzer`.

## Solve a day

```sh
# Day 1 is the default package.
cargo run --release
cargo test

# Create another day (defaults to the current calendar year).
python3 scripts/new-day.py 2 --year 2026
cargo fmt -p day-2026-02
cargo run -p day-2026-02 --release
cargo test -p day-2026-02
cargo clippy -p day-2026-02 --no-deps
```

Implement `part1` and `part2` in `aoc/day-2026-01/src/main.rs`, replacing the
starter test with puzzle examples and expected answers. Until implemented,
the executable prints `not implemented`, not a fabricated answer.
The generator refuses to overwrite an existing day. Its 1–25 range is a
compatibility limit, not a claim about the current year's event schedule.

## Input

Either place your personal input in `aoc/inputs/day-2026-01`, or set
`AOC_SESSION_COOKIE` to the **value** of your adventofcode.com session cookie
before running. Missing inputs are downloaded once; cached inputs need no
cookie. `AOC_INPUT_DIR` optionally overrides the cache directory.

For examples or an arbitrary local file (no cookie/network needed):

```sh
cargo run -p day-2026-01 -- path/to/example.txt
```

Inputs and `.env` files are ignored by Git. Never commit your session cookie.
The repository-root `.env` is read automatically, including from the editor's
Run button. Set `export AOC_SESSION_COOKIE='your-cookie'` there; an existing
process environment value takes precedence. Downloads only work when
the puzzle is available and the session is valid. Nothing submits answers.

## Checks

```sh
cargo fmt -p day-2026-01 -p aoc-lib -- --check
cargo test -p day-2026-01 -p aoc-lib
cargo clippy -p day-2026-01 -p aoc-lib --no-deps
```

The shared legacy utility library may emit existing warnings. Workspace-wide
checks also include historical solutions; the default commands target Day 1.
