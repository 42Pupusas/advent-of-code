#![warn(clippy::all, clippy::pedantic, clippy::nursery)]
#![allow(clippy::missing_errors_doc)]

#[derive(Debug)]
pub enum DayTenError {
    WrongLightState(u8),
    InvalidInput,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightState {
    On,
    Off,
}
impl TryFrom<u8> for LightState {
    type Error = DayTenError;
    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        match byte {
            b'.' => Ok(Self::Off),
            b'#' => Ok(Self::On),
            _ => Err(DayTenError::WrongLightState(byte)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LightDiagram(Vec<LightState>);
impl AsRef<[LightState]> for LightDiagram {
    fn as_ref(&self) -> &[LightState] {
        self.0.as_ref()
    }
}
impl AsMut<[LightState]> for LightDiagram {
    fn as_mut(&mut self) -> &mut [LightState] {
        self.0.as_mut()
    }
}
impl std::ops::Deref for LightDiagram {
    type Target = [LightState];
    fn deref(&self) -> &Self::Target {
        self.as_ref()
    }
}
impl TryFrom<&[u8]> for LightDiagram {
    type Error = DayTenError;
    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        Ok(Self(
            bytes
                .iter()
                .filter_map(|byte| LightState::try_from(*byte).ok())
                .collect::<Vec<LightState>>(),
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LightButton(Vec<usize>);
impl AsRef<[usize]> for LightButton {
    fn as_ref(&self) -> &[usize] {
        self.0.as_ref()
    }
}
impl std::ops::Deref for LightButton {
    type Target = [usize];
    fn deref(&self) -> &Self::Target {
        self.as_ref()
    }
}
impl std::str::FromStr for LightButton {
    type Err = DayTenError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some(suffix_and_refix_removed) = s.strip_prefix('(').and_then(|s| s.strip_suffix(')'))
        else {
            return Err(DayTenError::InvalidInput);
        };
        Ok(Self(
            suffix_and_refix_removed
                .split(',')
                .filter_map(|s| s.parse::<usize>().ok())
                .collect::<Vec<usize>>(),
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LightWiring(Vec<LightButton>);
impl AsRef<[LightButton]> for LightWiring {
    fn as_ref(&self) -> &[LightButton] {
        self.0.as_ref()
    }
}
impl std::ops::Deref for LightWiring {
    type Target = [LightButton];
    fn deref(&self) -> &Self::Target {
        self.as_ref()
    }
}
impl std::str::FromStr for LightWiring {
    type Err = DayTenError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.split_whitespace()
                .filter_map(|s| s.parse::<LightButton>().ok())
                .collect::<Vec<LightButton>>(),
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactoryMachine {
    diagram: LightDiagram,
    wiring: LightWiring,
}
impl std::str::FromStr for FactoryMachine {
    type Err = DayTenError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (diagram_str, rest) = s.split_once(' ').ok_or(DayTenError::InvalidInput)?;
        let diagram = LightDiagram::try_from(diagram_str.as_bytes())?;
        let (wiring_str, _joltage_reqs) = rest.split_once('{').ok_or(DayTenError::InvalidInput)?;
        let wiring = wiring_str.parse::<LightWiring>()?;
        Ok(Self { diagram, wiring })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r"[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
    #[test]
    fn parse_input() {
        let mut machines = TEST_INPUT
            .trim()
            .lines()
            .filter_map(|line| line.parse::<FactoryMachine>().ok());
        assert_eq!(machines.clone().count(), 3);
        let next_machine = machines.next().expect("Failed to parse input");
        assert_eq!(
            next_machine.diagram,
            LightDiagram(vec![
                LightState::Off,
                LightState::On,
                LightState::On,
                LightState::Off,
            ])
        );
        assert_eq!(
            next_machine.wiring,
            LightWiring(vec![
                LightButton(vec![3]),
                LightButton(vec![1, 3]),
                LightButton(vec![2]),
                LightButton(vec![2, 3]),
                LightButton(vec![0, 2]),
                LightButton(vec![0, 1]),
            ])
        );
    }
}
