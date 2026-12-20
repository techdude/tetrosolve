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
To use the tetrosolve library in your own projects, you can review the library documentation.

```
cargo doc
```