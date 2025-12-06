use std::collections::{HashMap, HashSet};

fn main() {
    println!("Goodbye advent of code, day 25, merry XMAS!");
    let input = include_str!("../input.txt");
    let schematics = input
        .trim()
        .split("\n\n")
        .filter_map(|s| SchematicType::try_from(s).ok())
        .collect::<Vec<_>>();
    schematics.iter().for_each(|s| s.print());
    let locks = schematics
        .iter()
        .filter_map(|s| match s {
            SchematicType::Lock(s) => Some(s),
            _ => None,
        })
        .collect::<Vec<_>>();
    let keys = schematics
        .iter()
        .filter_map(|s| match s {
            SchematicType::Key(s) => Some(s),
            _ => None,
        })
        .collect::<Vec<_>>();
    let fitting_pairs = locks
        .iter()
        .flat_map(|lock| {
            keys.iter().filter_map(move |key| {
                if lock.overlaps(key) {
                    None
                } else {
                    Some((lock, key))
                }
            })
        })
        .collect::<Vec<_>>();
    fitting_pairs.iter().for_each(|(lock, key)| {
        println!("Fitting Lock:");
        lock.print();
        println!("Fitting Key:");
        key.print();
    });
    println!("Fitting pairs: {}", fitting_pairs.len());
}
enum SchematicType {
    Lock(Schematic),
    Key(Schematic),
}
impl SchematicType {
    fn print(&self) {
        match self {
            SchematicType::Lock(s) => {
                println!("Lock:");
                s.print();
            }
            SchematicType::Key(s) => {
                println!("Key:");
                s.print();
            }
        };
        println!();
    }
}
impl TryFrom<&str> for SchematicType {
    type Error = &'static str;
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        let mut schematic = Schematic::new();
        for (y, line) in s.trim().lines().enumerate() {
            for (x, c) in line.trim().chars().enumerate() {
                let tile = SchematicTile::try_from(c)?;
                schematic.insert(
                    SchematicPosition {
                        x: x as i32,
                        y: y as i32,
                    },
                    tile,
                );
            }
        }
        match schematic.is_lock_schematic() {
            true => Ok(SchematicType::Lock(schematic)),
            false => Ok(SchematicType::Key(schematic)),
        }
    }
}
pub trait SchematicSolver {
    fn is_lock_schematic(&self) -> bool;
    fn print(&self);
    fn schematic_width(&self) -> i32;
    fn schematic_height(&self) -> i32;
    fn overlaps(&self, other: &Self) -> bool;
}
type Schematic = HashMap<SchematicPosition, SchematicTile>;
impl SchematicSolver for Schematic {
    fn overlaps(&self, other: &Self) -> bool {
        let lock_tooth_set = self
            .iter()
            .filter_map(|(pos, tile)| match tile {
                SchematicTile::Tooth => Some(pos),
                _ => None,
            })
            .collect::<HashSet<_>>();
        let other_tooth_set = other
            .iter()
            .filter_map(|(pos, tile)| match tile {
                SchematicTile::Tooth => Some(pos),
                _ => None,
            })
            .collect::<HashSet<_>>();
        !lock_tooth_set.is_disjoint(&other_tooth_set)
    }
    fn schematic_width(&self) -> i32 {
        self.iter().map(|(pos, _)| pos.x).max().unwrap_or(0) + 1
    }
    fn schematic_height(&self) -> i32 {
        self.iter().map(|(pos, _)| pos.y).max().unwrap_or(0) + 1
    }
    fn is_lock_schematic(&self) -> bool {
        let first_row = self
            .iter()
            .filter(|(pos, _)| pos.y == 0)
            .map(|(_, tile)| tile)
            .collect::<Vec<_>>();
        first_row.iter().all(|tile| tile == &&SchematicTile::Tooth)
    }
    fn print(&self) {
        let width = self.schematic_width();
        let height = self.schematic_height();
        for y in 0..height {
            for x in 0..width {
                let tile = self
                    .get(&SchematicPosition { x, y })
                    .unwrap_or(&SchematicTile::Open);
                print!(
                    "{}",
                    match tile {
                        SchematicTile::Open => '.',
                        SchematicTile::Tooth => '#',
                    }
                );
            }
            println!();
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum SchematicTile {
    Open,
    Tooth,
}
impl TryFrom<char> for SchematicTile {
    type Error = &'static str;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(SchematicTile::Open),
            '#' => Ok(SchematicTile::Tooth),
            _ => Err("Invalid char"),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct SchematicPosition {
    x: i32,
    y: i32,
}

const TEST_INPUT: &str = r#"
#####
.####
.####
.####
.#.#.
.#...
.....

#####
##.##
.#.##
...##
...#.
...#.
.....

.....
#....
#....
#...#
#.#.#
#.###
#####

.....
.....
#.#..
###..
###.#
###.#
#####

.....
.....
.....
#....
#.#..
#.#.#
#####
"#;
