# Rust implementation for Advent of Code

This repository contains my solutions to the [Advent of Code](https://adventofcode.com) challenges, implemented in Rust. Each year lives in its own module (`src/xmas_<year>/`) with one file per day, and its inputs live in `data/xmas_<year>/day_XX/`.

To run the solutions, use Cargo and pick the year with the required `-x`/`--xmas` flag:

```bash
cargo run -- -x 2025 <day_x>  # Replace <day_x> with the desired day, e.g., day01
```

To run second task for a day, use the `--second` flag:

```bash
cargo run -- -x 2025 -s <day_x>
```

You can also run with test input using the `--test` flag:

```bash
cargo run -- -x 2025 -t <day_x>
```
