use std::fmt;

#[derive(Debug, Clone)]
pub struct Polyomino {
    width: u8,
    height: u8,
    bitmask: u16,
    rotations: Vec<Rotation>,
    squares_cache: [Vec<(u8, u8)>; 4],
}

/// These are the only valid rotations for a polyomino.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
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

        // Builds a list of the unique rotations for this polyomino.
        let unique_rotations = Self::get_unique_rotations(width, height, bitmask);

        // For each rotation, we can precompute the squares
        let squares_cache = [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270]
            .map(|r|
                Self::compute_squares(width, height, bitmask, r).collect()
            );

        Ok(Self { width, height, bitmask, rotations: unique_rotations, squares_cache })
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

    /// Returns an iterator over all the valid rotations for this polyomino.
    pub fn rot_iter(&self) -> impl Iterator<Item = Rotation> + '_ {
        self.rotations.iter().copied()
    }

    /// This builder function creates a vector of Polyominoes from a string representation of
    /// common tetromino shape letters. Each character in the string is converted to a Polyomino.
    ///
    /// You can also put a number (2-9) after a shape letter to indicate how many copies of that
    /// shape to create. For example, "J4TL2" is equivalent to "JJJJTLL"
    ///
    /// Example:
    /// ```
    /// use tetrosolve::Polyomino;
    /// let pieces = Polyomino::vec_from_str("TJLOZS").unwrap();
    /// let other_pieces = Polyomino::vec_from_str("J4TL2").unwrap();
    /// ```
    pub fn vec_from_str(s: &str) -> Result<Vec<Self>, ShapeError> {
        if s.is_empty() {
            return Err(ShapeError::EmptyInput);
        }

        let mut result = Vec::new();
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            if c.is_ascii_alphabetic() {
                let shape = Polyomino::try_from(c)?;
                let mut count = 1;
                if let Some(&next_c) = chars.peek() {
                    if next_c.is_ascii_digit() {
                        count = next_c.to_digit(10).ok_or(ShapeError::UnknownShape)? as usize;
                        chars.next();
                    }
                }
                for _ in 0..count {
                    result.push(shape.clone());
                }
            }
        }
        Ok(result)
    }

    /// The area is defined as the number of squares that are set in the bitmask.
    pub fn area(&self) -> u8 {
        self.bitmask.count_ones() as u8
    }

    /// Access cached squares for a given rotation.
    pub fn squares(&self, rotation: Rotation) -> &[(u8, u8)] {
        &self.squares_cache[rotation as usize]
    }

    /// Provides iterator for all squares in this polyomino.
    /// Iteration order is identical to R0 rotation, and then a translation is applied to
    /// the coordinates based on the rotation.
    fn compute_squares(w: u8, h: u8, bitmask: u16, rotation: Rotation) -> impl Iterator<Item = (u8, u8)> {
        (0..h).flat_map(move |row| {
            (0..w).filter_map(move |col| {
                let index = (row * w + col) as usize;
                if (bitmask >> index) & 1 == 1 {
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

    fn get_unique_rotations(width: u8, height: u8, bitmask: u16) -> Vec<Rotation> {
        let mut unique_rotations = vec![Rotation::R0];

        let r90_bitmask = Self::rotate_bitmask(width, height, bitmask, Rotation::R90);
        let r180_bitmask = Self::rotate_bitmask(width, height, bitmask, Rotation::R180);
        let r270_bitmask = Self::rotate_bitmask(width, height, bitmask, Rotation::R270);

        // Check if R0 and R180 are the same
        if r180_bitmask != bitmask {
            unique_rotations.push(Rotation::R180);
        }

        // If square, check if R90 is the same as R0 or R180
        if width == height && r90_bitmask == bitmask {
            // R90 is the same as R0 for square polyominoes, so don't add.
        } else {
            // R90 is unique, so add it.
            unique_rotations.push(Rotation::R90);
        }

        // Check if R270 is unique compared to R90
        if r270_bitmask != r90_bitmask {
            unique_rotations.push(Rotation::R270);
        }

        unique_rotations
    }


    fn rotate_bitmask(width: u8, height: u8, bitmask: u16, rotation: Rotation) -> u16 {
        let mut rotated_bitmask = 0;

        let new_width = match rotation {
            Rotation::R0 | Rotation::R180 => width,
            Rotation::R90 | Rotation::R270 => height,
        };

        for row in 0..height {
            for col in 0..width {
                let index = (row * width + col) as usize;

                if ((bitmask >> index) & 1) == 1 {
                    let (new_row, new_col) = match rotation {
                        Rotation::R0 => (row, col),
                        Rotation::R90 => ((width - 1) - col, row),
                        Rotation::R180 => ((height - 1) - row, (width - 1) - col),
                        Rotation::R270 => (col, (height - 1) - row),
                    };

                    let new_index = (new_row * new_width + new_col) as usize;
                    rotated_bitmask |= 1 << new_index;
                }
            }
        }

        rotated_bitmask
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

impl PartialEq for Polyomino {
    fn eq(&self, other: &Self) -> bool {
        // Custom because we don't need to compare the rotations vector since it is derived.
        self.width == other.width && self.height == other.height && self.bitmask == other.bitmask
    }
}


#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use super::*;

    #[test]
    fn polyomino_creation() {
        let poly = Polyomino::try_from('T').unwrap();
        assert_eq!(poly.width, 3);
        assert_eq!(poly.height, 2);
        assert_eq!(poly.area(), 4);
    }

    #[test]
    fn polyominos_from_str(){
        let pieces = Polyomino::vec_from_str("TJLOZS").unwrap();
        let expected_pieces = vec![
            Polyomino::try_from('T').unwrap(),
            Polyomino::try_from('J').unwrap(),
            Polyomino::try_from('L').unwrap(),
            Polyomino::try_from('O').unwrap(),
            Polyomino::try_from('Z').unwrap(),
            Polyomino::try_from('S').unwrap(),
        ];
        assert_eq!(pieces, expected_pieces);
    }

    #[test]
    fn polyominos_from_str_with_reps(){
        let pieces = Polyomino::vec_from_str("T4SJ2").unwrap();
        let expected_pieces = vec![
            Polyomino::try_from('T').unwrap(),
            Polyomino::try_from('T').unwrap(),
            Polyomino::try_from('T').unwrap(),
            Polyomino::try_from('T').unwrap(),
            Polyomino::try_from('S').unwrap(),
            Polyomino::try_from('J').unwrap(),
            Polyomino::try_from('J').unwrap(),
        ];
        assert_eq!(pieces, expected_pieces);
    }

    #[test]
    fn squares_r0() {
        let poly = Polyomino::try_from('L').unwrap();
        // Should have the coordinates of the L shape in R0:
        // L shape in R0:
        // ■ □
        // ■ □
        // ■ ■
        let expected: HashSet<(u8, u8)> = vec![(0, 0), (1, 0), (2, 0), (2, 1)].into_iter().collect();
        let squares: HashSet<(u8, u8)> = poly.squares(Rotation::R0).iter().copied().collect();
        assert_eq!(squares, expected);
    }

    #[test]
    fn squares_r90() {
        let poly = Polyomino::try_from('L').unwrap();
        // Should have the coordinates of the L shape in R90:
        // L shape in R90:
        // □ □ ■
        // ■ ■ ■
        let expected: HashSet<(u8, u8)> = vec![(0, 2), (1, 0), (1, 1), (1, 2)].into_iter().collect();
        let squares: HashSet<(u8, u8)> = poly.squares(Rotation::R90).iter().copied().collect();
        assert_eq!(squares, expected);
    }

    #[test]
    fn squares_r180() {
        let poly = Polyomino::try_from('L').unwrap();
        // Should have the coordinates of the L shape in R180:
        // L shape in R180:
        // ■ ■
        // □ ■
        // □ ■
        let expected: HashSet<(u8, u8)> = vec![(0, 0), (0, 1), (1, 1), (2, 1)].into_iter().collect();
        let squares: HashSet<(u8, u8)> = poly.squares(Rotation::R180).iter().copied().collect();
        assert_eq!(squares, expected);
    }

    #[test]
    fn squares_r270() {
        let poly = Polyomino::try_from('L').unwrap();
        // Should have the coordinates of the L shape in R270:
        // L shape in R270:
        // ■ ■ ■
        // ■ □ □
        let expected: HashSet<(u8, u8)> = vec![(0, 0), (0, 1), (0, 2), (1, 0)].into_iter().collect();
        let squares: HashSet<(u8, u8)> = poly.squares(Rotation::R270).iter().copied().collect();
        assert_eq!(squares, expected);
    }

    #[test]
    fn unique_rotations_o() {
        let poly = Polyomino::try_from('O').unwrap();
        let unique_rotations: HashSet<Rotation> = poly.rot_iter().collect();
        let expected_rotations: HashSet<Rotation> = vec![Rotation::R0].into_iter().collect();
        assert_eq!(unique_rotations, expected_rotations);
    }

    #[test]
    fn unique_rotations_j() {
        let poly = Polyomino::try_from('J').unwrap();
        let unique_rotations: HashSet<Rotation> = poly.rot_iter().collect();
        let expected_rotations: HashSet<Rotation> = vec![Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270].into_iter().collect();
        assert_eq!(unique_rotations, expected_rotations);
    }

    #[test]
    fn unique_rotations_l() {
        let poly = Polyomino::try_from('L').unwrap();
        let unique_rotations: HashSet<Rotation> = poly.rot_iter().collect();
        let expected_rotations: HashSet<Rotation> = vec![Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270].into_iter().collect();
        assert_eq!(unique_rotations, expected_rotations);
    }

    #[test]
    fn unique_rotations_s() {
        let poly = Polyomino::try_from('S').unwrap();
        let unique_rotations: HashSet<Rotation> = poly.rot_iter().collect();
        let expected_rotations: HashSet<Rotation> = vec![Rotation::R0, Rotation::R90].into_iter().collect();
        assert_eq!(unique_rotations, expected_rotations);
    }

    #[test]
    fn unique_rotations_z() {
        let poly = Polyomino::try_from('Z').unwrap();
        let unique_rotations: HashSet<Rotation> = poly.rot_iter().collect();
        let expected_rotations: HashSet<Rotation> = vec![Rotation::R0, Rotation::R90].into_iter().collect();
        assert_eq!(unique_rotations, expected_rotations);
    }

    #[test]
    fn unique_rotations_t() {
        let poly = Polyomino::try_from('T').unwrap();
        let unique_rotations: HashSet<Rotation> = poly.rot_iter().collect();
        let expected_rotations: HashSet<Rotation> = vec![Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270].into_iter().collect();
        assert_eq!(unique_rotations, expected_rotations);
    }
}
