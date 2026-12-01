use all_aoc::helper::permutations::IteratorCombinator as _;

all_aoc::solution!(1, 2020);

pub fn part_one(input: &str) -> Option<u32> {
    solve(input, 2)
}

pub fn part_two(input: &str) -> Option<u32> {
    solve(input, 3)
}

fn solve(input: &str, k: usize) -> Option<u32> {
    parse(input)
        .combinations(k)
        .find(|v| v.iter().sum::<u32>() == 2020)
        .map(|v| v.iter().product())
}
fn parse(input: &str) -> impl Iterator<Item = u32> {
    input.lines().map(|l| l.parse().unwrap())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(514_579));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(927_684));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(241_861_950));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(292_093_004));
    }
}
