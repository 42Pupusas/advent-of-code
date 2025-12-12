#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
#![allow(clippy::missing_errors_doc)]

#[derive(Debug)]
pub enum DayNineError {
    NumParseError(std::num::ParseIntError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileColor {
    Red,
    Green,
    White,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TilePosition {
    pub x: usize,
    pub y: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let mut tiles = std::fs::read_to_string("../puzzles/d9s1.txt")
            .expect("Could not read file")
            .trim()
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .filter_map(|line| {
                let (x, y) = line.split_once(',')?;
                let position = TilePosition {
                    x: x.parse::<usize>().ok()?,
                    y: y.parse::<usize>().ok()?,
                };
                Some((position, TileColor::Red))
            })
            .collect::<std::collections::HashMap<_, _>>();
        assert_eq!(tiles.len(), 496);
        let max_x = tiles.keys().map(|tile| tile.x).max().unwrap();
        let max_y = tiles.keys().map(|tile| tile.y).max().unwrap();

        let green_tiles = tiles.keys().flat_map(|tile| {
            tiles
                .iter()
                .filter(move |(other_tile, _color)| tile != *other_tile)
                .flat_map(move |(other_tile, _color)| {
                    if tile.x == other_tile.x {
                        (tile.y + 1..other_tile.y)
                            .map(|y| TilePosition { x: tile.x, y })
                            .collect::<Vec<_>>()
                    } else if tile.y == other_tile.y {
                        (tile.x + 1..other_tile.x)
                            .map(|x| TilePosition { x, y: tile.y })
                            .collect::<Vec<_>>()
                    } else {
                        (0_usize..0_usize)
                            .map(|_| TilePosition { x: 0, y: 0 })
                            .collect::<Vec<_>>()
                    }
                })
        });
    }
}
