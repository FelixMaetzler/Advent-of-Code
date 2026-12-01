use all_aoc::helper::permutations::IteratorCombinator as _;

all_aoc::solution!(9, 2020);

pub fn part_one(input: &str) -> Option<u64> {
    solve_part_1(input, 25)
}
fn solve_part_1(input: &str, preamble: usize) -> Option<u64> {
    let vec = parse(input).collect::<Vec<_>>();
    vec.windows(preamble + 1).find_map(|w| {
        let (&target, prev) = w.split_last()?;
        (!prev.iter().combinations(2).any(|c| c[0] + c[1] == target)).then_some(target)
    })
}
pub fn part_two(input: &str) -> Option<u64> {
    solve_part_2(input, 25)
}
fn solve_part_2(input: &str, preamble: usize) -> Option<u64> {
    let target = solve_part_1(input, preamble).unwrap();
    let vec = parse(input).collect::<Vec<_>>();

    for i in 0..vec.len() {
        let mut acc = vec[i];
        for j in i + 1..vec.len() {
            acc += vec[j];
            if acc == target {
                //found it
                let min = vec[i..=j].iter().min().unwrap();
                let max = vec[i..=j].iter().max().unwrap();
                return Some(min + max);
            } else if acc > target {
                break;
            }
        }
    }

    unreachable!()
}
fn parse(input: &str) -> impl Iterator<Item = u64> {
    input.lines().map(|l| l.parse().unwrap())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = solve_part_1(&all_aoc::cli::read_examples_file(DAY), 5);
        assert_eq!(result, Some(127));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(258_585_477));
    }

    #[test]
    fn test_part_two() {
        let result = solve_part_2(&all_aoc::cli::read_examples_file(DAY), 5);
        assert_eq!(result, Some(62));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(36_981_213));
    }
}
