use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fmt::Display,
    ops::{Add, Sub},
};

fn main() {
    println!("Hello, advent of code, day 16!");
    println!(
        "This is a cheat day, props to github user @maneatingape for the amazing solutions repo!"
    );
    let input = include_str!("../input.txt");
    let maze = Maze::try_from(input).unwrap();
    println!("{}", maze);
    let (cost, steps) = maze.walk_maze();
    println!("Cost: {}, Steps: {}", cost, steps);
}
#[cfg(test)]
mod tests {
    const REINDEER_MAZE: &str = r#"
###############
#.......#....E#
#.#.###.#.###.#
#.....#.#...#.#
#.###.#####.#.#
#.#.#.......#.#
#.#.#####.###.#
#...........#.#
###.#.#####.#.#
#...#.....#.#.#
#.#.#.###.#.#.#
#.....#...#.#.#
#.###.#.#.#.#.#
#S..#.....#...#
###############
        "#;
    #[test]
    fn read_maze() {
        let maze = super::Maze::try_from(REINDEER_MAZE).unwrap();
        assert_eq!(maze.tiles.len(), 15 * 15);
        assert_eq!(maze.start, super::MazePosition { x: 1, y: 13 });
        assert_eq!(maze.end, super::MazePosition { x: 13, y: 1 });
    }
    #[test]
    fn walk_maze() {
        let maze = super::Maze::try_from(REINDEER_MAZE).unwrap();
        println!("{}", maze);
        let state = maze.walk_maze();
        assert_eq!(state, (7036, 36));
    }
}
const DIRECTIONS: [ReindeerDirection; 4] = [
    ReindeerDirection::Right,
    ReindeerDirection::Down,
    ReindeerDirection::Left,
    ReindeerDirection::Up,
];
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct State {}
// Implement the ordering to use BinaryHeap as a min-heap based on turns
struct Maze {
    tiles: HashMap<MazePosition, MazeTile>,
    start: MazePosition,
    end: MazePosition,
}
impl Maze {
    fn maze_width(&self) -> i64 {
        self.tiles.keys().map(|p| p.x).max().unwrap_or(0)
    }
    fn maze_height(&self) -> i64 {
        self.tiles.keys().map(|p| p.y).max().unwrap_or(0)
    }
    fn is_position_valid(&self, position: MazePosition) -> bool {
        self.tiles.contains_key(&position) && self.tiles[&position] != MazeTile::Wall
    }
    fn walk_maze(&self) -> (i64, usize) {
        let mut todo_first = VecDeque::new();
        let mut todo_second = VecDeque::new();
        let mut seen = HashMap::new();
        for position in self.tiles.keys() {
            seen.insert(*position, [std::i64::MAX; 4]);
        }
        let mut lowest = std::i64::MAX;
        todo_first.push_back((self.start, 0, 0));
        seen.insert(self.start, [std::i64::MAX; 4]);

        while !todo_first.is_empty() {
            while let Some((position, direction, cost)) = todo_first.pop_front() {
                if cost >= lowest {
                    continue;
                }
                if position == self.end {
                    lowest = cost;
                    continue;
                }

                // -1.rem_euclid(4) = 3
                let left = (direction + 3) % 4;
                let right = (direction + 1) % 4;
                let next = [
                    (position + DIRECTIONS[direction], direction, cost + 1),
                    (position, left, cost + 1000),
                    (position, right, cost + 1000),
                ];

                for tuple @ (next_position, next_direction, next_cost) in next {
                    if self.is_position_valid(next_position)
                        && next_cost < seen[&next_position][next_direction]
                    {
                        // Find the next bucket.
                        if next_direction == direction {
                            todo_first.push_back(tuple);
                        } else {
                            todo_second.push_back(tuple);
                        }
                        seen.entry(next_position).and_modify(|entry| {
                            entry[next_direction] = next_cost;
                        });
                    }
                }
            }

            (todo_first, todo_second) = (todo_second, todo_first);
        }
        // Backwards BFS
        let mut todo = VecDeque::new();
        let mut path: HashMap<MazePosition, bool> = HashMap::new();
        for position in self.tiles.keys() {
            path.insert(*position, false);
        }

        // Lowest paths can arrive at end node in multiple directions.
        for direction in 0..4 {
            if seen[&self.end][direction] == lowest {
                todo.push_back((self.end, direction, lowest));
            }
        }

        while let Some((position, direction, cost)) = todo.pop_front() {
            path.insert(position, true);
            if position == self.start {
                continue;
            }

            // Reverse direction and subtract cost.
            let left = (direction + 3) % 4;
            let right = (direction + 1) % 4;
            let next = [
                (position - DIRECTIONS[direction], direction, cost - 1),
                (position, left, cost - 1000),
                (position, right, cost - 1000),
            ];

            for (next_position, next_direction, next_cost) in next {
                // Trace our cost step by step so it will exactly match possible paths.
                if next_cost == seen[&next_position][next_direction] {
                    todo.push_back((next_position, next_direction, next_cost));
                    // Set cost back to `u32::MAX` to prevent redundant path explorations.
                    seen.get_mut(&next_position).unwrap()[next_direction] = std::i64::MAX;
                }
            }
        }

        (lowest, path.values().filter(|&&b| b).count())
    }
}
impl Display for Maze {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.maze_height() + 1 {
            for x in 0..self.maze_width() + 1 {
                let position = MazePosition { x, y };
                let tile = self.tiles.get(&position).unwrap();
                let c = match tile {
                    MazeTile::Wall => '#',
                    MazeTile::Empty => '.',
                    MazeTile::Start => 'S',
                    MazeTile::End => 'E',
                };
                write!(f, "{}", c)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ReindeerDirection {
    Up,
    Down,
    Left,
    Right,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Reindeer {
    position: MazePosition,
    direction: ReindeerDirection,
}
impl Reindeer {
    fn next_possible_positions(&self, maze: &Maze) -> Vec<MazePosition> {
        let mut positions = Vec::new();
        let mut next_position = self.position;
        match self.direction {
            ReindeerDirection::Up => next_position.y -= 1,
            ReindeerDirection::Down => next_position.y += 1,
            ReindeerDirection::Left => next_position.x -= 1,
            ReindeerDirection::Right => next_position.x += 1,
        }
        if let Some(tile) = maze.tiles.get(&next_position) {
            if *tile != MazeTile::Wall {
                positions.push(next_position);
            }
        }
        positions
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum MazeTile {
    Wall,
    Empty,
    Start,
    End,
}
impl From<char> for MazeTile {
    fn from(c: char) -> Self {
        match c {
            '#' => MazeTile::Wall,
            '.' => MazeTile::Empty,
            'S' => MazeTile::Start,
            'E' => MazeTile::End,
            _ => panic!("Invalid character"),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct MazePosition {
    x: i64,
    y: i64,
}
impl Sub<ReindeerDirection> for MazePosition {
    type Output = MazePosition;
    fn sub(self, direction: ReindeerDirection) -> Self::Output {
        match direction {
            ReindeerDirection::Up => MazePosition {
                x: self.x,
                y: self.y + 1,
            },
            ReindeerDirection::Down => MazePosition {
                x: self.x,
                y: self.y - 1,
            },
            ReindeerDirection::Left => MazePosition {
                x: self.x + 1,
                y: self.y,
            },
            ReindeerDirection::Right => MazePosition {
                x: self.x - 1,
                y: self.y,
            },
        }
    }
}
impl Add<ReindeerDirection> for MazePosition {
    type Output = MazePosition;
    fn add(self, direction: ReindeerDirection) -> Self::Output {
        match direction {
            ReindeerDirection::Up => MazePosition {
                x: self.x,
                y: self.y - 1,
            },
            ReindeerDirection::Down => MazePosition {
                x: self.x,
                y: self.y + 1,
            },
            ReindeerDirection::Left => MazePosition {
                x: self.x - 1,
                y: self.y,
            },
            ReindeerDirection::Right => MazePosition {
                x: self.x + 1,
                y: self.y,
            },
        }
    }
}
impl TryFrom<&str> for Maze {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut tiles = HashMap::new();
        let mut start = None;
        let mut end = None;
        for (y, line) in value.trim().lines().enumerate() {
            for (x, c) in line.trim().chars().enumerate() {
                let position = MazePosition {
                    x: x as i64,
                    y: y as i64,
                };
                let tile = MazeTile::from(c);
                match tile {
                    MazeTile::Start => {
                        if start.is_some() {
                            return Err("Multiple start positions");
                        }
                        start = Some(position);
                    }
                    MazeTile::End => {
                        if end.is_some() {
                            return Err("Multiple end positions");
                        }
                        end = Some(position);
                    }
                    _ => {}
                }
                tiles.insert(position, tile);
            }
        }
        let start = start.ok_or("No start position")?;
        let end = end.ok_or("No end position")?;
        Ok(Maze { tiles, start, end })
    }
}
