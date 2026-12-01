use std::collections::HashSet;

all_aoc::solution!(6, 2020);

pub fn part_one(input: &str) -> Option<usize> {
    Some(
        parse(input)
            .map(|b| b.flat_map(|l| l.chars()).collect::<HashSet<_>>().len())
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<usize> {
    Some(
        parse(input)
            .map(|b| {
                b.map(|l| l.chars().collect::<HashSet<_>>())
                    .reduce(|acc, e| acc.intersection(&e).copied().collect())
                    .unwrap()
                    .len()
            })
            .sum(),
    )
}
fn parse(input: &str) -> impl Iterator<Item = impl Iterator<Item = &str>> {
    input.split("\n\n").map(|b| b.lines())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(6_625));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(3_360));
    }
}
