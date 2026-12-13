use std::fmt;
use crate::polyomino::Polyomino;

/// A puzzle is a grid size and set of polyomino pieces.
pub struct Puzzle<'a> {
    rows: u8,
    cols: u8,
    pieces: &'a [Polyomino],
}

#[derive(Debug)]
pub enum PuzzleError {
    InvalidGrid,
    NotEnoughPieces,
    TooManyPieces,
}

impl<'a> Puzzle<'a> {
    pub fn new(rows: u8, cols: u8, pieces: &'a [Polyomino]) -> Result<Self, PuzzleError> {
        // Check: Grid must have non-zero dimensions
        if rows == 0 || cols == 0 {
            return Err(PuzzleError::InvalidGrid);
        }

        // Check: The sum of the areas of the pieces must exactly equal the area of the grid
        let grid_area = (rows as u16) * (cols as u16);
        let pieces_area: u16 = pieces.iter().map(|p| p.area() as u16).sum();
        if pieces_area < grid_area {
            return Err(PuzzleError::NotEnoughPieces);
        }
        if pieces_area > grid_area {
            return Err(PuzzleError::TooManyPieces);
        }

        Ok(Self { rows, cols, pieces })
    }

    pub fn rows(&self) -> u8 {
        self.rows
    }

    pub fn cols(&self) -> u8 {
        self.cols
    }

    pub fn pieces(&self) -> &[Polyomino] {
        self.pieces
    }
}

impl<'a> fmt::Display for Puzzle<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Puzzle Grid: {}x{}", self.cols, self.rows)?;
        writeln!(f, "Puzzle Pieces:")?;
        for (i, piece) in self.pieces.iter().enumerate() {
            writeln!(f, "Piece {}:\n{}", i + 1, piece)?;
        }
        Ok(())
    }
}