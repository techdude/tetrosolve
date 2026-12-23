# Overview
This library provides a fast generic polyomino solver written in Rust. It is a reimagining of
my original [PyTetrisSolver](https://github.com/techdude/PyTetrisSolver) project. It comes with built-in support for tetrominos (tetris pieces), but has support for generic tiles as well.

# Usage

The commmand line tool can be run as-is and provides a generic CLI solver for tetromino style puzzles.

## Build

Build requires Rust.

```
cargo build --release
```

## Run
The binary is in target/release.
```
./tetrosolve --rows 6 --cols 8 --pieces L2J3T2IO2Z2
```
Outputs:
```
Solution:
    0    8    8    1    4    3    3    3
    0    8    8    1    4    4    4    3
    0    0    6    1    1    5    5    5
    9    9    6    6   10   10    5    2
    9    9    6   11   11   10   10    2
    7    7    7    7   11   11    2    2
```

The pieces definition use the regular tetris letter names, and you can optionally put replication numbers afterwards to specify how many of that piece are available.

## Library
### Add to your project
To use the tetrosolve library in your own projects:

```
cargo add tetrosolve
```

### Build the docs
Full docs are available [here](https://docs.rs/tetrosolve/0.1.0).
You can also build the full documentation and review:
```
cargo doc --open -p tetrosolve
```

### Simple Example:
```rust
use tetrosolve::{Polyomino, Puzzle, solve, solution_to_grid}

let puzzle_rows = 6;
let puzzle_cols = 6;
let pieces = Polyomino::vec_from_str("L4OS4").unwrap();
let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();
let solution = solve(&puzzle).unwrap();

// Placements are available in a vector
for (i, placement) in solution.placements.iter().enumerate() {
    println!("Piece {} placed at row {}, col {}, rotation {:?}", i, placement.row, placement.col, placement.rotation);
}

// You can also print the solution grid the same way the CLI does
let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
println!("Solution:\n{}", sol_grid);
```

## Benchmarking

The library uses criterion for microbenchmarking.

To save a baseline for comparison:
```
cargo save-baseline "before"
```

To run comparison against a baseline:
```
cargo bench-vs "before"
```

Compare two baselines:
```
cargo bench --features bench -- --load-baseline "after" --baseline "before"
```