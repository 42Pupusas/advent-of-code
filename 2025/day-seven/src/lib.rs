#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
#![allow(clippy::missing_errors_doc)]

#[derive(Debug)]
pub enum DaySevenError {
    InvalidCell(u8),
    CouldNotParseWidth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TachyonCell {
    Empty,
    Splitter,
    Beam,
}
impl From<u8> for TachyonCell {
    fn from(cell: u8) -> Self {
        match cell {
            b'S' | b'|' => Self::Beam,
            b'^' => Self::Splitter,
            _ => Self::Empty,
        }
    }
}
impl std::fmt::Display for TachyonCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "."),
            Self::Splitter => write!(f, "^"),
            Self::Beam => write!(f, "|"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TachyonGrid {
    height: usize,
    width: usize,
    grid: Vec<TachyonCell>,
    old_grid: Vec<TachyonCell>,
}
impl TachyonGrid {
    pub fn iter(&self) -> impl Iterator<Item = &TachyonCell> {
        self.grid.iter()
    }
    #[must_use]
    pub const fn height(&self) -> usize {
        self.height
    }
    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }
    #[must_use]
    pub fn get(&self, pos: usize) -> Option<&TachyonCell> {
        self.grid.get(pos)
    }
    pub fn advance_tachyon_beam(&mut self) {
        self.grid.iter_mut().enumerate().for_each(|(pos, cell)| {
            if matches!(cell, TachyonCell::Beam)
                && let Some(cell_below) = self.old_grid.get_mut(pos + self.width)
            {
                match cell_below {
                    TachyonCell::Empty => *cell_below = TachyonCell::Beam,
                    TachyonCell::Splitter => {
                        if let Some(cell_diagonal_left) =
                            self.old_grid.get_mut(pos + self.width - 1)
                            && TachyonCell::Empty == *cell_diagonal_left
                        {
                            *cell_diagonal_left = TachyonCell::Beam;
                        }
                        if let Some(cell_diagonal_right) =
                            self.old_grid.get_mut(pos + self.width + 1)
                            && TachyonCell::Empty == *cell_diagonal_right
                        {
                            *cell_diagonal_right = TachyonCell::Beam;
                        }
                    }
                    TachyonCell::Beam => {}
                }
            }
        });
        std::mem::swap(&mut self.old_grid, &mut self.grid);
    }

    pub fn new(input: &str) -> Result<Self, DaySevenError> {
        let height = input.trim().lines().count();
        let width = input
            .lines()
            .next()
            .map(|line| line.trim().len())
            .ok_or(DaySevenError::CouldNotParseWidth)?;
        let grid = input
            .lines()
            .flat_map(|line| {
                line.trim()
                    .as_bytes()
                    .iter()
                    .map(|cell| TachyonCell::from(*cell))
            })
            .collect::<Vec<_>>();
        Ok(Self {
            height,
            width,
            grid: grid.clone(),
            old_grid: grid,
        })
    }
}
impl std::fmt::Display for TachyonGrid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for line in self.grid.chunks(self.width) {
            for cell in line {
                write!(f, "{cell}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pascals_triangle_solution() {
        let mut splits_index = vec![0; TEST_INPUT.lines().next().unwrap().len()];
        let mut splits_count = 0;

        TEST_INPUT.lines().for_each(|line| {
            line.as_bytes()
                .iter()
                .map(|cell| TachyonCell::from(*cell))
                .enumerate()
                .for_each(|(pos, cell)| {
                    if TachyonCell::Beam == cell && splits_index.iter().all(|&cell| cell == 0) {
                        splits_index[pos] = 1;
                    }
                    if TachyonCell::Splitter == cell && splits_index[pos] == 1 {
                        if pos == 0 {
                            splits_index[pos] = 0;
                            splits_index[pos + 1] = 1;
                        } else if pos == splits_index.len() - 1 {
                            splits_index[pos] = 0;
                            splits_index[pos - 1] = 1;
                        } else {
                            splits_index[pos] = 0;
                            splits_index[pos - 1] = 1;
                            splits_index[pos + 1] = 1;
                        }
                        splits_count += 1;
                    }
                });
        });
        assert_eq!(splits_count, 21);
    }

    #[test]
    fn split_beams() {
        let mut grid = TachyonGrid::new(TEST_INPUT).expect("Failed to parse input");
        loop {
            let beams_before = grid
                .grid
                .iter()
                .filter(|cell| **cell == TachyonCell::Beam)
                .count();
            grid.advance_tachyon_beam();
            // move cursor to previous height lines to clear the screen
            println!();
            for _ in 0..=grid.height {
                print!("\x1b[1;1H");
                // delete the whole line
                print!("\x1b[2K");
            }
            println!("{grid}");
            let _ = std::io::Write::flush(&mut std::io::stdout());
            std::thread::sleep(std::time::Duration::from_millis(50));
            let beams_after = grid
                .grid
                .iter()
                .filter(|cell| **cell == TachyonCell::Beam)
                .count();
            if beams_before == beams_after {
                break;
            }
        }
        let full_splits = grid
            .grid
            .iter()
            .enumerate()
            .filter(|(_, cell)| **cell == TachyonCell::Splitter)
            .filter(|(pos, _cell)| {
                grid.grid
                    .get(pos - grid.width)
                    .is_some_and(|cell| *cell == TachyonCell::Beam)
            })
            .count();
        assert_eq!(full_splits, 21);
    }

    #[test]
    fn advance_tachyon_beam() {
        let mut grid = TachyonGrid::new(TEST_INPUT).expect("Failed to parse input");
        assert_eq!(grid.grid.len(), grid.height * grid.width);
        grid.advance_tachyon_beam();
        println!("{grid}");
        assert_eq!(grid.grid.len(), grid.height * grid.width);
        assert_eq!(
            grid.grid
                .iter()
                .filter(|cell| **cell == TachyonCell::Beam)
                .count(),
            2
        );
        grid.advance_tachyon_beam();
        println!("{grid}");
        assert_eq!(grid.grid.len(), grid.height * grid.width);
        assert!(
            grid.grid
                .iter()
                .filter(|cell| **cell == TachyonCell::Beam)
                .count()
                == 4
        );
    }
    const TEST_INPUT: &str = r".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";
    #[test]
    fn parse_input() {
        let grid = TachyonGrid::new(TEST_INPUT).expect("Failed to parse input");
        assert_eq!(grid.height, 16);
        assert_eq!(grid.width, 15);
        assert_eq!(grid.grid.len(), grid.height * grid.width);
        println!("{grid}");
    }
}
