use std::collections::HashMap;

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
    let mut map = HashMap::new();
    for x in parse(input) {
        map.entry(x).and_modify(|v| *v += 1).or_insert(1);
    }
    let mut vec = map.into_iter().collect::<Vec<_>>();
    vec.sort_by_key(|(_, v)| if matches!(f, Frequency::Least) { 1 } else { -1 } * v);
    vec[0..3].iter().map(|(k, _)| k).product()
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
