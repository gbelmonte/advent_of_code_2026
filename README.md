# Advent of Code 2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026) in Rust.

## Layout

```
src/
├── lib.rs          # helpers shared between days
└── bin/
    ├── day01.rs    # one program per day
    └── ...
input/
└── day01.txt       # puzzle inputs (not committed)
```

## Running a day

1. Save your puzzle input to `input/dayNN.txt` (for example `input/day01.txt`).
2. Run the day:

   ```sh
   cargo run --bin day01
   ```

   For slower puzzles, use an optimized build:

   ```sh
   cargo run --release --bin day01
   ```

## Testing a day

Each day has tests that check its answers against the puzzle's example input:

```sh
cargo test --bin day01   # one day
cargo test               # every day
```

## Adding a new day

```sh
cp src/bin/day01.rs src/bin/day02.rs   # then change day01.txt to day02.txt inside it
touch input/day02.txt
cargo run --bin day02
```

## Puzzle inputs

Advent of Code asks that puzzle inputs not be shared, so `input/` is in `.gitignore`.
After cloning, add your own input files before building, because each day reads
its input file at compile time.
