use clap::{Arg, Command};
use tetrosolve::{Polyomino, Puzzle, solve, solution_to_grid};

fn main() {
    let matches = Command::new("tetrosolve")
        .version("0.1.0")
        .author("Caleb Begly <caleb@funand.tech>")
        .about("A Tetris Solver")
        .arg(
            Arg::new("rows")
                .short('r')
                .long("rows")
                .value_name("ROWS")
                .help("Number of rows in the grid")
                .required(true)
                .value_parser(clap::value_parser!(u8))
        )
        .arg(
            Arg::new("cols")
                .short('c')
                .long("cols")
                .value_name("COLS")
                .help("Number of columns in the grid")
                .required(true)
                .value_parser(clap::value_parser!(u8))
        )
        .arg(
            Arg::new("pieces")
                .short('p')
                .long("pieces")
                .value_name("PIECES")
                .help("String representing the pieces (e.g., 'LLJJJTTIOOZZ')")
                .required(true)
                .value_parser(clap::value_parser!(String))
        )
        .get_matches();

    let rows = *matches.get_one::<u8>("rows").unwrap();
    let cols = *matches.get_one::<u8>("cols").unwrap();
    let pieces: &str = matches.get_one::<String>("pieces").unwrap();

    let pieces = Polyomino::vec_from_str(pieces).unwrap();
    let puzzle = Puzzle::new(rows, cols, &pieces).unwrap();

    let solution = solve(&puzzle).unwrap();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution:\n{}", sol_grid);

    println!("Placements: {:?}", solution.placements);
}
