#![warn(clippy::all, clippy::pedantic, clippy::nursery)]

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DayOneError {
    InvalidRotationChar(String),
    InvalidRotationNumber(std::num::ParseIntError),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct DialLock {
    pos: u64,
    size: u64,
}

impl DialLock {
    /// Reads a sequence of rotations from a string and returns the number of clicks that pass
    /// through zero.
    ///
    /// # Errors
    ///
    /// Returns an error if any line in the sequence is invalid.
    pub fn read_sequence_with_clicks(&mut self, sequence: &str) -> Result<(u64, u64), DayOneError> {
        sequence.lines().try_fold((0, 0), |acc, line| {
            let rotation = line.parse::<Rotation>().inspect_err(|e| {
                println!("Error parsing line {line}: {e:#?}");
            })?;
            let did_wrap = self.rotate(rotation);
            let did_click = u64::from(self.zero_click());
            dbg!(&did_wrap, &did_click);
            Ok((acc.0 + did_wrap + did_click, acc.1 + 1))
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

    const fn ai_rotate(&mut self, rotation: Rotation) -> u64 {
        let size = self.size;
        let pos_before = self.pos;

        // decompose steps into whole cycles + remainder
        let (q, r) = match rotation {
            Rotation::Right(steps) | Rotation::Left(steps) => (steps / size, steps % size),
        };

        // compute wraps using only small sums (pos_before < size, r < size => pos_before + r < 2*size)
        let mut did_wrap = match rotation {
            Rotation::Right(_) => {
                let crosses = (pos_before + r) >= size; // strict > would ignore exact hits
                q + (if crosses { 1 } else { 0 })
            }
            Rotation::Left(_) => {
                if pos_before == 0 {
                    0 // per your rule: starting at 0 never counts as a wrap when going left
                } else {
                    let crosses = r > pos_before;
                    q + (if crosses { 1 } else { 0 })
                }
            }
        };

        // compute final position (safe arithmetic)
        let final_pos = match rotation {
            Rotation::Right(_) => (pos_before + r) % size,
            Rotation::Left(_) => {
                // pos_before - r in modulo space; avoid negative by adding size first
                if r == 0 {
                    pos_before
                } else {
                    (pos_before + size - r) % size
                }
            }
        };

        // If we landed exactly on 0 and steps > 0, it should NOT count as a wrap.
        // (This removes the false "wrap + click" when you land exactly at 0.)
        let steps_nonzero = match rotation {
            Rotation::Right(steps) | Rotation::Left(steps) => steps > 0,
        };
        if steps_nonzero && final_pos == 0 && did_wrap > 0 {
            did_wrap -= 1;
        }

        // perform the actual rotation (unchanged semantics)
        match rotation {
            Rotation::Left(steps) => {
                let steps = steps % size;
                if self.pos >= steps {
                    self.pos -= steps;
                } else {
                    self.pos = self.pos + size - steps;
                }
            }
            Rotation::Right(steps) => {
                self.pos = (self.pos + steps) % size;
            }
        }

        did_wrap
    }

    const fn rotate(&mut self, rotation: Rotation) -> u64 {
        let mut full_rotations = match rotation {
            Rotation::Right(steps) | Rotation::Left(steps) => steps / self.size,
        };
        match rotation {
            Rotation::Left(steps) => {
                let steps = steps % self.size;
                if self.pos >= steps {
                    self.pos -= steps;
                } else {
                    if self.pos != 0 {
                        full_rotations += 1;
                    }
                    self.pos = self.pos + self.size - steps;
                }
            }
            Rotation::Right(steps) => {
                if self.pos + (steps % self.size) > self.size {
                    full_rotations += 1;
                }
                self.pos = (self.pos + steps) % self.size;
            }
        }
        full_rotations
    }
    #[must_use]
    const fn zero_click(&self) -> bool {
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
    Left(u64),
    Right(u64),
}
impl Rotation {
    const fn steps(&self) -> f64 {
        match self {
            Self::Left(steps) => -(*steps as f64),
            Self::Right(steps) => *steps as f64,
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
        let mut lock = DialLock { pos: 0, size: 100 };
        let clicks = lock.read_sequence_with_clicks("R1000");
        assert_eq!(clicks, Ok((10, 1)));
        assert_eq!(lock.pos, 50);
    }
}
