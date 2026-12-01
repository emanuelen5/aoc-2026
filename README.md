# Advent of Code 2026 in Rust

## Starting a new day

```bash
./new-day.sh 1
```

This will:
- Create `inputs/day01/` directory with `input.txt` and `example1.txt`
- Create `src/day01.rs` from the template `./template.rs`
- Enable the new module in `src/lib.rs` and `src/main.rs`
- Optionally download your puzzle input (if `.session` file exists)

### Automatically download puzzle inputs

To set it up:

1. Log in to [adventofcode.com](https://adventofcode.com)
2. Get your session cookie from browser dev tools (Application/Storage → Cookies → session)
3. Save its value to file called `.session`


### Running solutions

```bash
# Whole day 1
cargo run 1
# Day 2, part 1
cargo run 2 1
# Tests for day 1 (example tests)
./run-day.sh 1
```

### Running tests

Run all tests for a specific day:
```bash
cargo test --lib day01
```

CI (`.github/workflows/test.yml`) runs all tests except the `*_input` ones, since `input.txt` files are not committed.
Commit the `example*.txt` files so the example tests can run there.
