use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Grid<T: Copy> {
    rows: u8,
    cols: u8,
    pub cells: Vec<T>,
}

#[derive(Debug)]
pub enum GridError {
    OutOfBounds,
}


impl<T: Copy> Grid<T> {
    pub fn new(rows: u8, cols: u8, default: T) -> Self {
        Self { rows, cols, cells: vec![default; (rows as usize) * (cols as usize)] }
    }

    pub fn rows(&self) -> u8 {
        self.rows
    }

    pub fn cols(&self) -> u8 {
        self.cols
    }

    pub fn set(&mut self, row: u8, col: u8, value: T) -> Result<(), GridError> {
        let index = self.index(row, col)?;
        self.cells[index] = value;
        Ok(())
    }

    pub fn get(&self, row: u8, col: u8) -> Result<T, GridError> {
        let index = self.index(row, col)?;
        Ok(self.cells[index])
    }

    fn index(&self, row: u8, col: u8) -> Result<usize, GridError> {
        if row >= self.rows || col >= self.cols {
            return Err(GridError::OutOfBounds);
        }
        Ok((row as usize) * (self.cols as usize) + (col as usize))
    }
}

impl fmt::Display for Grid<bool> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let h = self.rows;
        let w = self.cols;

        for row in 0..h {
            let row_offset = row * w;
            for col in 0..w {
                let index = (row_offset + col) as usize;
                let cell = if self.cells[index] { "■ " } else { "□ " };
                write!(f, "{}", cell)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl fmt::Display for Grid<u32> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let h = self.rows;
        let w = self.cols;

        for row in 0..h {
            let row_offset = row * w;
            for col in 0..w {
                let index = (row_offset + col) as usize;
                let cell = self.cells[index];
                write!(f, "{:5}", cell)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
