#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
#![allow(clippy::missing_errors_doc)]

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DaySixError {
    InvalidInput,
    InvalidMathOp,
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

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r"123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +  ";
    #[test]
    fn parse_input() {
        let mut ops_slice = TEST_INPUT
            .lines()
            .next()
            .map(str::split_ascii_whitespace)
            .map(|split| {
                split
                    .into_iter()
                    .map(|_| MathExpression::default())
                    .collect::<Vec<_>>()
            })
            .expect("Could not parse input");
        println!("{ops_slice:#?}");
        assert_eq!(ops_slice.len(), 4);
        TEST_INPUT.lines().for_each(|line| {
            println!("{line}");
            if line.contains('*') {
                println!("line contains *");
                line.split_whitespace()
                    .enumerate()
                    .for_each(|(j, num_str)| {
                        ops_slice[j].op = num_str.as_bytes().try_into().ok();
                    });
            } else {
                println!("line does not contain x");
                line.split_ascii_whitespace()
                    .enumerate()
                    .for_each(|(j, num_str)| {
                        ops_slice[j]
                            .operands
                            .push(unsafe { num_str.trim().parse::<u64>().unwrap_unchecked() });
                    });
            }
        });

        println!("{ops_slice:#?}",);
    }
}
