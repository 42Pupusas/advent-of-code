#![warn(clippy::all, clippy::pedantic, clippy::nursery)]

#[derive(Debug)]
pub enum DayTwoError {
    InvalidIdNumber(std::num::ParseIntError),
    InvalidIdRange,
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub struct IdRange {
    first_id: u64,
    last_id: u64,
}
impl std::str::FromStr for IdRange {
    type Err = DayTwoError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (start, end) = s.split_once('-').ok_or(DayTwoError::InvalidIdRange)?;
        let first_id = start.parse().map_err(DayTwoError::InvalidIdNumber)?;
        let last_id = end.parse().map_err(DayTwoError::InvalidIdNumber)?;
        Ok(Self { first_id, last_id })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r"11-22,95-115,998-1012,1188511880-1188511890,222220-222224,
1698522-1698528,446443-446449,38593856-38593862,565653-565659,
824824821-824824827,2121212118-2121212124";

    const TEST_PARSED_INPUT: &[IdRange] = &[
        IdRange {
            first_id: 11,
            last_id: 22,
        },
        IdRange {
            first_id: 95,
            last_id: 115,
        },
        IdRange {
            first_id: 998,
            last_id: 1012,
        },
        IdRange {
            first_id: 1_188_511_880,
            last_id: 1_188_511_890,
        },
        IdRange {
            first_id: 222_220,
            last_id: 222_224,
        },
        IdRange {
            first_id: 1_698_522,
            last_id: 1_698_528,
        },
        IdRange {
            first_id: 446_443,
            last_id: 446_449,
        },
        IdRange {
            first_id: 38_593_856,
            last_id: 38_593_862,
        },
        IdRange {
            first_id: 565_653,
            last_id: 565_659,
        },
        IdRange {
            first_id: 824_824_821,
            last_id: 824_824_827,
        },
        IdRange {
            first_id: 2_121_212_118,
            last_id: 2_121_212_124,
        },
    ];

    #[test]
    fn parse_test_input() {
        let sanitized_input = TEST_INPUT
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect::<Vec<&str>>()
            .join(",")
            .split(',')
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .filter_map(|line| {
                line.parse::<IdRange>()
                    .inspect_err(|e| println!("Error parsing line {line}: {e:#?}"))
                    .ok()
            })
            .collect::<Vec<IdRange>>();
        sanitized_input
            .iter()
            .zip(TEST_PARSED_INPUT)
            .for_each(|(a, b)| {
                assert_eq!(a, b);
            });
    }
}
