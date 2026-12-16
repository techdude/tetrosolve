use crate::{grid::{Grid, GridError}, polyomino::{Polyomino, Rotation}, puzzle::Puzzle};

#[derive(Debug, PartialEq, Copy, Clone)]
pub struct Placement {
    pub row: u8,
    pub col: u8,
    pub rotation: Rotation,
}

#[derive(Debug)]
pub struct Solution {
    pub placements: Vec<Placement>,
}

/// Solves the given puzzle and returns a solution if one exists.
/// The solution contains the placements of each piece in the order they were provided in the puzzle.
/// If no solution exists, returns None.
///
/// Example:
/// ```
/// use tetrosolve::{Polyomino, Puzzle, solve};
/// let puzzle_rows = 2;
/// let puzzle_cols = 4;
/// let puzzle_pieces = "LL";
/// let pieces: Vec<Polyomino> = Polyomino::vec_from_str(puzzle_pieces).unwrap();
/// let puzzle = Puzzle::new(puzzle_rows, puzzle_cols, &pieces).unwrap();
/// let solution = solve(&puzzle);
/// ```
pub fn solve(puzzle: &Puzzle) -> Option<Solution> {
    // Empty puzzle case: If there are no pieces, then the only solution is an empty placement list.
    if puzzle.pieces().is_empty() {
        return Some(Solution { placements: Vec::new() });
    }

    let grid_state = Grid::new(puzzle.rows(), puzzle.cols(), false);
    match solver_core(&grid_state, &puzzle.pieces()) {
        Ok(Some(mut solution)) => {
            solution.reverse();
            Some(Solution { placements: solution })
        },
        _ => None,
    }
}

/// Converts a solution's placements into a grid representation for display.
/// The grid cells contain index values of the piece numbers.
pub fn solution_to_grid(puzzle: &Puzzle, placements: &[Placement]) -> Result<Grid<u32>, GridError> {
    let mut grid = Grid::new(puzzle.rows(), puzzle.cols(), u32::MAX); // Use u32::MAX to represent empty cells
    for (i, (piece, placement)) in puzzle.pieces().iter().zip(placements.iter()).enumerate() {
        grid = place_piece(grid, piece, placement, i as u32)?;
    }
    Ok(grid)
}

/// Recursive solver attempts to place one piece on the grid in a legal position, and
/// recursively calls itself to place the next piece. If all pieces are placed successfully,
/// it is a solution.
///
/// The return order of the placements is in reverse order of the pieces in the puzzle
/// (for efficiency when appending to the solution vector). The `solve()` caller must reverse the order
/// before returning the solution to the user.
#[cfg(feature = "recursive-solver")]
fn solver_core(grid_state: &Grid<bool>, pieces_remaining: &[Polyomino]) -> Result<Option<Vec<Placement>>, GridError> {
    let current_piece = &pieces_remaining[0];
    let remaining_pieces = &pieces_remaining[1..];

    for rotation in current_piece.rot_iter() {
        // Compute more efficient bounds for the rows and columns we will check,
        // as the piece must be fully contained within the grid.
        let rot_rows = current_piece.rotated_rows(rotation);
        let rot_cols = current_piece.rotated_cols(rotation);
        if rot_cols > grid_state.cols() || rot_rows > grid_state.rows() {
            continue; // Skip this rotation if it doesn't fit in the grid.
        }
        let max_row = grid_state.rows() - rot_rows; // Can't overflow due to check above
        let max_col = grid_state.cols() - rot_cols; // ''

        for row in 0..=max_row {
            for col in 0..=max_col {
                let placement = Placement { row, col, rotation };
                if can_place_piece(grid_state, current_piece, &placement) {
                    if remaining_pieces.is_empty() {
                        // Solution found! Return the placement of this final piece.
                        return Ok(Some(vec![placement]));
                    } else {
                        // Save current grid with piece placed, and recursively attempt to place the remaining pieces.
                        stats_count!(grid_copy_count);
                        let new_grid_state = place_piece(grid_state.clone(), current_piece, &placement, true)?;
                        if let Some(mut solution) = solver_core(&new_grid_state, remaining_pieces)? {
                            solution.push(placement);
                            return Ok(Some(solution));
                        }
                    }
                }
            }
        }
    }

    Ok(None)
}


/// Stack solver performs the same algorithm, but uses an explicit stack.
#[cfg(feature = "stack-solver")]
fn solver_core(grid_state: &Grid<bool>, pieces_remaining: &[Polyomino]) -> Result<Option<Vec<Placement>>, GridError> {
    let mut grids = vec![grid_state.clone(); pieces_remaining.len()];
    let mut piece_states = vec![0; pieces_remaining.len()]; // Track the current placement index for each piece

    // Build vector of placements, and a grid
    let mut search_placements = Vec::new();
    for piece in pieces_remaining {
        let mut piece_placements = Vec::new();
        for rotation in piece.rot_iter() {
            let rot_rows = piece.rotated_rows(rotation);
            let rot_cols = piece.rotated_cols(rotation);
            if rot_cols > grid_state.cols() || rot_rows > grid_state.rows() {
                continue; // Skip this rotation if it doesn't fit in the grid.
            }
            let max_row = grid_state.rows() - rot_rows;
            let max_col = grid_state.cols() - rot_cols;

            for row in 0..=max_row {
                for col in 0..=max_col {
                    piece_placements.push(Placement { row, col, rotation });
                }
            }
        }
        search_placements.push(piece_placements);
    }

    let mut current_piece_index = 0;
    let mut current_placement_index = 0;
    loop {
        if current_placement_index >= search_placements[current_piece_index].len() {
            // No more placements for this piece, backtrack
            if current_piece_index == 0 {
                return Ok(None); // No solution found
            }
            current_piece_index -= 1;
            current_placement_index = piece_states[current_piece_index] + 1; // Move to the next placement for the previous piece
            continue;
        }

        let placement = search_placements[current_piece_index][current_placement_index];
        let current_piece = &pieces_remaining[current_piece_index];

        if can_place_piece(&grids[current_piece_index], current_piece, &placement) {
            piece_states[current_piece_index] = current_placement_index;
            if current_piece_index == pieces_remaining.len() - 1 {
                // All pieces placed successfully, return the solution
                let mut solution = Vec::new();
                for i in (0..pieces_remaining.len()).rev() {
                    solution.push(search_placements[i][piece_states[i]]);
                }
                return Ok(Some(solution));
            }

            stats_count!(grid_copy_count);
            let new_grid = place_piece(grids[current_piece_index].clone(), current_piece, &placement, true)?;
            grids[current_piece_index + 1] = new_grid;

            current_piece_index += 1;
            current_placement_index = 0;
        } else {
            // Move to the next placement for the current piece
            current_placement_index += 1;
        }
    }
}


/// Iterates through each position in the polynomino, and confirms that the corresponding position in the
/// grid is empty. If any position is occupied, return false.
fn can_place_piece(grid_state: &Grid<bool>, piece: &Polyomino, placement: &Placement) -> bool {
    stats_count!(can_place_piece_count);
    for (row_offset, col_offset) in piece.squares(placement.rotation) {
        let row = placement.row + row_offset;
        let col = placement.col + col_offset;

        match grid_state.get(row, col) {
            // Check: If the square is occupied, then the piece cannot be placed here.
            Ok(grid_val) => {
                if grid_val {
                    return false; // If the square is occupied, then the piece cannot be placed here.
                }
            },
            // Check: if the square is out of bounds for the grid, then the piece cannot be placed here.
            Err(_) => return false,
        }
    }
    // If there are no conflicts, then the piece can be placed here.
    true
}

fn place_piece<T: Copy>(mut grid_state: Grid<T>, piece: &Polyomino, placement: &Placement, value: T) -> Result<Grid<T>, GridError> {
    for (row_offset, col_offset) in piece.squares(placement.rotation) {
        let row = placement.row + row_offset;
        let col = placement.col + col_offset;
        grid_state.set(row, col, value)?;
    }
    Ok(grid_state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_can_place_piece() {

        // Test grid:
        // □ □ ■ ■
        // ■ □ □ ■
        // ■ ■ ■ ■
        // Test shape:
        // ■ ■ □
        // □ ■ ■
        let poly = Polyomino::try_from('Z').unwrap();
        let mut grid = Grid::new(3, 4, false);
        for (row, col) in vec![(0, 2), (0, 3), (1, 0), (1, 3), (2, 0), (2, 1), (2, 2), (2, 3)] {
            grid.set(row, col, true).unwrap();
        }

        // Confirm it can only be placed at (0, 0) with R0 and R180 rotations.
        for row in 0..grid.rows() {
            for col in 0..grid.cols() {
                for rotation in [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270] {
                    let placement = Placement { row, col, rotation };
                    let can_place = can_place_piece(&grid, &poly, &placement);
                    if row == 0 && col == 0 && (rotation == Rotation::R0 || rotation == Rotation::R180) {
                        assert_eq!(can_place, true, "Expected to be able to place piece at ({}, {}) with rotation {:?}", row, col, rotation);
                    } else {
                        assert_eq!(can_place, false, "Expected NOT to be able to place piece at ({}, {}) with rotation {:?}", row, col, rotation);
                    }
                }
            }
        }
    }

    #[test]
    fn test_place_piece_r0() {
        // Test grid starting:
        // □ □ □ ■
        // □ □ □ □
        // □ □ □ □
        // Test shape:
        // ■ ■ □
        // □ ■ ■
        // Place at (1, 1) with R0 rotation:
        // Expected grid after placement:
        // □ □ □ ■
        // □ ■ ■ □
        // □ □ ■ ■
        let rows = 3;
        let cols = 4;
        let poly: Polyomino = Polyomino::try_from('Z').unwrap();
        let mut grid = Grid::new(rows, cols, false);
        grid.set(0, 3, true).unwrap();
        let placement = Placement { row: 1, col: 1, rotation: Rotation::R0 };

        let new_grid = place_piece(grid.clone(), &poly, &placement, true).unwrap();

        let mut expected_grid = Grid::new(rows, cols, false);
        for (row, col) in vec![(0, 3), (1, 1), (1, 2), (2, 2), (2, 3)] {
            expected_grid.set(row, col, true).unwrap();
        }

        assert_eq!(new_grid, expected_grid, "The new grid does not match the expected grid after placement.\n{}", new_grid);
    }

    #[test]
    fn test_place_piece_r90() {
        // Test grid starting:
        // □ □ □ ■
        // □ □ □ □
        // □ □ □ □
        // Test shape:
        // ■ ■ ■
        // □ ■ □
        // Place at (0, 1) with R90 rotation:
        // Expected grid after placement:
        // □ ■ □ ■
        // □ ■ ■ □
        // □ ■ □ □
        let rows = 3;
        let cols = 4;
        let poly: Polyomino = Polyomino::try_from('T').unwrap();
        let mut grid = Grid::new(rows, cols, false);
        grid.set(0, 3, true).unwrap();
        let placement = Placement { row: 0, col: 1, rotation: Rotation::R90 };

        let new_grid = place_piece(grid.clone(), &poly, &placement, true).unwrap();

        let mut expected_grid = Grid::new(rows, cols, false);
        for (row, col) in vec![(0, 1), (0, 3), (1, 1), (1, 2), (2, 1)] {
            expected_grid.set(row, col, true).unwrap();
        }

        assert_eq!(new_grid, expected_grid, "The new grid does not match the expected grid after placement.\n{}", new_grid);
    }

    #[test]
    fn test_place_piece_r180() {
        // Test grid starting:
        // □ □ □ ■
        // □ □ □ □
        // □ □ □ □
        // Test shape:
        // ■ ■ ■
        // □ ■ □
        // Place at (1, 1) with R180 rotation:
        // Expected grid after placement:
        // □ □ □ ■
        // □ □ ■ □
        // □ ■ ■ ■
        let rows = 3;
        let cols = 4;
        let poly: Polyomino = Polyomino::try_from('T').unwrap();
        let mut grid = Grid::new(rows, cols, false);
        grid.set(0, 3, true).unwrap();
        let placement = Placement { row: 1, col: 1, rotation: Rotation::R180 };

        let new_grid = place_piece(grid.clone(), &poly, &placement, true).unwrap();

        let mut expected_grid = Grid::new(rows, cols, false);
        for (row, col) in vec![(0, 3), (1, 2), (2, 1), (2, 2), (2, 3)] {
            expected_grid.set(row, col, true).unwrap();
        }

        assert_eq!(new_grid, expected_grid, "The new grid does not match the expected grid after placement.\n{}", new_grid);
    }

    #[test]
    fn test_place_piece_r270() {
        // Test grid starting:
        // □ □ □ ■
        // □ □ □ □
        // □ □ □ □
        // Test shape:
        // ■ ■ ■
        // □ ■ □
        // Place at (1, 0) with R270 rotation:
        // Expected grid after placement:
        // □ □ □ ■
        // ■ ■ ■ □
        // ■ □ □ □
        let rows = 3;
        let cols = 4;
        let poly: Polyomino = Polyomino::try_from('L').unwrap();
        let mut grid = Grid::new(rows, cols, false);
        grid.set(0, 3, true).unwrap();
        let placement = Placement { row: 1, col: 0, rotation: Rotation::R270 };

        let new_grid = place_piece(grid.clone(), &poly, &placement, true).unwrap();

        let mut expected_grid = Grid::new(rows, cols, false);
        for (row, col) in vec![(0, 3), (1, 0), (1, 1), (1, 2), (2, 0)] {
            expected_grid.set(row, col, true).unwrap();
        }

        assert_eq!(new_grid, expected_grid, "The new grid does not match the expected grid after placement.\n{}", new_grid);
    }
}