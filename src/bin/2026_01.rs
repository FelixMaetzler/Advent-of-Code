use core::cmp::Reverse;

use all_aoc::helper::misc::count_occurrences;

all_aoc::solution!(1, 2026);

#[derive(Debug, Clone, Copy)]
enum Frequency {
    Least,
    Most,
}
pub fn part_one(input: &str) -> Option<u32> {
    Some(solve(input, Frequency::Most))
}
fn solve(input: &str, f: Frequency) -> u32 {
    let map = count_occurrences(parse(input));
    let mut vec = map.into_iter().collect::<Vec<_>>();

    match f {
        Frequency::Least => vec.sort_unstable_by_key(|e| e.1),
        Frequency::Most => vec.sort_unstable_by_key(|e| Reverse(e.1)),
    }
    vec.iter().take(3).map(|(k, _)| k).product()
}
pub fn part_two(input: &str) -> Option<u32> {
    Some(solve(input, Frequency::Least))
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
        assert_eq!(result, Some(186_276));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(183_804_900));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(193_050));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(205_555_632));
    }
}
