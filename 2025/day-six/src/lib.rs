#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
#![allow(clippy::missing_errors_doc)]

#[derive(Debug)]
pub enum DaySixError {
    InvalidInput,
    InvalidMathOp,
    IoError(std::io::Error),
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub enum MathOp {
    Add,
    Mul,
}
impl TryFrom<&[u8]> for MathOp {
    type Error = DaySixError;
    fn try_from(op: &[u8]) -> Result<Self, Self::Error> {
        match op {
            b"+" => Ok(Self::Add),
            b"*" => Ok(Self::Mul),
            _ => Err(DaySixError::InvalidMathOp),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MathExpression {
    op: Option<MathOp>,
    operands: Vec<u64>,
}
impl MathExpression {
    #[must_use]
    pub fn eval(&self) -> u64 {
        match self.op {
            Some(MathOp::Add) => self.operands.iter().sum(),
            Some(MathOp::Mul) => self.operands.iter().product(),
            None => 0,
        }
    }
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        self.operands.len() == 2 && self.op.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MathHomework(Vec<MathExpression>);
impl MathHomework {
    pub fn iter(&self) -> impl Iterator<Item = &MathExpression> {
        self.0.iter()
    }
    pub fn new(input: &str) -> Result<Self, DaySixError> {
        let mut ops_slice = input
            .lines()
            .next()
            .map(str::split_ascii_whitespace)
            .map(|split| {
                split
                    .into_iter()
                    .map(|_| MathExpression::default())
                    .collect::<Vec<_>>()
            })
            .ok_or(DaySixError::InvalidInput)?;

        input.lines().for_each(|line| {
            if line.contains('*') {
                line.split_whitespace()
                    .enumerate()
                    .for_each(|(j, num_str)| {
                        ops_slice[j].op = num_str.as_bytes().try_into().ok();
                    });
            } else {
                line.split_ascii_whitespace()
                    .enumerate()
                    .for_each(|(j, num_str)| {
                        ops_slice[j]
                            .operands
                            .push(unsafe { num_str.trim().parse::<u64>().unwrap_unchecked() });
                    });
            }
        });
        Ok(Self(ops_slice))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub struct CephalopodNumber<const N: usize> {
    pub column: usize,
    pub bytes: [u8; N],
}

impl<const N: usize> Default for CephalopodNumber<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> CephalopodNumber<N> {
    #[must_use]
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self {
            column: 0,
            bytes: [0; N],
        }
    }
    pub fn digit(&self) -> u64 {
        self.bytes[..N - 1]
            .iter()
            .copied()
            .filter(u8::is_ascii_digit)
            .fold(0, |mut acc, digit| {
                acc = acc * 10 + u64::from(digit - b'0');
                acc
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solve_as_cephalopod_numbers() {
        let mut homework = Vec::<CephalopodNumber<4>>::new();

        TEST_INPUT
            .lines()
            .enumerate()
            .flat_map(|(line, line_str)| {
                line_str
                    .as_bytes()
                    .iter()
                    .enumerate()
                    .map(move |(column, num)| (line, column, *num))
            })
            .for_each(|(line, column, num)| {
                let Some(old_num) = homework.iter_mut().find(|num| num.column == column) else {
                    let mut new_num = CephalopodNumber {
                        column,
                        ..Default::default()
                    };
                    new_num.bytes[line] = num;
                    homework.push(new_num);
                    return;
                };
                old_num.bytes[line] = num;
            });
        assert_eq!(homework.len(), 15,);
        homework.sort_by_key(|num| num.column);

        let mut solution = 0;
        loop {
            let ops = homework
                .iter()
                .rev()
                .take_while(|num| !num.bytes.iter().all(|num| *num == b' '))
                .collect::<Vec<_>>();

            let op_kind: MathOp = ops
                .last()
                .and_then(|num| num.bytes.last())
                .and_then(|num| match num {
                    b'+' => Some(MathOp::Add),
                    b'*' => Some(MathOp::Mul),
                    _ => None,
                })
                .expect("Failed to parse input");

            match op_kind {
                MathOp::Add => {
                    solution += ops.iter().map(|num| num.digit()).sum::<u64>();
                }
                MathOp::Mul => {
                    solution += ops.iter().map(|num| num.digit()).product::<u64>();
                }
            }
            for i in 0..=ops.len() {
                homework.pop();
            }
            if homework.is_empty() {
                break;
            }
        }
        assert_eq!(solution, 3_263_827);
    }

    #[test]
    fn parse_input_as_cephalopod_numbers() {
        let mut homework = Vec::<CephalopodNumber<4>>::new();

        TEST_INPUT
            .lines()
            .enumerate()
            .flat_map(|(line, line_str)| {
                line_str
                    .as_bytes()
                    .iter()
                    .enumerate()
                    .map(move |(column, num)| (line, column, *num))
            })
            .for_each(|(line, column, num)| {
                let Some(old_num) = homework.iter_mut().find(|num| num.column == column) else {
                    let mut new_num = CephalopodNumber {
                        column,
                        ..Default::default()
                    };
                    new_num.bytes[line] = num;
                    homework.push(new_num);
                    return;
                };
                old_num.bytes[line] = num;
            });
        assert_eq!(homework.len(), 15,);
        homework.sort_by_key(|num| num.column);
        homework.reverse();
        let ops = homework
            .iter()
            .take_while(|num| !num.bytes.iter().all(|num| *num == b' '))
            .collect::<Vec<_>>();
        assert_eq!(ops.len(), 3);
        let op_kind: MathOp = ops
            .last()
            .and_then(|num| num.bytes.last())
            .and_then(|num| match num {
                b'+' => Some(MathOp::Add),
                b'*' => Some(MathOp::Mul),
                _ => None,
            })
            .expect("Failed to parse input");
        assert_eq!(op_kind, MathOp::Add);

        match op_kind {
            MathOp::Add => {
                assert_eq!(ops.iter().map(|num| num.digit()).sum::<u64>(), 1058);
            }
            MathOp::Mul => unreachable!(),
        }
    }

    #[test]
    fn eval_homework() {
        assert_eq!(
            MathHomework::new(TEST_INPUT)
                .map(|homework| homework.0.iter().map(MathExpression::eval).sum::<u64>())
                .ok(),
            Some(4_277_556)
        );
    }

    #[test]
    fn eval_inputs() {
        MathHomework::new(TEST_INPUT)
            .map(|homework| {
                let mut evals = homework.0.iter().map(MathExpression::eval);
                assert_eq!(evals.next(), Some(33210));
                assert_eq!(evals.next(), Some(490));
                assert_eq!(evals.next(), Some(4_243_455));
                assert_eq!(evals.next(), Some(401));
            })
            .expect("Failed to parse input");
    }

    const TEST_INPUT: &str = r"123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +  ";
    #[test]
    fn parse_input() {
        let homework = MathHomework::new(TEST_INPUT).expect("Failed to parse input");
        assert_eq!(homework.0.len(), 4);
        assert!(homework.0.iter().all(|op| op.operands.len() == 3));
    }
}
