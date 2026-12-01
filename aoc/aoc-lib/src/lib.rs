use rustlind_lib::download_file;
use std::env;
use std::path::PathBuf;

pub fn init(year: i32, day: i32) -> Vec<String> {
    let url = format!("https://adventofcode.com/{}/day/{}/input", year, day);
    let input_dir = env::var_os("AOC_INPUT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../inputs"));
    let dest = input_dir.join(format!("day-{year}-{day:02}"));

    if !dest.exists() {
        // Read the repo's .env regardless of the editor's working directory.
        // Do not mutate the process environment or log the secret.
        let session_cookie = env::var("AOC_SESSION_COOKIE")
            .ok()
            .or_else(|| {
                let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.env");
                let entries = match dotenvy::from_path_iter(path) {
                    Ok(entries) => entries,
                    Err(dotenvy::Error::Io(err)) if err.kind() == std::io::ErrorKind::NotFound => {
                        return None
                    }
                    Err(_) => {
                        panic!("Could not read repository .env; check its syntax and permissions")
                    }
                };
                entries
                    .map(|entry| entry.unwrap_or_else(|_| panic!("Invalid .env syntax")))
                    .find_map(|(key, value)| (key == "AOC_SESSION_COOKIE").then_some(value))
            })
            .filter(|value| !value.trim().is_empty())
            .expect(
                "Input not cached: put AOC_SESSION_COOKIE in the repository .env or environment",
            );
        download_file(
            &url,
            dest.to_str().expect("Invalid input path"),
            &session_cookie,
        )
        .expect("Failed to download puzzle input");
    }

    let data = std::fs::read_to_string(&dest)
        .unwrap_or_else(|err| panic!("Failed to read {}: {err}", dest.display()));

    data.lines().map(|line| line.to_string()).collect()
}

pub fn safe_get<T, I>(m: &[Vec<T>], i: I, j: I) -> Option<&T>
where
    I: TryInto<usize>,
{
    let i: usize = i.try_into().ok()?;
    let j: usize = j.try_into().ok()?;

    if i >= m.len() || j >= m[i].len() {
        return None;
    }

    Some(&m[i][j])
}

pub fn print_matrix<T: std::fmt::Display>(matrix: &[Vec<T>]) {
    for row in matrix {
        let row_str = row
            .iter()
            .map(|item| format!("{}", item))
            .collect::<Vec<_>>()
            .join(" ");
        println!("{}", row_str);
    }
}
