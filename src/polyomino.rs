use std::fmt;

#[derive(Debug)]
pub struct Polyomino {
    width: u8,
    height: u8,
    bitmask: u16,
}

/// These are the only valid rotations for a polyomino.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Rotation {
    R0,
    R90,
    R180,
    R270,
}

#[derive(Debug)]
pub enum ShapeError {
    EmptyInput,
    UnknownShape,
    InvalidBitmask,
    TooLarge
}

impl Polyomino {
    pub fn new(width: u8, height: u8, bitmask: u16) -> Result<Self, ShapeError> {
        // Check: Width and height must be greater than 0
        if width == 0 || height == 0 {
            return Err(ShapeError::UnknownShape);
        }

        // Check: Total bits must not exceed 16 (since bitmask is u16)
        let total_bits: u16 = (width as u16) * (height as u16);
        if total_bits > 16 {
            return Err(ShapeError::TooLarge);
        }

        // Check: Bitmask must fit within the specified width and height
        let max_bitmask = (1 << (width * height)) - 1;
        if (bitmask & !max_bitmask) != 0 {
            return Err(ShapeError::InvalidBitmask);
        }

        Ok(Self { width, height, bitmask })
    }

    /// Provides the number of rows in the polyomino following a specific rotation.
    pub fn rotated_rows(&self, rotation: Rotation) -> u8 {
        match rotation {
            Rotation::R0 | Rotation::R180 => self.height,
            Rotation::R90 | Rotation::R270 => self.width,
        }
    }

    /// Provides the number of columns in the polyomino following a specific rotation.
    pub fn rotated_cols(&self, rotation: Rotation) -> u8 {
        match rotation {
            Rotation::R0 | Rotation::R180 => self.width,
            Rotation::R90 | Rotation::R270 => self.height,
        }
    }

    /// This builder function creates a vector of Polyominoes from a string representation of
    /// common tetromino shape letters. Each character in the string is converted to a Polyomino.
    ///
    /// Example:
    /// ```
    /// use tetrosolve::Polyomino;
    /// let pieces = Polyomino::vec_from_str("TJLOZS").unwrap();
    /// ```
    pub fn vec_from_str(s: &str) -> Result<Vec<Self>, ShapeError> {
        if s.is_empty() {
            return Err(ShapeError::EmptyInput);
        }

        s.chars()
            .map(|c| Self::try_from(c))
            .collect()
    }

    /// The area is defined as the number of squares that are set in the bitmask.
    pub fn area(&self) -> u8 {
        self.bitmask.count_ones() as u8
    }

    /// Provides iterator for all squares in this polyomino.
    /// Iteration order is identical to R0 rotation, and then a translation is applied to
    /// the coordinates based on the rotation.
    pub fn squares(&self, rotation: Rotation) -> impl Iterator<Item = (u8, u8)> {
        let h = self.height;
        let w = self.width;

        (0..h).flat_map(move |row| {
            (0..w).filter_map(move |col| {
                let index = (row * w + col) as usize;
                if (self.bitmask >> index) & 1 == 1 {
                    match rotation {
                        Rotation::R0 => Some((row, col)),
                        Rotation::R90 => Some(((w - 1) - col, row)),
                        Rotation::R180 => Some(((h - 1) - row, (w - 1) - col)),
                        Rotation::R270 => Some((col, (h - 1) - row)),
                    }
                } else {
                    None
                }
            })
        })
    }
}

impl TryFrom<char> for Polyomino {
    type Error = ShapeError;

    /// Helper function to create a Polyomino from a character representation.
    /// This maps to the common tetromino shapes for convenience.
    ///
    /// Example:
    /// ```
    /// use tetrosolve::Polyomino;
    ///
    /// let poly = Polyomino::try_from('T').unwrap();
    /// println!("{}", poly);
    /// ```
    fn try_from(s: char) -> Result<Self, ShapeError> {
        let upperc = s.to_ascii_uppercase();

        match upperc {
            'I' => Ok(Polyomino::new(1, 4, 0b1111)?),
            'O' => Ok(Polyomino::new(2, 2, 0b11_11)?),
            'T' => Ok(Polyomino::new(3, 2, 0b010_111)?),
            'S' => Ok(Polyomino::new(3, 2, 0b011_110)?),
            'Z' => Ok(Polyomino::new(3, 2, 0b110_011)?),
            'J' => Ok(Polyomino::new(2, 3, 0b11_10_10)?),
            'L' => Ok(Polyomino::new(2, 3, 0b11_01_01)?),
            _ => Err(ShapeError::UnknownShape),
        }
    }
}

impl fmt::Display for Polyomino {
    /// Displays the polyomino as a grid of squares.
    ///
    /// # Example:
    /// ```
    /// use tetrosolve::Polyomino;
    ///
    /// let poly = Polyomino::try_from('T').unwrap();
    /// println!("{}", poly);
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let h = self.height;
        let w = self.width;

        // Render the polyomino from top to bottom, left to right
        for row in 0..h {
            let row_offset = row * w;
            for col in 0..w {
                let index = row_offset + col;
                if (self.bitmask >> index) & 1 == 1 {
                    write!(f, "■ ")?;
                } else {
                    write!(f, "□ ")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use super::*;

    #[test]
    fn test_polyomino_creation() {
        let poly = Polyomino::try_from('T').unwrap();
        assert_eq!(poly.width, 3);
        assert_eq!(poly.height, 2);
        assert_eq!(poly.area(), 4);
    }

    #[test]
    fn test_squares_r0() {
        let poly = Polyomino::try_from('L').unwrap();
        // Should have the coordinates of the L shape in R0:
        // L shape in R0:
        // ■ □
        // ■ □
        // ■ ■
        let expected: HashSet<(u8, u8)> = vec![(0, 0), (1, 0), (2, 0), (2, 1)].into_iter().collect();
        let squares: HashSet<(u8, u8)> = poly.squares(Rotation::R0).collect();
        assert_eq!(squares, expected);
    }

    #[test]
    fn test_squares_r90() {
        let poly = Polyomino::try_from('L').unwrap();
        // Should have the coordinates of the L shape in R90:
        // L shape in R90:
        // □ □ ■
        // ■ ■ ■
        let expected: HashSet<(u8, u8)> = vec![(0, 2), (1, 0), (1, 1), (1, 2)].into_iter().collect();
        let squares: HashSet<(u8, u8)> = poly.squares(Rotation::R90).collect();
        assert_eq!(squares, expected);
    }

    #[test]
    fn test_squares_r180() {
        let poly = Polyomino::try_from('L').unwrap();
        // Should have the coordinates of the L shape in R180:
        // L shape in R180:
        // ■ ■
        // □ ■
        // □ ■
        let expected: HashSet<(u8, u8)> = vec![(0, 0), (0, 1), (1, 1), (2, 1)].into_iter().collect();
        let squares: HashSet<(u8, u8)> = poly.squares(Rotation::R180).collect();
        assert_eq!(squares, expected);
    }

    #[test]
    fn test_squares_r270() {
        let poly = Polyomino::try_from('L').unwrap();
        // Should have the coordinates of the L shape in R270:
        // L shape in R270:
        // ■ ■ ■
        // ■ □ □
        let expected: HashSet<(u8, u8)> = vec![(0, 0), (0, 1), (0, 2), (1, 0)].into_iter().collect();
        let squares: HashSet<(u8, u8)> = poly.squares(Rotation::R270).collect();
        assert_eq!(squares, expected);
    }
}
