use std::process::exit;

/// Runs one or both parts of a day. Each `./new-day.sh N` uncomments the matching arm below.
#[allow(unused_macros)]
macro_rules! run_day {
    ($day:ident, $part:expr) => {{
        let path = concat!("inputs/", stringify!($day), "/input.txt");
        let input = std::fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("Could not read {path}: {e}");
            exit(1);
        });
        if $part != Some(2) {
            println!("Part 1: {}", aoc_2026::$day::part1(&input));
        }
        if $part != Some(1) {
            println!("Part 2: {}", aoc_2026::$day::part2(&input));
        }
    }};
}

fn usage() -> ! {
    eprintln!("Usage: cargo run <day> [part]");
    exit(1);
}

#[allow(unused_variables)]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let day: u32 = match args.first().map(|d| d.parse()) {
        Some(Ok(d)) => d,
        _ => usage(),
    };
    let part: Option<u32> = match args.get(1).map(|p| p.parse()) {
        None => None,
        Some(Ok(p @ 1..=2)) => Some(p),
        _ => usage(),
    };

    match day {
        // 1 => run_day!(day01, part),
        // 2 => run_day!(day02, part),
        // 3 => run_day!(day03, part),
        // 4 => run_day!(day04, part),
        // 5 => run_day!(day05, part),
        // 6 => run_day!(day06, part),
        // 7 => run_day!(day07, part),
        // 8 => run_day!(day08, part),
        // 9 => run_day!(day09, part),
        // 10 => run_day!(day10, part),
        // 11 => run_day!(day11, part),
        // 12 => run_day!(day12, part),
        _ => {
            eprintln!("Day {day} is not set up yet. Run ./new-day.sh {day} first.");
            exit(1);
        }
    }
}
