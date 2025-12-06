use std::fmt::Display;

fn main() {
    println!("Hello, advent of code day 24!");
    let input_str = include_str!("../input.txt");
    let init_wire_lines = input_str
        .trim()
        .lines()
        .take_while(|line| !line.is_empty())
        .filter_map(|line| BooleanWire::parse_initial_value(line.trim()).ok())
        .collect::<std::collections::HashSet<BooleanWire>>();
    let connections = input_str
        .trim()
        .lines()
        .skip_while(|line| !line.is_empty())
        .filter_map(|line| GateConnection::try_from(line.trim()).ok())
        .collect::<Vec<GateConnection>>();
    println!("Initial wires:");
    init_wire_lines.iter().for_each(|wire| println!("{}", wire));
    println!("Connections:");
    connections
        .iter()
        .for_each(|connection| println!("{}", connection));
    let mut logic_circuit = LogicCircuit {
        input_wires: init_wire_lines,
        output: std::collections::HashMap::new(),
        connections,
    };
    loop {
        logic_circuit.initialize();
        logic_circuit.evaluate_connections();
        if logic_circuit.has_finished_output() {
            break;
        }
    }
    let mut output_vec = logic_circuit
        .output
        .iter()
        .collect::<Vec<(&usize, &BooleanWire)>>();
    output_vec.sort_by(|(_, b), (_, d)| b.name.cmp(&d.name));
    let radix_str = output_vec
        .iter()
        .rev()
        .filter_map(|(index, wire)| {
            println!("{}: {}", index, wire);
            if wire.name[0] == 'z' {
                Some(if wire.value.unwrap() { "1" } else { "0" })
            } else {
                None
            }
        })
        .collect::<String>();
    println!("Output: {}", radix_str);
    println!("Output: {}", u64::from_str_radix(&radix_str, 2).unwrap());
}

struct LogicCircuit {
    input_wires: std::collections::HashSet<BooleanWire>,
    connections: Vec<GateConnection>,
    output: std::collections::HashMap<usize, BooleanWire>,
}
impl LogicCircuit {
    fn has_finished_output(&self) -> bool {
        self.connections.iter().all(|connection| {
            connection.output.value.is_some()
                && connection.input1.value.is_some()
                && connection.input2.value.is_some()
        })
    }
    fn initialize(&mut self) {
        self.connections.iter_mut().for_each(|connection| {
            connection.input1.value = self
                .input_wires
                .iter()
                .find(|wire| wire.name == connection.input1.name)
                .copied()
                .and_then(|wire| wire.value);
            connection.input2.value = self
                .input_wires
                .iter()
                .find(|wire| wire.name == connection.input2.name)
                .copied()
                .and_then(|wire| wire.value);
        });
    }
    fn evaluate_connections(&mut self) {
        self.connections
            .iter_mut()
            .enumerate()
            .for_each(|(index, connection)| match connection.evaluate() {
                Some(wire) => {
                    self.input_wires.insert(wire);
                    self.output.insert(index, wire);
                }
                None => {
                    println!("Connection not evaluated: {}", connection);
                }
            });
    }
    fn output_binary_number(&self) -> u32 {
        let mut str_radix = self.output.iter().collect::<Vec<(&usize, &BooleanWire)>>();
        str_radix.sort_by(|(a, _), (b, _)| a.cmp(b));
        let binary_str = str_radix
            .iter()
            .rev()
            .map(|(_, wire)| if wire.value.unwrap() { "1" } else { "0" })
            .collect::<String>();
        u32::from_str_radix(&binary_str, 2).unwrap()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
enum LogicGate {
    And,
    Or,
    Xor,
}
impl TryFrom<&str> for LogicGate {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "AND" => Ok(Self::And),
            "OR" => Ok(Self::Or),
            "XOR" => Ok(Self::Xor),
            _ => Err("Invalid gate"),
        }
    }
}
impl Display for LogicGate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::And => write!(f, "AND"),
            Self::Or => write!(f, "OR"),
            Self::Xor => write!(f, "XOR"),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
struct GateConnection {
    input1: BooleanWire,
    input2: BooleanWire,
    output: BooleanWire,
    gate: LogicGate,
}
impl GateConnection {
    fn evaluate(&mut self) -> Option<BooleanWire> {
        let value = match self.gate {
            LogicGate::And => self.input1.value? && self.input2.value?,
            LogicGate::Or => self.input1.value? || self.input2.value?,
            LogicGate::Xor => self.input1.value? != self.input2.value?,
        };
        self.output.value = Some(value);
        Some(self.output)
    }
}
impl TryFrom<&str> for GateConnection {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let (input_str, output_str) = value.split_once("->").ok_or("Invalid connection")?;
        let output = BooleanWire::try_from(output_str.trim())?;
        let inputs = input_str.trim().split_whitespace().collect::<Vec<&str>>();
        let input1 = BooleanWire::try_from(*inputs.get(0).ok_or("Invalid gate")?)?;
        let gate = LogicGate::try_from(*inputs.get(1).ok_or("Invalid gate")?)?;
        let input2 = BooleanWire::try_from(*inputs.get(2).ok_or("Invalid gate")?)?;

        Ok(Self {
            input1,
            input2,
            output,
            gate,
        })
    }
}
impl Display for GateConnection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {} {} -> {}",
            self.input1, self.gate, self.input2, self.output
        )
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
struct BooleanWire {
    name: [char; 3],
    value: Option<bool>,
}
impl Display for BooleanWire {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}{}", self.name[0], self.name[1], self.name[2],)
    }
}
impl BooleanWire {
    fn parse_initial_value(value: &str) -> Result<Self, &'static str> {
        let (name, value) = value.trim().split_once(":").ok_or("Invalid value")?;
        let mut new_wire = Self::try_from(name.trim())?;
        let value = match value.trim() {
            "0" => false,
            "1" => true,
            _ => return Err("Invalid value"),
        };
        new_wire.value = Some(value);
        Ok(new_wire)
    }
}
impl TryFrom<&str> for BooleanWire {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut chars = value.chars().take(3);
        let name = [
            chars.next().ok_or("Invalid name")?,
            chars.next().ok_or("Invalid name")?,
            chars.next().ok_or("Invalid name")?,
        ];
        Ok(Self { name, value: None })
    }
}

const TEST_INPUT: &str = r#"x00: 1
x01: 1
x02: 1
y00: 0
y01: 1
y02: 0

x00 AND y00 -> z00
x01 XOR y01 -> z01
x02 OR y02 -> z02"#;

const LARGE_TEST_INPUT: &str = r#"x00: 1
x01: 0
x02: 1
x03: 1
x04: 0
y00: 1
y01: 1
y02: 1
y03: 1
y04: 1

ntg XOR fgs -> mjb
y02 OR x01 -> tnw
kwq OR kpj -> z05
x00 OR x03 -> fst
tgd XOR rvg -> z01
vdt OR tnw -> bfw
bfw AND frj -> z10
ffh OR nrd -> bqk
y00 AND y03 -> djm
y03 OR y00 -> psh
bqk OR frj -> z08
tnw OR fst -> frj
gnj AND tgd -> z11
bfw XOR mjb -> z00
x03 OR x00 -> vdt
gnj AND wpb -> z02
x04 AND y00 -> kjc
djm OR pbm -> qhw
nrd AND vdt -> hwm
kjc AND fst -> rvg
y04 OR y02 -> fgs
y01 AND x02 -> pbm
ntg OR kjc -> kwq
psh XOR fgs -> tgd
qhw XOR tgd -> z09
pbm OR djm -> kpj
x03 XOR y03 -> ffh
x00 XOR y04 -> ntg
bfw OR bqk -> z06
nrd XOR fgs -> wpb
frj XOR qhw -> z04
bqk OR frj -> z07
y03 OR x01 -> nrd
hwm AND bqk -> z03
tgd XOR rvg -> z12
tnw OR pbm -> gnj"#;
