#![warn(clippy::all, clippy::pedantic, clippy::nursery)]

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DayOneError {
    InvalidRotationChar(String),
    InvalidRotationNumber(std::num::ParseIntError),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct DialLock {
    pos: i32,
    size: i32,
}

impl DialLock {
    /// Reads a sequence of rotations from a string and returns the number of clicks that pass
    /// through zero.
    ///
    /// # Errors
    ///
    /// Returns an error if any line in the sequence is invalid.
    pub fn read_sequence_with_clicks(&mut self, sequence: &str) -> Result<(i32, i32), DayOneError> {
        sequence.lines().try_fold((0, 0), |acc, line| {
            let rotation = line.parse::<Rotation>().inspect_err(|e| {
                println!("Error parsing line {line}: {e:#?}");
            })?;
            let did_wrap = self.rotate(rotation);
            Ok((acc.0 + did_wrap, acc.1 + 1))
        })
    }
    /// Reads a sequence of rotations from a string and returns the number of clicks that pass
    /// through zero.
    ///
    /// # Errors
    ///
    /// Returns an error if any line in the sequence is invalid.
    pub fn read_sequence(&mut self, sequence: &str) -> Result<(usize, usize), DayOneError> {
        sequence.lines().try_fold((0, 0), |acc, line| {
            let rotation = line.parse::<Rotation>().inspect_err(|e| {
                println!("Error parsing line {line}: {e:#?}");
            })?;
            let _ = self.rotate(rotation);
            Ok((acc.0 + usize::from(self.zero_click()), acc.1 + 1))
        })
    }

    const fn rotate(&mut self, rotation: Rotation) -> i32 {
        let mut zeroes = 0;
        let distance = rotation.steps();
        if self.pos == 0 && distance < 0 {
            zeroes -= 1;
        }
        self.pos += distance;
        zeroes += self.pos.div_euclid(self.size).abs();
        self.pos = self.pos.rem_euclid(self.size);
        if self.pos == 0 && distance < 0 {
            zeroes += 1;
        }
        zeroes
    }
    #[must_use]
    const fn zero_click(self) -> bool {
        self.pos == 0
    }
}

impl Default for DialLock {
    fn default() -> Self {
        Self { pos: 50, size: 100 }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Rotation {
    Left(i32),
    Right(i32),
}
impl Rotation {
    const fn steps(self) -> i32 {
        match self {
            Self::Left(steps) => -steps,
            Self::Right(steps) => steps,
        }
    }
}
impl std::str::FromStr for Rotation {
    type Err = DayOneError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (dir, steps) = s.split_at(1);
        let steps = steps.parse().map_err(DayOneError::InvalidRotationNumber)?;
        match dir {
            "L" => Ok(Self::Left(steps)),
            "R" => Ok(Self::Right(steps)),
            _ => Err(DayOneError::InvalidRotationChar(s.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_SEQUENCE: &str = r"L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

    #[test]
    fn simple_rotation_check() {
        let mut lock = DialLock { pos: 11, size: 100 };
        lock.rotate(Rotation::Right(8));
        assert_eq!(lock.pos, 19);
        lock.rotate(Rotation::Left(19));
        assert_eq!(lock.pos, 0);
    }
    #[test]
    fn rotate_left_one_from_zero() {
        let mut lock = DialLock { pos: 0, size: 100 };
        lock.rotate(Rotation::Left(1));
        assert_eq!(lock.pos, 99);
    }
    #[test]
    fn rotate_right_one_from_99() {
        let mut lock = DialLock { pos: 99, size: 100 };
        lock.rotate(Rotation::Right(1));
        assert_eq!(lock.pos, 0);
    }
    #[test]
    fn rotate_wrapping_both() {
        let mut lock = DialLock { pos: 5, size: 100 };
        lock.rotate(Rotation::Left(10));
        assert_eq!(lock.pos, 95);
        lock.rotate(Rotation::Right(5));
        assert_eq!(lock.pos, 0);
    }
    #[test]
    fn count_clicks_in_sequence() {
        let mut lock = DialLock::default();
        let clicks = lock.read_sequence(TEST_SEQUENCE);
        assert_eq!(clicks, Ok((3, 10)));
    }

    #[test]
    fn read_test_file() {
        let file = std::fs::read_to_string("../puzzles/d1s1.txt").expect("Could not read file");
        println!("{}", file.len());
        let lines = file.lines().count();
        assert_eq!(lines, 4352);
    }

    #[test]
    fn read_test_file_with_clicks() {
        let mut lock = DialLock::default();
        let clicks = lock.read_sequence_with_clicks(TEST_SEQUENCE);
        assert_eq!(clicks, Ok((6, 10)));
    }
    #[test]
    fn rotate_a_lot() {
        let mut lock = DialLock { pos: 50, size: 100 };
        let clicks = lock.read_sequence_with_clicks("R1000");
        assert_eq!(clicks, Ok((10, 1)));
        assert_eq!(lock.pos, 50);
    }
}
