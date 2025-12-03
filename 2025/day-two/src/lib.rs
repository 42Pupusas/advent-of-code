#![warn(clippy::all, clippy::pedantic, clippy::nursery)]

#[derive(Debug)]
pub enum DayTwoError {
    InvalidIdNumber(std::num::ParseIntError),
    InvalidIdRange,
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub enum ElfIdCheck {
    Valid,
    Invalid(u64),
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub struct ElfId {
    id: u64,
}
impl ElfId {
    #[must_use]
    pub fn is_valid(&self) -> ElfIdCheck {
        let characters = self.id.to_string();
        let char_len = characters.len();
        let mut chunk_len = 1;
        while chunk_len <= char_len / 2 {
            // SAFETY: the while loop is guaranteed to terminate before the chunk_len 
            // is larger than the length of the string
            let first = &characters.as_bytes()[..chunk_len];
            if characters.as_bytes()[chunk_len..]
                .chunks(chunk_len)
                .all(|chunk| chunk == first)
            {
                return ElfIdCheck::Invalid(self.id);
            }
            chunk_len += 1;
        }
        ElfIdCheck::Valid
    }
    #[must_use]
    pub fn is_valid_simple(&self) -> ElfIdCheck {
        let characters = self.id.to_string();
        let (first_chunk, second_chunk) = characters.split_at(characters.len() / 2);
        if first_chunk == second_chunk {
            return ElfIdCheck::Invalid(self.id);
        }
        ElfIdCheck::Valid
    }

    #[must_use]
    pub const fn new(id: u64) -> Self {
        Self { id }
    }
    #[must_use]
    pub const fn id(&self) -> u64 {
        self.id
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub struct IdRange {
    first_id: u64,
    last_id: u64,
}
impl IdRange {
    pub fn range(&self) -> impl Iterator<Item = u64> + '_ {
        self.first_id..=self.last_id
    }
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

pub fn sanitize_input(input: &str) -> Vec<IdRange> {
    input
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
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_invalid_ids_in_test_input_complex() {
        let input = sanitize_input(TEST_INPUT);
        let total = input
            .iter()
            .flat_map(IdRange::range)
            .map(ElfId::new)
            .filter_map(|id| match id.is_valid() {
                ElfIdCheck::Valid => None,
                ElfIdCheck::Invalid(id) => {
                    dbg!(&id);
                    Some(id)
                }
            })
            .sum::<u64>();
        assert_eq!(total, 4_174_379_265);
    }

    #[test]
    fn first_range_complex() {
        let first_range = IdRange {
            first_id: 998,
            last_id: 1012,
        };
        let invalids = first_range
            .range()
            .map(ElfId::new)
            .filter_map(|id| match id.is_valid() {
                ElfIdCheck::Valid => None,
                ElfIdCheck::Invalid(id) => {
                    dbg!(&id);
                    Some(id)
                }
            })
            .count();
        assert_eq!(invalids, 2);
    }

    #[test]
    fn add_invalid_ids_in_test_input_simple() {
        let input = sanitize_input(TEST_INPUT);
        let total = input
            .iter()
            .flat_map(IdRange::range)
            .map(ElfId::new)
            .filter_map(|id| match id.is_valid_simple() {
                ElfIdCheck::Valid => None,
                ElfIdCheck::Invalid(id) => {
                    dbg!(&id);
                    Some(id)
                }
            })
            .sum::<u64>();
        assert_eq!(total, 1_227_775_554);
    }

    #[test]
    fn test_second_range() {
        let second_range = IdRange {
            first_id: 95,
            last_id: 115,
        };
        let invalids = second_range
            .range()
            .map(ElfId::new)
            .filter_map(|id| match id.is_valid_simple() {
                ElfIdCheck::Valid => None,
                ElfIdCheck::Invalid(id) => {
                    dbg!(&id);
                    Some(id)
                }
            })
            .count();
        assert_eq!(invalids, 1);
    }

    #[test]
    fn test_first_range() {
        let first_range = IdRange {
            first_id: 11,
            last_id: 22,
        };
        assert_eq!(first_range.first_id, 11);
        assert_eq!(first_range.last_id, 22);
        first_range.range().map(ElfId::new).for_each(|id| {
            println!("{id:#?} is valid {:#?}", id.is_valid_simple());
        });
    }

    #[test]
    fn print_ranges_in_test_input() {
        let input = sanitize_input(TEST_INPUT);
        for range in &input {
            range.range().for_each(|id| {
                println!("{id}");
            });
        }
    }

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
