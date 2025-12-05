#![warn(clippy::all, clippy::pedantic, clippy::nursery)]

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DayFourError {
    NotADescriptionChar(u8),
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum GridDescription {
    Empty,
    RollOfPaper(bool),
}
impl TryFrom<u8> for GridDescription {
    type Error = DayFourError;
    fn try_from(c: u8) -> Result<Self, Self::Error> {
        match c {
            b'.' => Ok(Self::Empty),
            b'@' => Ok(Self::RollOfPaper(false)),
            des => Err(DayFourError::NotADescriptionChar(des)),
        }
    }
}
impl std::fmt::Display for GridDescription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "."),
            Self::RollOfPaper(true) => write!(f, "x"),
            Self::RollOfPaper(false) => write!(f, "@"),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct GridPosition {
    x: i32,
    y: i32,
}

pub struct PaperGrid {
    width: i32,
    height: i32,
    old_grid: Vec<GridDescription>,
    grid: Vec<GridDescription>,
}
impl PaperGrid {
    #[must_use]
    pub fn count(&self, des: GridDescription) -> usize {
        self.grid.iter().filter(|d| **d == des).count()
    }

    const OFFSETS: [(i32, i32); 8] = [
        (-1, -1),
        (0, -1),
        (1, -1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ];

    #[must_use]
    pub fn is_pos_movable(width: i32, grid: &[GridDescription], p: i32) -> bool {
        let mut blocked = 0;
        let px = p % width;

        for (x, y) in Self::OFFSETS {
            if x == -1 && px == 0 {
                continue;
            } // left edge
            if x == 1 && px == width - 1 {
                continue;
            } // right edge
            if usize::try_from(p + x + y * width)
                .ok()
                .and_then(|p| grid.get(p))
                .is_some_and(|d| matches!(d, GridDescription::RollOfPaper(_)))
            {
                blocked += 1;
            }
            if blocked >= 4 {
                return false;
            }
        }
        true
    }

    pub fn mark(&mut self) {
        self.old_grid
            .iter_mut()
            .enumerate()
            .filter(|(p, d)| {
                !matches!(d, GridDescription::Empty)
                    && Self::is_pos_movable(self.width, &self.grid, i32::try_from(*p).unwrap_or(0))
            })
            .for_each(|(_p, d)| *d = GridDescription::RollOfPaper(true));
        std::mem::swap(&mut self.old_grid, &mut self.grid);
    }

    pub fn move_rolls(&mut self) -> usize {
        let mut count = 0;
        self.old_grid.iter().enumerate().for_each(|(p, d)| {
            if matches!(d, GridDescription::RollOfPaper(_))
                && Self::is_pos_movable(self.width, &self.old_grid, i32::try_from(p).unwrap_or(0))
            {
                self.grid[p] = GridDescription::Empty;
                count += 1;
            } else {
                self.grid[p] = *d;
            }
        });
        std::mem::swap(&mut self.old_grid, &mut self.grid);
        count
    }

    #[must_use]
    pub fn parse(grid: &str) -> Self {
        let height = grid.lines().count().try_into().unwrap_or(0);
        let width = grid
            .lines()
            .next()
            .map_or(0, str::len)
            .try_into()
            .unwrap_or(0);
        let grid = grid
            .lines()
            .flat_map(|line| {
                line.as_bytes().iter().filter_map(move |c| {
                    GridDescription::try_from(*c)
                        .inspect_err(|e| {
                            eprintln!("Error parsing char at {e:#?}");
                        })
                        .ok()
                })
            })
            .collect::<Vec<_>>();
        Self {
            width,
            height,
            old_grid: grid.clone(),
            grid,
        }
    }
    pub fn print(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
                let pos = x + y * self.width;
                let des = usize::try_from(pos)
                    .ok()
                    .and_then(|p| self.grid.get(p))
                    .unwrap_or(&GridDescription::Empty);
                print!("{des}");
            }
            println!();
        }
        let _ = std::io::Write::flush(&mut std::io::stdout());
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_rolls_until_you_cant_move_any_more() {
        let mut grid = PaperGrid::parse(TEST_GRID);
        #[cfg(debug_assertions)]
        grid.print();
        let mut total_moved = 0;
        loop {
            #[cfg(debug_assertions)]
            grid.print();
            let moved = grid.move_rolls();
            if moved == 0 {
                break;
            }
            total_moved += moved;
            #[cfg(debug_assertions)]
            grid.print();
        }
        assert_eq!(total_moved, 43);
    }

    #[test]
    fn mark_grid() {
        let mut grid = PaperGrid::parse(TEST_GRID);
        grid.print();
        grid.mark();
        grid.print();
        assert_eq!(grid.count(GridDescription::RollOfPaper(true)), 13);
    }

    const TEST_GRID: &str = r"..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";

    #[test]
    fn parse_grid() {
        let grid = PaperGrid::parse(TEST_GRID);
        grid.print();
    }
}
