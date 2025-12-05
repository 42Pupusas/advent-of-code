#![warn(clippy::all, clippy::pedantic, clippy::nursery, clippy::perf)]
#![allow(clippy::missing_errors_doc)]

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DayFiveError {
    NotMergeableRanges,
    InvalidIdRange(String),
    InvalidRangeNumber(std::num::ParseIntError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdRange {
    pub start: u64,
    pub end: u64,
}
impl IdRange {
    pub fn range(&self) -> Vec<u64> {
        (self.start..=self.end).collect()
    }
    pub fn parse(input: &str) -> Result<Self, DayFiveError> {
        let (start, end) = input
            .split_once('-')
            .ok_or_else(|| DayFiveError::InvalidIdRange(format!("Invalid range: {input}")))?;
        let start = start
            .parse::<u64>()
            .map_err(DayFiveError::InvalidRangeNumber)?;
        let end = end
            .parse::<u64>()
            .map_err(DayFiveError::InvalidRangeNumber)?;
        Ok(Self { start, end })
    }

    pub fn merge(&self, other: &Self) -> Result<Self, DayFiveError> {
        if self.start > other.end || self.end < other.start {
            return Err(DayFiveError::NotMergeableRanges);
        }
        Ok(Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IngredientState {
    Fresh,
    Spoiled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ingredient {
    pub id: u64,
    pub state: IngredientState,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_until_done() {
        let (start, _end) = TEST_INPUT.split_once("\n\n").expect("Invalid test input");
        let mut ranges = start
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .filter_map(|d| IdRange::parse(d).ok())
            .collect::<Vec<_>>();

        let mut new_ranges = Vec::new();

        ranges.sort_by_key(|range| range.start);

        for range in &ranges {
            if let Some(to_merge) = new_ranges.last_mut()
                && let Ok(merged) = range.merge(to_merge)
            {
                *to_merge = merged;
            } else {
                new_ranges.push(*range);
            }
        }

        println!("{new_ranges:#?}");
        assert_eq!(new_ranges.len(), 2);
        assert_eq!(
            new_ranges
                .iter()
                .fold(0, |acc, range| acc + range.end - range.start + 1),
            14
        );
    }

    #[test]
    fn merge_once() {
        let (start, _end) = TEST_INPUT.split_once("\n\n").expect("Invalid test input");
        let mut ranges = start
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .filter_map(|d| IdRange::parse(d).ok())
            .collect::<Vec<_>>();

        let mut new_ranges = Vec::new();

        ranges.sort_by_key(|range| range.start);
        println!("{ranges:#?}");

        for range in &ranges {
            if let Some(to_merge) = new_ranges.last_mut()
                && let Ok(merged) = range.merge(to_merge)
            {
                *to_merge = merged;
            } else {
                new_ranges.push(*range);
            }
        }

        println!("{new_ranges:#?}");

        assert_eq!(ranges.len(), 4);
        assert_eq!(new_ranges.len(), 2);
    }

    #[test]
    fn freshness() {
        let (start, end) = TEST_INPUT.split_once("\n\n").expect("Invalid test input");
        let ids = end
            .lines()
            .map(str::trim)
            .filter_map(|line| line.parse::<u64>().ok());

        let ranges = start
            .lines()
            .map(str::trim)
            .filter_map(|line| IdRange::parse(line).ok())
            .collect::<Vec<_>>();

        let ids = ids
            .map(|id| Ingredient {
                id,
                state: if ranges
                    .iter()
                    .any(|range: &IdRange| range.start <= id && id <= range.end)
                {
                    IngredientState::Fresh
                } else {
                    IngredientState::Spoiled
                },
            })
            .collect::<Vec<_>>();
        assert_eq!(ids.len(), 6);
        assert_eq!(
            ids.iter()
                .filter(|id| id.state == IngredientState::Fresh)
                .count(),
            3
        );
    }

    #[test]
    fn parse_ids() {
        let (_start, end) = TEST_INPUT.split_once("\n\n").expect("Invalid test input");
        let ids = end
            .lines()
            .map(str::trim)
            .filter_map(|line| line.parse::<u8>().ok())
            .collect::<Vec<_>>();
        assert_eq!(ids.len(), 6);
        assert_eq!(ids[0], 1);
        assert_eq!(ids[1], 5);
        assert_eq!(ids[2], 8);
        assert_eq!(ids[3], 11);
        assert_eq!(ids[4], 17);
        assert_eq!(ids[5], 32);
    }

    const TEST_INPUT: &str = "3-5
10-14
16-20
12-18

1
5
8
11
17
32";
    #[test]
    fn parse_ranges() {
        let (start, _end) = TEST_INPUT.split_once("\n\n").expect("Invalid test input");
        let ranges = start
            .lines()
            .map(str::trim)
            .filter_map(|line| IdRange::parse(line).ok())
            .collect::<Vec<_>>();
        assert_eq!(ranges.len(), 4);
        assert_eq!(ranges[0], IdRange { start: 3, end: 5 });
        assert_eq!(ranges[1], IdRange { start: 10, end: 14 });
        assert_eq!(ranges[2], IdRange { start: 16, end: 20 });
        assert_eq!(ranges[3], IdRange { start: 12, end: 18 });
    }
}
