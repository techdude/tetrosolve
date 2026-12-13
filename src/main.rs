//use std::io::{self, Read};

//use clap::{Arg, Command, value_parser};
//use tetrosolve::{Config, process_data};

fn main() {
    println!("Tetrosolve - A Tetris Solver");
    let grid = tetrosolve::Grid::new(6, 8, false);
    println!("Grid created with {} rows and {} columns.", grid.rows(), grid.cols());
    println!("{}", grid);

    let puzzle_rows = 6;
    let puzzle_cols = 8;
    let puzzle_pieces = "LLJJJTTIOOZZ";
    let pieces = tetrosolve::Polyomino::vec_from_str(puzzle_pieces).unwrap();

    let puzzle = tetrosolve::Puzzle::new(puzzle_rows, puzzle_cols, &pieces).expect("Failed to create Puzzle");
    println!("Puzzle created with {} pieces.", puzzle.pieces().len());
    println!("{}", puzzle);

    let solution = tetrosolve::solve(&puzzle);
    println!("Solution: {:?}", solution);
}
