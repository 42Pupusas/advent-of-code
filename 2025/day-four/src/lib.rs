#![warn(clippy::all, clippy::pedantic, clippy::nursery)]

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DayFourError {
    NotADescriptionChar(u8),
}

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

pub struct PaperGrid(std::collections::HashMap<GridPosition, GridDescription>);
impl PaperGrid {
    #[must_use]
    pub fn count(&self, des: GridDescription) -> usize {
        self.0.iter().filter(|(_p, d)| **d == des).count()
    }

    #[must_use]
    pub fn is_pos_movable(
        grid: &std::collections::HashMap<GridPosition, GridDescription>,
        p: GridPosition,
    ) -> bool {
        [
            grid.get(&GridPosition { x: p.x, y: p.y - 1 })
                .is_some_and(|d| matches!(d, GridDescription::RollOfPaper(_))),
            grid.get(&GridPosition { x: p.x, y: p.y + 1 })
                .is_some_and(|d| matches!(d, GridDescription::RollOfPaper(_))),
            grid.get(&GridPosition { x: p.x - 1, y: p.y })
                .is_some_and(|d| matches!(d, GridDescription::RollOfPaper(_))),
            grid.get(&GridPosition { x: p.x + 1, y: p.y })
                .is_some_and(|d| matches!(d, GridDescription::RollOfPaper(_))),
            grid.get(&GridPosition {
                x: p.x + 1,
                y: p.y + 1,
            })
            .is_some_and(|d| matches!(d, GridDescription::RollOfPaper(_))),
            grid.get(&GridPosition {
                x: p.x + 1,
                y: p.y - 1,
            })
            .is_some_and(|d| matches!(d, GridDescription::RollOfPaper(_))),
            grid.get(&GridPosition {
                x: p.x - 1,
                y: p.y - 1,
            })
            .is_some_and(|d| matches!(d, GridDescription::RollOfPaper(_))),
            grid.get(&GridPosition {
                x: p.x - 1,
                y: p.y + 1,
            })
            .is_some_and(|d| matches!(d, GridDescription::RollOfPaper(_))),
        ]
        .iter()
        .filter(|b| **b)
        .count()
            < 4
    }

    pub fn mark(&mut self) {
        let grid = self.0.clone();

        self.0
            .iter_mut()
            .filter(|(p, d)| {
                !matches!(d, GridDescription::Empty) && Self::is_pos_movable(&grid, **p)
            })
            .for_each(|(_p, d)| *d = GridDescription::RollOfPaper(true));
    }

    pub fn move_rolls(&mut self) -> usize {
        let grid = self.0.clone();

        self.0
            .iter_mut()
            .filter(|(p, d)| {
                matches!(d, GridDescription::RollOfPaper(true)) && Self::is_pos_movable(&grid, **p)
            })
            .map(|(_p, d)| {
                *d = GridDescription::Empty;
            })
            .count()
    }

    #[must_use]
    pub fn parse(grid: &str) -> Self {
        Self(
            grid.lines()
                .enumerate()
                .flat_map(|(y, line)| {
                    line.as_bytes()
                        .iter()
                        .enumerate()
                        .filter_map(move |(x, c)| {
                            let des = GridDescription::try_from(*c)
                                .inspect_err(|e| {
                                    eprintln!("Error parsing char at ({x}, {y}): {e:#?}");
                                })
                                .ok()?;
                            let pos = GridPosition {
                                x: i32::try_from(x).ok()?,
                                y: i32::try_from(y).ok()?,
                            };
                            Some((pos, des))
                        })
                })
                .fold(std::collections::HashMap::new(), |mut acc, (pos, des)| {
                    acc.insert(pos, des);
                    acc
                }),
        )
    }
    pub fn print(&self) {
        let x_len = self.0.keys().map(|p| p.x).max().unwrap_or(0);
        let y_len = self.0.keys().map(|p| p.y).max().unwrap_or(0);
        for y in 0..=y_len {
            for x in 0..=x_len {
                let pos = GridPosition { x, y };
                let des = self.0.get(&pos).unwrap_or(&GridDescription::Empty);
                print!("{des}");
            }
            println!();
        }
        println!();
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
            grid.mark();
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
