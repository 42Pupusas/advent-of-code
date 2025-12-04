#![warn(clippy::all, clippy::pedantic, clippy::nursery)]

#[derive(Debug)]
pub enum DayThreeError {
    InvalidJoltNumber(u8),
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, PartialOrd, Ord)]
pub enum Joltage {
    OneJolt = 1,
    TwoJolts = 2,
    ThreeJolts = 3,
    FourJolts = 4,
    FiveJolts = 5,
    SixJolts = 6,
    SevenJolts = 7,
    EightJolts = 8,
    NineJolts = 9,
}
impl TryFrom<u8> for Joltage {
    type Error = DayThreeError;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 | b'1' => Ok(Self::OneJolt),
            2 | b'2' => Ok(Self::TwoJolts),
            3 | b'3' => Ok(Self::ThreeJolts),
            4 | b'4' => Ok(Self::FourJolts),
            5 | b'5' => Ok(Self::FiveJolts),
            6 | b'6' => Ok(Self::SixJolts),
            7 | b'7' => Ok(Self::SevenJolts),
            8 | b'8' => Ok(Self::EightJolts),
            9 | b'9' => Ok(Self::NineJolts),
            num => Err(DayThreeError::InvalidJoltNumber(num)),
        }
    }
}
impl AsRef<str> for Joltage {
    fn as_ref(&self) -> &str {
        match self {
            Self::OneJolt => "1",
            Self::TwoJolts => "2",
            Self::ThreeJolts => "3",
            Self::FourJolts => "4",
            Self::FiveJolts => "5",
            Self::SixJolts => "6",
            Self::SevenJolts => "7",
            Self::EightJolts => "8",
            Self::NineJolts => "9",
        }
    }
}

pub struct JoltBank {
    bank: Vec<Joltage>,
}
impl JoltBank {
    #[must_use]
    pub fn battery_jolts(&self, max_batteries: usize) -> u64 {
        let mut bank = self.bank.clone();
        while bank.len() > max_batteries {
            if let Some(jolt) = bank.windows(2).position(|w| w[0] < w[1]) {
                bank.remove(jolt);
            } else {
                bank.truncate(max_batteries);
                break;
            }
        }
        bank.iter()
            .map(std::convert::AsRef::as_ref)
            .collect::<String>()
            .parse()
            .unwrap_or(0)
    }
}
impl std::str::FromStr for JoltBank {
    type Err = DayThreeError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bank = s
            .trim()
            .as_bytes()
            .iter()
            .filter_map(|byte| Joltage::try_from(*byte).ok())
            .collect::<Vec<Joltage>>();

        Ok(Self { bank })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_emergency_jolts() {
        let banks = TEST_JOLT_BANKS
            .lines()
            .filter_map(|line| line.parse::<JoltBank>().ok())
            .map(|bank| bank.battery_jolts(12))
            .sum::<u64>();
        assert_eq!(banks, 3_121_910_778_619);
    }

    #[test]
    fn add_battery_jolts() {
        let banks = TEST_JOLT_BANKS
            .lines()
            .filter_map(|line| line.parse::<JoltBank>().ok())
            .map(|bank| bank.battery_jolts(2))
            .sum::<u64>();
        assert_eq!(banks, 357);
    }

    #[test]
    fn battery_jolts() {
        let mut banks = TEST_JOLT_BANKS
            .lines()
            .filter_map(|line| line.parse::<JoltBank>().ok());
        let first = banks.next().expect("first bank is not None");
        assert_eq!(first.battery_jolts(2), 98);
        let second = banks.next().expect("second bank is not None");
        assert_eq!(second.battery_jolts(2), 89);
        let third = banks.next().expect("third bank is not None");
        assert_eq!(third.battery_jolts(2), 78);
        let fourth = banks.next().expect("fourth bank is not None");
        assert_eq!(fourth.battery_jolts(2), 92);
    }

    const TEST_JOLT_BANKS: &str = r"987654321111111
811111111111119
234234234234278
818181911112111";

    #[test]
    fn parse_banks() {
        let banks = TEST_JOLT_BANKS
            .lines()
            .filter_map(|line| line.parse::<JoltBank>().ok());
        assert_eq!(banks.count(), 4);
    }
}
