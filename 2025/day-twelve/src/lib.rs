#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
#![allow(clippy::missing_errors_doc)]

#[derive(Debug)]
pub enum DayTwelveError {
    NoIdLine,
    TileParseError(u8),
    NumParseError(std::num::ParseIntError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GiftBitmask(u16);
impl std::ops::Deref for GiftBitmask {
    type Target = u16;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl std::ops::DerefMut for GiftBitmask {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl GiftBitmask {
    #[must_use]
    pub const fn position_is_gift(&self, position: usize) -> bool {
        (self.0 >> position) & 1 == 1
    }

    const ROT_90: [usize; 9] = [6, 3, 0, 7, 4, 1, 8, 5, 2];
    const ROT_180: [usize; 9] = [8, 7, 6, 5, 4, 3, 2, 1, 0];
    const ROT_270: [usize; 9] = [2, 5, 8, 1, 4, 7, 0, 3, 6];
    const REFLECT_X: [usize; 9] = [6, 7, 8, 3, 4, 5, 0, 1, 2];
    const REFLECT_Y: [usize; 9] = [2, 1, 0, 5, 4, 3, 8, 7, 6];

    #[must_use]
    pub fn all_orientations(&self) -> Vec<Self> {
        let mut bitmasks = vec![
            self.rotate_90(),
            self.rotate_180(),
            self.rotate_270(),
            self.reflect_x(),
            self.reflect_y(),
            self.rotate_90().reflect_x(),
            self.rotate_90().reflect_y(),
            self.rotate_180().reflect_x(),
            self.rotate_180().reflect_y(),
            self.rotate_270().reflect_x(),
            self.rotate_270().reflect_y(),
            self.reflect_x().reflect_y(),
        ];
        bitmasks.sort();
        bitmasks.dedup();
        bitmasks
    }

    #[must_use]
    pub fn rotate_90(&self) -> Self {
        Self(
            Self::ROT_90
                .iter()
                .enumerate()
                .fold(0, |mut out, (new, old)| {
                    let bit = (self.0 >> *old) & 1;
                    out |= bit << new;
                    out
                }),
        )
    }
    #[must_use]
    pub fn rotate_180(&self) -> Self {
        Self(
            Self::ROT_180
                .iter()
                .enumerate()
                .fold(0, |mut out, (new, old)| {
                    let bit = (self.0 >> *old) & 1;
                    out |= bit << new;
                    out
                }),
        )
    }
    #[must_use]
    pub fn rotate_270(&self) -> Self {
        Self(
            Self::ROT_270
                .iter()
                .enumerate()
                .fold(0, |mut out, (new, old)| {
                    let bit = (self.0 >> *old) & 1;
                    out |= bit << new;
                    out
                }),
        )
    }
    #[must_use]
    pub fn reflect_x(&self) -> Self {
        Self(
            Self::REFLECT_X
                .iter()
                .enumerate()
                .fold(0, |mut out, (new, old)| {
                    let bit = (self.0 >> *old) & 1;
                    out |= bit << new;
                    out
                }),
        )
    }
    #[must_use]
    pub fn reflect_y(&self) -> Self {
        Self(
            Self::REFLECT_Y
                .iter()
                .enumerate()
                .fold(0, |mut out, (new, old)| {
                    let bit = (self.0 >> *old) & 1;
                    out |= bit << new;
                    out
                }),
        )
    }
}
const MASK_9: u16 = (1 << 9) - 1;
impl std::str::FromStr for GiftBitmask {
    type Err = DayTwelveError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            *s.trim()
                .lines()
                .flat_map(|line| line.trim().as_bytes())
                .enumerate()
                .fold(Self(0), |mut acc: Self, (gift_pos, gift_byte)| {
                    if *gift_byte == b'#' {
                        *acc |= 1 << gift_pos;
                    }

                    acc
                })
                & MASK_9,
        ))
    }
}
impl std::fmt::Display for GiftBitmask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..3 {
            for col in 0..3 {
                let i = row * 3 + col;
                let is_gift = ((self.0 >> i) & 1) != 0;
                write!(f, "{}", if is_gift { '#' } else { '.' })?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeTile {
    Gift,
    Empty,
}
impl TryFrom<&u8> for TreeTile {
    type Error = DayTwelveError;
    fn try_from(value: &u8) -> Result<Self, Self::Error> {
        match value {
            b'.' => Ok(Self::Empty),
            b'#' => Ok(Self::Gift),
            _ => Err(DayTwelveError::TileParseError(*value)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GiftTranslation {
    Clockwise,
    CounterClockwise,
    Reflection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChristmasGift {
    pub id: u8,
    pub shape: [TreeTile; 9],
    pub old_shape: [TreeTile; 9],
}

impl Default for ChristmasGift {
    fn default() -> Self {
        Self {
            id: 0,
            shape: [
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
            ],
            old_shape: [
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
                TreeTile::Empty,
            ],
        }
    }
}
impl ChristmasGift {
    pub const fn rotate_clockwise(&mut self) {
        self.old_shape[2] = self.shape[0];
        self.old_shape[5] = self.shape[1];
        self.old_shape[8] = self.shape[2];
        self.old_shape[1] = self.shape[3];
        self.old_shape[4] = self.shape[4]; // the center doesn't move
        self.old_shape[7] = self.shape[5];
        self.old_shape[0] = self.shape[6];
        self.old_shape[3] = self.shape[7];
        self.old_shape[6] = self.shape[8];
        std::mem::swap(&mut self.shape, &mut self.old_shape);
    }
    pub const fn rotate_counterclockwise(&mut self) {
        self.old_shape[6] = self.shape[0];
        self.old_shape[3] = self.shape[1];
        self.old_shape[0] = self.shape[2];
        self.old_shape[7] = self.shape[3];
        self.old_shape[4] = self.shape[4]; // the center doesn't move
        self.old_shape[1] = self.shape[5];
        self.old_shape[8] = self.shape[6];
        self.old_shape[5] = self.shape[7];
        self.old_shape[2] = self.shape[8];
        std::mem::swap(&mut self.shape, &mut self.old_shape);
    }
    pub const fn reflect_x(&mut self) {
        self.old_shape[0] = self.shape[2];
        self.old_shape[1] = self.shape[1];
        self.old_shape[2] = self.shape[0];
        self.old_shape[3] = self.shape[5];
        self.old_shape[4] = self.shape[4]; // the center doesn't move
        self.old_shape[5] = self.shape[3];
        self.old_shape[6] = self.shape[8];
        self.old_shape[7] = self.shape[7];
        self.old_shape[8] = self.shape[6];
        std::mem::swap(&mut self.shape, &mut self.old_shape);
    }
    pub const fn reflect_y(&mut self) {
        self.old_shape[0] = self.shape[6];
        self.old_shape[1] = self.shape[7];
        self.old_shape[2] = self.shape[8];
        self.old_shape[3] = self.shape[3];
        self.old_shape[4] = self.shape[4]; // the center doesn't move
        self.old_shape[5] = self.shape[5];
        self.old_shape[6] = self.shape[0];
        self.old_shape[7] = self.shape[1];
        self.old_shape[8] = self.shape[2];
        std::mem::swap(&mut self.shape, &mut self.old_shape);
    }
}
impl std::str::FromStr for ChristmasGift {
    type Err = DayTwelveError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();
        let id = lines
            .next()
            .ok_or(DayTwelveError::NoIdLine)?
            .split(':')
            .next()
            .ok_or(DayTwelveError::NoIdLine)?
            .parse::<u8>()
            .map_err(DayTwelveError::NumParseError)?;
        let mut shape = [TreeTile::Empty; 9];
        for (i, line) in lines.flat_map(|line| line.trim().as_bytes()).enumerate() {
            shape[i] = TreeTile::try_from(line)?;
        }
        Ok(Self {
            id,
            shape,
            old_shape: shape,
        })
    }
}
impl std::fmt::Display for ChristmasGift {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..3 {
            for x in 0..3 {
                let tile = self.shape[y * 3 + x];
                match tile {
                    TreeTile::Gift => write!(f, "#")?,
                    TreeTile::Empty => write!(f, ".")?,
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeField {
    pub x: usize,
    pub y: usize,
    pub gift_counts: Vec<usize>,
}
impl std::str::FromStr for TreeField {
    type Err = DayTwelveError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (size_str, gift_counts_str) = s.split_once(':').ok_or(DayTwelveError::NoIdLine)?;
        let (x_str, y_str) = size_str
            .trim()
            .split_once('x')
            .ok_or(DayTwelveError::NoIdLine)?;
        let x = x_str
            .parse::<usize>()
            .map_err(DayTwelveError::NumParseError)?;
        let y = y_str
            .parse::<usize>()
            .map_err(DayTwelveError::NumParseError)?;
        let count = gift_counts_str
            .split_whitespace()
            .filter_map(|count_str| count_str.parse::<usize>().ok())
            .collect::<Vec<_>>();
        Ok(Self {
            x,
            y,
            gift_counts: count,
        })
    }
}
impl std::fmt::Display for TreeField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Needs: ")?;
        for (gift_num, gift_count) in self.gift_counts.iter().enumerate() {
            if *gift_count == 0 {
                continue;
            }
            write!(f, "{gift_count} of Gift_{gift_num} ")?;
        }
        writeln!(f)?;
        for y in 0..self.y {
            for x in 0..self.x {
                write!(f, ".")?;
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
    fn test_naive() {
        let tree_fields = std::fs::read_to_string("../puzzles/d12s1.txt")
            .expect("Could not read file")
            .split("\n\n")
            .skip(6)
            .flat_map(|tile_chunk| {
                tile_chunk
                    .trim()
                    .lines()
                    .map(str::trim)
                    .filter_map(|tile_line| {
                        tile_line
                            .parse::<TreeField>()
                            .inspect_err(|e| println!("Error parsing line {tile_line}: {e:#?}"))
                            .ok()
                    })
            })
            .collect::<Vec<_>>();
        let valid_fields = tree_fields
            .iter()
            .filter(|tree_field| {
                let total_blocks_fit_without_packing = tree_field.x / 3 * tree_field.y / 3;
                let blocks_that_need_to_be_packed = tree_field.gift_counts.iter().sum::<usize>();
                total_blocks_fit_without_packing >= blocks_that_need_to_be_packed
            })
            .count();
        assert_eq!(valid_fields, 2);
    }

    #[test]
    fn test_fields() {
        let bitmasks = TEST_FILE
            .split("\n\n")
            .take(6)
            .filter_map(|tile_line| {
                let (id, bitmask) = tile_line.split_once(':')?;
                println!("Bitmask: {bitmask}");
                bitmask.parse::<GiftBitmask>().ok()
            })
            .collect::<Vec<_>>();
        let tree_fields = TEST_FILE
            .split("\n\n")
            .skip(6)
            .flat_map(|tile_chunk| {
                tile_chunk
                    .trim()
                    .lines()
                    .map(str::trim)
                    .filter_map(|tile_line| {
                        tile_line
                            .parse::<TreeField>()
                            .inspect_err(|e| println!("Error parsing line {tile_line}: {e:#?}"))
                            .ok()
                    })
            })
            .collect::<Vec<_>>();

        for tree_field in tree_fields {
            let masks = &bitmasks;
            let needs_gifts = tree_field
                .gift_counts
                .iter()
                .enumerate()
                .flat_map(move |(i, count)| (0..*count).map(move |_| &masks[i]))
                .collect::<Vec<_>>();
            for gift in needs_gifts {
                println!("{gift}");
            }
        }
    }

    #[test]
    fn test_bitmask_placements() {
        let bitmask_1 = TEST_PIECE_1
            .split_once(':')
            .unwrap()
            .1
            .parse::<GiftBitmask>()
            .unwrap();
        let bitmask_2 = TEST_PIECE_2
            .split_once(':')
            .unwrap()
            .1
            .parse::<GiftBitmask>()
            .unwrap();
        let tree_field = TreeField {
            x: 4,
            y: 4,
            gift_counts: Vec::new(),
        };

        let all_placements = bitmask_1
            .all_orientations()
            .into_iter()
            .flat_map(|bitmask| {
                let mut placements = Vec::new();
                for tree_row in 0..tree_field.y - 2 {
                    for tree_col in 0..tree_field.x - 2 {
                        let mut gift_tiles = Vec::new();
                        for i in 0..9 {
                            if bitmask.position_is_gift(i) {
                                let gift_row = i / 3;
                                let gift_col = i % 3;
                                let absolute_row = tree_row + gift_row;
                                let absolute_col = tree_col + gift_col;
                                let board_idx = absolute_row * tree_field.x + absolute_col;
                                gift_tiles.push(board_idx);
                            }
                        }
                        placements.push(gift_tiles);
                    }
                }
                placements
            })
            .collect::<Vec<_>>();
        let all_placements_2 = bitmask_2
            .all_orientations()
            .into_iter()
            .flat_map(|bitmask| {
                let mut placements = Vec::new();
                for tree_row in 0..tree_field.y - 2 {
                    for tree_col in 0..tree_field.x - 2 {
                        let mut gift_tiles = Vec::new();
                        for i in 0..9 {
                            if bitmask.position_is_gift(i) {
                                let gift_row = i / 3;
                                let gift_col = i % 3;
                                let absolute_row = tree_row + gift_row;
                                let absolute_col = tree_col + gift_col;
                                let board_idx = absolute_row * tree_field.x + absolute_col;
                                gift_tiles.push(board_idx);
                            }
                        }
                        placements.push(gift_tiles);
                    }
                }
                placements
            })
            .collect::<Vec<_>>();

        for placements_one in &all_placements {
            for placements_two in &all_placements_2 {
                if placements_one == placements_two {
                    println!("Fitting placements!");
                }
            }
        }
    }

    #[test]
    fn test_bitmask_rotations() {
        let bitmask = TEST_PIECE_1
            .split_once(':')
            .unwrap()
            .1
            .parse::<GiftBitmask>()
            .unwrap();
        for bitmask in bitmask.all_orientations() {
            println!("{bitmask}");
        }
    }

    #[test]
    fn test_bitmask() {
        let bitmasks = TEST_FILE
            .split("\n\n")
            .take(6)
            .filter_map(|tile_line| {
                let (id, bitmask) = tile_line.split_once(':')?;
                println!("Bitmask: {bitmask}");
                bitmask.parse::<GiftBitmask>().ok()
            })
            .collect::<Vec<_>>();
        assert_eq!(bitmasks.len(), 6);
        for (i, bitmask) in bitmasks.iter().enumerate() {
            println!("Bitmask {i}");
            println!("{bitmask}");
        }
    }

    const TEST_PIECE_1: &str = r"4:
###
#..
###";

    const TEST_PIECE_2: &str = r"4:
###
#.#
#.#";

    const TEST_PIECE_3: &str = r"4:
###
..#
###";

    const TEST_PIECE_4: &str = r"4:
#.#
#.#
###";

    #[test]
    fn test_rotate() {
        let mut gift_1 = TEST_PIECE_1.parse::<ChristmasGift>().unwrap();
        let default_gift_1 = TEST_PIECE_1.parse::<ChristmasGift>().unwrap();
        let gift_2 = TEST_PIECE_2.parse::<ChristmasGift>().unwrap();
        let gift_3 = TEST_PIECE_3.parse::<ChristmasGift>().unwrap();
        let gift_4 = TEST_PIECE_4.parse::<ChristmasGift>().unwrap();
        gift_1.rotate_clockwise();
        assert_eq!(gift_1.shape, gift_2.shape);
        gift_1.rotate_clockwise();
        assert_eq!(gift_1.shape, gift_3.shape);
        gift_1.rotate_clockwise();
        assert_eq!(gift_1.shape, gift_4.shape);
        gift_1.rotate_counterclockwise();
        assert_eq!(gift_1.shape, gift_3.shape);
        gift_1.rotate_counterclockwise();
        assert_eq!(gift_1.shape, gift_2.shape);
        gift_1.rotate_counterclockwise();
        assert_eq!(gift_1.shape, default_gift_1.shape);
        gift_1.reflect_y();
        assert_eq!(gift_1.shape, default_gift_1.shape);
        gift_1.reflect_x();
        assert_eq!(gift_1.shape, gift_3.shape);
    }

    const TEST_FILE: &str = r"0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2";
    #[test]
    fn it_works() {
        let tiles = TEST_FILE
            .split("\n\n")
            .take(6)
            .filter_map(|tile_line| tile_line.parse::<ChristmasGift>().ok())
            .collect::<Vec<_>>();
        assert_eq!(tiles.len(), 6);
        for (i, tile) in tiles.iter().enumerate() {
            println!("Tile {i}");
            println!("{tile}");
        }
        let fields = TEST_FILE
            .split("\n\n")
            .skip(6)
            .flat_map(|tile_chunk| {
                tile_chunk
                    .trim()
                    .lines()
                    .map(str::trim)
                    .filter_map(|tile_line| {
                        tile_line
                            .parse::<TreeField>()
                            .inspect_err(|e| println!("Error parsing line {tile_line}: {e:#?}"))
                            .ok()
                    })
            })
            .collect::<Vec<_>>();
        assert_eq!(fields.len(), 3);
        for (i, field) in fields.iter().enumerate() {
            println!("Field {i}");
            println!("{field}");
        }
    }
}
