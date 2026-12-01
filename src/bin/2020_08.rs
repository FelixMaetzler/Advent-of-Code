use core::str::FromStr;
use std::collections::HashSet;

all_aoc::solution!(8, 2020);

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Acc(i32),
    Jmp(i32),
    Nop(i32),
}
impl Instruction {
    const fn flipped(self) -> Option<Self> {
        match self {
            Self::Acc(_) => None,
            Self::Jmp(x) => Some(Self::Nop(x)),
            Self::Nop(x) => Some(Self::Jmp(x)),
        }
    }
}
enum Termination {
    InfititeLoop(i32),
    Finished(i32),
}
impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (a, b) = s.split_once(' ').unwrap();
        let b = b.parse().unwrap();
        Ok(match a {
            "nop" => Self::Nop(b),
            "jmp" => Self::Jmp(b),
            "acc" => Self::Acc(b),
            _ => return Err(()),
        })
    }
}
pub fn part_one(input: &str) -> Option<i32> {
    let vec = parse(input).collect::<Vec<_>>();
    let Termination::InfititeLoop(x) = execute(&vec) else {
        unreachable!()
    };
    Some(x)
}
fn execute(vec: &[Instruction]) -> Termination {
    let mut executed = HashSet::new();
    let mut acc = 0;
    let mut ptr = 0;
    loop {
        if !executed.insert(ptr) {
            return Termination::InfititeLoop(acc);
        }
        if ptr >= vec.len() {
            debug_assert_eq!(ptr, vec.len());
            return Termination::Finished(acc);
        }
        match vec[ptr] {
            Instruction::Acc(x) => {
                acc += x;
                ptr += 1;
            }
            Instruction::Jmp(x) => ptr = (i32::try_from(ptr).unwrap() + x).try_into().unwrap(),
            Instruction::Nop(_) => ptr += 1,
        }
    }
}
pub fn part_two(input: &str) -> Option<i32> {
    let mut program: Vec<_> = parse(input).collect();
    (0..program.len()).find_map(|i| {
        let original = program[i];
        program[i] = original.flipped()?; // Acc → None → nächster Index
        let result = execute(&program);
        program[i] = original;
        match result {
            Termination::Finished(acc) => Some(acc),
            Termination::InfititeLoop(_) => None,
        }
    })
}
fn parse(input: &str) -> impl Iterator<Item = Instruction> {
    input.lines().map(|l| l.parse().unwrap())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(1_753));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(8));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(733));
    }
}
