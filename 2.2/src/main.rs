use anyhow::{format_err, bail};
use std::collections::{HashMap, HashSet};
use std::str::FromStr;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl FromStr for Waypoint {
    type Err = anyhow::Error;

    fn from_str(str: &str) -> Result<Self, Self::Err> {
        use Waypoint::*;
        let x = match str {
            "r" => Red,
            "o" => Orange,
            "y" => Yellow,
            "g" => Green,
            "b" => Blue,
            "v" => Violet,
            c => bail!("Unknown color: {c}"),
        };

        Ok(x)
    }
}

impl Waypoint {
    fn to_i64(&self) -> i64 {
        use Waypoint::*;
        let x = match self {
            Red => 0,
            Orange => 1,
            Yellow => 2,
            Green => 3,
            Blue => 4,
            Violet => 5,
        };
        x
    }

    fn delta(position: Waypoint, instruction: Waypoint) -> i64 {
        let instruction = instruction.to_i64();
        let position = position.to_i64();
        let mut delta: i64 = instruction - position;
        if delta <= 0 {
            delta = 6 + delta;
        }

        delta
    }
}

struct AvailableInstructions {
    inner: HashMap<Waypoint, u64>,
}

impl AvailableInstructions {
    fn new_from_str(str: &str) -> anyhow::Result<Self> {
        let instructions = str
            .chars()
            .map(|c| c.to_string())
            .map(|s| s.parse::<Waypoint>())
            .collect::<anyhow::Result<Vec<_>>>()?;

        let mut map = HashMap::new();
        for instruction in instructions {
            map
                .entry(instruction)
                .and_modify(|x| *x += 1)
                .or_insert(1);
        }

        Ok(Self { inner: map })
    }

    fn consume(&mut self, instruction: Waypoint) -> anyhow::Result<()> {
        let count = self.inner.get(&instruction);
        match count {
            None => bail!("Instruction not available: {instruction:?}"),
            Some(&count) if count == 0 => bail!("Instruction not available: {instruction:?}"),
            Some(&count) => self.inner.insert(instruction, count - 1),
        };

        Ok(())
    }

    fn available(&self) -> HashSet<Waypoint> {
        let mut set = HashSet::new();
        for (waypoint, count) in self.inner.iter() {
            if *count > 0 {
                set.insert(*waypoint);
            }
        }
        return set;
    }

    fn is_empty(&self) -> bool {
        self.available().is_empty()
    }
}

fn get_best(instructions: &HashSet<Waypoint>, position: Waypoint) -> anyhow::Result<(Waypoint, i64)> {
    let mut instruction_delta = None;
    for instruction in instructions {
        let instruction = *instruction;
        let delta = Waypoint::delta(position, instruction);
        match instruction_delta {
            None => instruction_delta = Some((instruction, delta)),
            Some((_old_instruction, old_delta)) => {
                if old_delta < delta {
                    instruction_delta = Some((instruction, delta))
                }
            }
        }
    }

    instruction_delta.ok_or(format_err!("No instructions available in get_best"))
}

fn main() -> anyhow::Result<()> {
    let stdin = std::io::stdin();

    let mut program = String::new();
    stdin.read_line(&mut program)?;

    let mut available_instructions = AvailableInstructions::new_from_str(&program)?;

    let mut position = Waypoint::Red;
    let mut distance = 0;

    while !available_instructions.is_empty() {
        let available = available_instructions.available();
        let (instruction, delta) = get_best(&available, position)?;
        available_instructions.consume(instruction)?;
        position = instruction;
        distance += delta;
    }

    println!("{distance}");

    Ok(())
}
