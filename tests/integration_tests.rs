use tetrosolve::*;
use Rotation::*;

#[test]
fn puzzle_o() {
    let puzzle_rows = 2;
    let puzzle_cols = 2;
    let pieces = Polyomino::vec_from_str("O").unwrap();

    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    // Expected valid placement for the solution:
    // ▦ ▦
    // ▦ ▦
    let possible_expected_placements = vec![
        vec![
            Placement { row: 0, col: 0, rotation: R0 },
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
    assert_eq!(stats.can_place_piece_count, 1, "More checks than expected: {stats:?}");
    assert_eq!(stats.grid_copy_count, 0, "More grid copies than expected: {stats:?}");
}

#[test]
fn puzzle_ll() {
    let puzzle_rows = 2;
    let puzzle_cols = 4;
    let pieces = Polyomino::vec_from_str("LL").unwrap();

    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    // Expected valid placement for the solution:
    // ▦ ▦ ▦ ▤
    // ▦ ▤ ▤ ▤
    let possible_expected_placements = vec![
        vec![
            Placement { row: 0, col: 1, rotation: R90 },
            Placement { row: 0, col: 0, rotation: R270 },
        ],
        vec![
            Placement { row: 0, col: 0, rotation: R270 },
            Placement { row: 0, col: 1, rotation: R90 },
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);

    // Should only run 2 checks per piece, per rotation at the most. Also,
    // it should never check the 0/180 rotations since they exceed the grid.
    const MAX_ROTATIONS: u64 = 2;
    const PIECES: u32 = 2;
    const MAX_POSITIONS: u64 = 2;
    println!("{stats:?}");
    assert!(stats.can_place_piece_count <= (MAX_ROTATIONS * MAX_POSITIONS).pow(PIECES), "More checks than expected: {stats:?}");
}

#[test]
fn puzzle_oo() {
    let puzzle_rows = 2;
    let puzzle_cols = 4;
    let pieces = Polyomino::vec_from_str("OO").unwrap();

    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    // Expected valid placement for the solution:
    // ▦ ▦ ▤ ▤
    // ▦ ▦ ▤ ▤
    let possible_expected_placements = vec![
        vec![
            Placement { row: 0, col: 0, rotation: R0 },
            Placement { row: 0, col: 2, rotation: R0 },
        ],
        vec![
            Placement { row: 0, col: 2, rotation: R0 },
            Placement { row: 0, col: 0, rotation: R0 },
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);

    // Should only run 3 checks per piece at the most, and 1 rotation.
    const MAX_ROTATIONS: u64 = 1;
    const PIECES: u32 = 2;
    const MAX_POSITIONS: u64 = 3;
    println!("{stats:?}");
    assert!(stats.can_place_piece_count <= (MAX_ROTATIONS * MAX_POSITIONS).pow(PIECES), "More checks than expected: {stats:?}");
    assert_eq!(stats.grid_copy_count, 1, "More copies than expected: {stats:?}");
}

#[test]
fn puzzle_tjt() {
    let puzzle_rows = 3;
    let puzzle_cols = 4;
    let pieces = Polyomino::vec_from_str("TJT").unwrap();

    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    // Expected valid placement for the solution:
    // ▦ ▦ ▦ ◉
    // ▧ ▦ ◉ ◉
    // ▧ ▧ ▧ ◉
    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 0, col: 0, rotation: R0 },
            Placement { row: 1, col: 0, rotation: R270 },
            Placement { row: 0, col: 2, rotation: R270 },
        ],
        vec![
            Placement { row: 0, col: 2, rotation: R270 },
            Placement { row: 1, col: 0, rotation: R270 },
            Placement { row: 0, col: 0, rotation: R0 },
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);

    // J - 3 positions in R0/R180, 4 positions in R90/R270
    // T - 4 positions in R0/R180, 3 positions in R90/R270
    const MAX_POSITIONS_J_R0: u64 = 3;
    const MAX_POSITIONS_J_R90: u64 = 4;
    const MAX_POSITIONS_T_R0: u64 = 4;
    const MAX_POSITIONS_T_R90: u64 = 3;
    println!("{stats:?}");
    assert!(stats.can_place_piece_count <= ((MAX_POSITIONS_J_R0 * 2 + MAX_POSITIONS_J_R90 * 2) * (MAX_POSITIONS_T_R0 * 2 + MAX_POSITIONS_T_R90 * 2)).pow(2), "More checks than expected: {stats:?}");
}


#[test]
fn puzzle_jjo() {
    let puzzle_rows = 3;
    let puzzle_cols = 4;
    let pieces = Polyomino::vec_from_str("JJO").unwrap();

    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    // Expected valid placement for the solution:
    // ▦ ▦ ▦ ◉
    // ▧ ▧ ▦ ◉
    // ▧ ▧ ◉ ◉
    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 0, col: 0, rotation: R90 },
            Placement { row: 0, col: 2, rotation: R0 },
            Placement { row: 1, col: 0, rotation: R0 },
        ],
        vec![
            Placement { row: 0, col: 2, rotation: R0 },
            Placement { row: 0, col: 0, rotation: R90 },
            Placement { row: 1, col: 0, rotation: R0 },
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    println!("Solution placements: {:?}", solution.placements);

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);

    // J - 3 positions in R0/R180, 4 positions in R90/R270
    // O - 6 checks per piece, only 1 rotation
    const MAX_POSITIONS_J_R0: u64 = 3;
    const MAX_POSITIONS_J_R90: u64 = 4;
    const MAX_POSITIONS_O: u64 = 6;
    println!("{stats:?}");
    assert!(stats.can_place_piece_count <= (MAX_POSITIONS_J_R0 * 2 + MAX_POSITIONS_J_R90 * 2).pow(2) * (MAX_POSITIONS_O), "More checks than expected: {stats:?}");
}

#[test]
fn puzzle_jzj() {
    let puzzle_rows = 3;
    let puzzle_cols = 4;
    let pieces = Polyomino::vec_from_str("JZJ").unwrap();

    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    // Expected valid placement for the solution:
    // ▧ ▧ ▦ ◉
    // ▧ ▦ ▦ ◉
    // ▧ ▦ ◉ ◉
    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 0, col: 0, rotation: R180 },
            Placement { row: 0, col: 1, rotation: R90 },
            Placement { row: 0, col: 2, rotation: R0 },
        ],
        vec![
            Placement { row: 0, col: 2, rotation: R0 },
            Placement { row: 0, col: 1, rotation: R90 },
            Placement { row: 0, col: 0, rotation: R180 },
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);

    // J - 3 positions in R0/R180, 4 positions in R90/R270
    // Z - 4 positions in R0, 3 positions in R90 (only 2 unique rotations)
    const MAX_POSITIONS_J_R0: u64 = 3;
    const MAX_POSITIONS_J_R90: u64 = 4;
    const MAX_POSITIONS_Z_R0: u64 = 4;
    const MAX_POSITIONS_Z_R90: u64 = 3;
    println!("{stats:?}");
    assert!(stats.can_place_piece_count <= (MAX_POSITIONS_J_R0 * 2 + MAX_POSITIONS_J_R90 * 2).pow(2) * (MAX_POSITIONS_Z_R0 + MAX_POSITIONS_Z_R90), "More checks than expected: {stats:?}");

}


#[test]
fn puzzle_l4_o_s4() {
    let puzzle_rows = 6;
    let puzzle_cols = 6;
    let pieces = Polyomino::vec_from_str("L4OS4").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 3, col: 0, rotation: R0 },
            Placement { row: 4, col: 3, rotation: R90 },
            Placement { row: 0, col: 4, rotation: R180 },
            Placement { row: 0, col: 0, rotation: R270 },
            Placement { row: 2, col: 2, rotation: R0 },
            Placement { row: 1, col: 0, rotation: R0 },
            Placement { row: 3, col: 3, rotation: R0 },
            Placement { row: 0, col: 3, rotation: R90 },
            Placement { row: 3, col: 1, rotation: R90 }
        ],
        vec![
            Placement { row: 3, col: 0, rotation: R0 },
            Placement { row: 0, col: 4, rotation: R180 },
            Placement { row: 4, col: 3, rotation: R90 },
            Placement { row: 0, col: 0, rotation: R270 },
            Placement { row: 2, col: 2, rotation: R0 },
            Placement { row: 1, col: 0, rotation: R0 },
            Placement { row: 3, col: 3, rotation: R0 },
            Placement { row: 0, col: 3, rotation: R90 },
            Placement { row: 3, col: 1, rotation: R90 }
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
}


#[test]
fn puzzle_l4_o2() {
    let puzzle_rows = 4;
    let puzzle_cols = 6;
    let pieces = Polyomino::vec_from_str("L4O2").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 0, col: 0, rotation: R0 },
            Placement { row: 0, col: 3, rotation: R0 },
            Placement { row: 2, col: 0, rotation: R90 },
            Placement { row: 2, col: 3, rotation: R90 },
            Placement { row: 0, col: 1, rotation: R0 },
            Placement { row: 0, col: 4, rotation: R0 }
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
}


#[test]
fn puzzle_l2_j3_t2_i_o2_z2() {
    let puzzle_rows = 6;
    let puzzle_cols = 8;
    let pieces = Polyomino::vec_from_str("L2J3T2IO2Z2").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 0, col: 0, rotation: R0 },
            Placement { row: 0, col: 3, rotation: R0 },
            Placement { row: 3, col: 6, rotation: R0 },
            Placement { row: 0, col: 5, rotation: R90 },
            Placement { row: 0, col: 4, rotation: R270 },
            Placement { row: 2, col: 5, rotation: R0 },
            Placement { row: 2, col: 2, rotation: R90 },
            Placement { row: 5, col: 0, rotation: R90 },
            Placement { row: 0, col: 1, rotation: R0 },
            Placement { row: 3, col: 0, rotation: R0 },
            Placement { row: 3, col: 4, rotation: R0 },
            Placement { row: 4, col: 3, rotation: R0 }
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
}


#[test]
fn puzzle_l2_j2_i_o2_z2() {
    let puzzle_rows = 6;
    let puzzle_cols = 6;
    let pieces = Polyomino::vec_from_str("L2J2IO2Z2").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 0, col: 0, rotation: R0 },
            Placement { row: 3, col: 0, rotation: R0 },
            Placement { row: 1, col: 4, rotation: R0 },
            Placement { row: 0, col: 1, rotation: R270 },
            Placement { row: 0, col: 2, rotation: R90 },
            Placement { row: 4, col: 2, rotation: R0 },
            Placement { row: 4, col: 4, rotation: R0 },
            Placement { row: 1, col: 3, rotation: R90 },
            Placement { row: 2, col: 1, rotation: R90 }
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
}


#[test]
fn puzzle_l2_t4_i_o2_s() {
    let puzzle_rows = 10;
    let puzzle_cols = 4;
    let pieces = Polyomino::vec_from_str("L2T4IO2S").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 0, col: 0, rotation: R0 },
            Placement { row: 2, col: 2, rotation: R0 },
            Placement { row: 5, col: 0, rotation: R0 },
            Placement { row: 8, col: 0, rotation: R180 },
            Placement { row: 6, col: 0, rotation: R90 },
            Placement { row: 5, col: 2, rotation: R270 },
            Placement { row: 0, col: 3, rotation: R0 },
            Placement { row: 0, col: 1, rotation: R0 },
            Placement { row: 3, col: 0, rotation: R0 },
            Placement { row: 7, col: 2, rotation: R90 }
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
}


#[test]
fn puzzle_l2_j2_t2_z3() {
    let puzzle_rows = 6;
    let puzzle_cols = 6;
    let pieces = Polyomino::vec_from_str("L2J2T2Z3").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 1, col: 0, rotation: R0 },
            Placement { row: 4, col: 3, rotation: R90 },
            Placement { row: 2, col: 1, rotation: R90 },
            Placement { row: 4, col: 0, rotation: R270 },
            Placement { row: 0, col: 2, rotation: R0 },
            Placement { row: 3, col: 1, rotation: R180 },
            Placement { row: 0, col: 0, rotation: R0 },
            Placement { row: 0, col: 4, rotation: R90 },
            Placement { row: 2, col: 4, rotation: R90 }
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
}


#[test]
fn puzzle_l2_j_t2_i_o2_s() {
    let puzzle_rows = 6;
    let puzzle_cols = 6;
    let pieces = Polyomino::vec_from_str("L2JT2IO2S").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 0, col: 0, rotation: R0 },
            Placement { row: 0, col: 3, rotation: R0 },
            Placement { row: 3, col: 3, rotation: R0 },
            Placement { row: 2, col: 1, rotation: R180 },
            Placement { row: 3, col: 0, rotation: R90 },
            Placement { row: 2, col: 5, rotation: R0 },
            Placement { row: 0, col: 1, rotation: R0 },
            Placement { row: 0, col: 4, rotation: R0 },
            Placement { row: 4, col: 1, rotation: R0 }
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
}


#[test]
fn puzzle_l2_t2_i2_o_z2_s() {
    let puzzle_rows = 8;
    let puzzle_cols = 5;
    let pieces = Polyomino::vec_from_str("L2T2I2OZ2S").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 0, col: 0, rotation: R0 },
            Placement { row: 5, col: 1, rotation: R0 },
            Placement { row: 0, col: 2, rotation: R0 },
            Placement { row: 3, col: 0, rotation: R0 },
            Placement { row: 3, col: 4, rotation: R0 },
            Placement { row: 4, col: 0, rotation: R0 },
            Placement { row: 4, col: 2, rotation: R0 },
            Placement { row: 6, col: 2, rotation: R0 },
            Placement { row: 1, col: 3, rotation: R90 },
            Placement { row: 0, col: 1, rotation: R90 }
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
}


#[test]
fn puzzle_l_j_t4_o2_z2_s2() {
    #[cfg(debug_assertions)]
    eprintln!("WARNING: This integration test is very slow. Running with `--release` is recommended!");

    let puzzle_rows = 8;
    let puzzle_cols = 6;
    let pieces = Polyomino::vec_from_str("LJT4O2Z2S2").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 0, col: 0, rotation: R0 },
            Placement { row: 5, col: 2, rotation: R0 },
            Placement { row: 0, col: 2, rotation: R0 },
            Placement { row: 3, col: 0, rotation: R0 },
            Placement { row: 4, col: 0, rotation: R90 },
            Placement { row: 0, col: 4, rotation: R270 },
            Placement { row: 4, col: 4, rotation: R0 },
            Placement { row: 6, col: 4, rotation: R0 },
            Placement { row: 2, col: 3, rotation: R0 },
            Placement { row: 3, col: 2, rotation: R90 },
            Placement { row: 6, col: 0, rotation: R0 },
            Placement { row: 0, col: 1, rotation: R90 }
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
}


#[test]
fn puzzle_l_j_t4_i2_o4_z_s() {
    let puzzle_rows = 7;
    let puzzle_cols = 8;
    let pieces = Polyomino::vec_from_str("LJT4I2O4ZS").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 0, col: 0, rotation: R0 },
            Placement { row: 0, col: 2, rotation: R0 },
            Placement { row: 0, col: 4, rotation: R0 },
            Placement { row: 5, col: 5, rotation: R180 },
            Placement { row: 1, col: 4, rotation: R90 },
            Placement { row: 3, col: 3, rotation: R90 },
            Placement { row: 2, col: 7, rotation: R0 },
            Placement { row: 3, col: 0, rotation: R0 },
            Placement { row: 0, col: 1, rotation: R0 },
            Placement { row: 3, col: 1, rotation: R0 },
            Placement { row: 3, col: 5, rotation: R0 },
            Placement { row: 5, col: 1, rotation: R0 },
            Placement { row: 0, col: 6, rotation: R90 },
            Placement { row: 5, col: 3, rotation: R0 }
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
}


#[test]
fn puzzle_l2_j_t4_i2_o() {
    let puzzle_rows = 5;
    let puzzle_cols = 8;
    let pieces = Polyomino::vec_from_str("L2JT4I2O").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 0, col: 0, rotation: R0 },
            Placement { row: 0, col: 3, rotation: R0 },
            Placement { row: 3, col: 0, rotation: R270 },
            Placement { row: 1, col: 4, rotation: R0 },
            Placement { row: 2, col: 1, rotation: R180 },
            Placement { row: 3, col: 3, rotation: R180 },
            Placement { row: 2, col: 5, rotation: R270 },
            Placement { row: 1, col: 7, rotation: R0 },
            Placement { row: 0, col: 4, rotation: R90 },
            Placement { row: 0, col: 1, rotation: R0 }
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
}


/// Example of using a custom tile shape in a puzzle.
#[test]
fn puzzle_custom_tile() {
    let puzzle_rows = 4;
    let puzzle_cols = 4;

    // Two normal tetrominoes: J and S
    let mut pieces = Polyomino::vec_from_str("JS").unwrap();

    // Custom tile shape: thumb's up
    // ◉
    // ◉ ◉
    // ◉ ◉
    pieces.push(Polyomino::new(2, 3, 0b11_11_01).unwrap());

    // Custom tile shape: 3-L
    // ◉
    // ◉ ◉
    pieces.push(Polyomino::new(2, 2, 0b11_01).unwrap());

    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();

    // Expected valid placement for the solution:
    // ▧ ▧ ◉ ◉
    // ▧ ◉ ◉ ◉
    // ▧ ▦ ▦ ▣
    // ▦ ▦ ▣ ▣
    let possible_expected_placements = vec![
        // This solution list is not exhaustive. Add any other manually checked placements if needed.
        vec![
            Placement { row: 1, col: 2, rotation: R0 },
            Placement { row: 0, col: 1, rotation: R0 },
            Placement { row: 2, col: 0, rotation: R270 },
            Placement { row: 0, col: 0, rotation: R270 }
        ],
    ];

    stats::reset();
    let solution = solve(&puzzle).unwrap();
    let stats = stats::snapshot();

    let sol_grid = solution_to_grid(&puzzle, &solution.placements).unwrap();
    println!("Solution Grid:\n{}", sol_grid);
    println!("{stats:?}");

    assert!(possible_expected_placements.contains(&solution.placements), "Unexpected solution placements: {:?}", solution.placements);
}


#[test]
fn puzzle_err_too_many_pieces() {
    let puzzle_rows = 4;
    let puzzle_cols = 4;
    let pieces = Polyomino::vec_from_str("O5").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces);

    assert!(matches!(puzzle, Err(PuzzleError::TooManyPieces)), "Expected puzzle creation to fail due to too many pieces");
}

#[test]
fn puzzle_err_not_enough_pieces() {
    let puzzle_rows = 4;
    let puzzle_cols = 4;
    let pieces = Polyomino::vec_from_str("O3").unwrap();
    let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces);

    assert!(matches!(puzzle, Err(PuzzleError::NotEnoughPieces)), "Expected puzzle creation to fail due to too few pieces");
}

#[test]
fn puzzle_err_invalid_grid() {
    let row_col_pairs = vec![(0, 4), (4, 0), (0, 0)];
    for (puzzle_rows, puzzle_cols) in row_col_pairs {
        let pieces = Polyomino::vec_from_str("O3").unwrap();
        let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces);

        assert!(matches!(puzzle, Err(PuzzleError::InvalidGrid)), "Expected puzzle creation to fail due to invalid grid dimensions: {}x{}", puzzle_rows, puzzle_cols);
    }
}
