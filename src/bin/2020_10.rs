use all_aoc::helper::{
    graph::{Graph as _, Special, WithWeights as _},
    permutations::IteratorCombinator as _,
};

all_aoc::solution!(10, 2020);

pub fn part_one(input: &str) -> Option<u32> {
    let vec = build_vec(input);
    let mut one = 0;
    let mut three = 0;
    for w in vec.windows(2) {
        let diff = w[1] - w[0];
        if diff == 1 {
            one += 1;
        } else if diff == 3 {
            three += 1;
        }
    }
    Some(one * three)
}

pub fn part_two(input: &str) -> Option<u64> {
    let vec = build_vec(input);

    let graph = Special::from_edges(
        vec.iter()
            .copied()
            .combinations(2)
            .map(|w| (w[0], w[1], 1))
            .filter(|(a, b, _)| a < b && b - a <= 3),
    );
    Some(graph.count_paths(0, *vec.last().unwrap()))
}
fn build_vec(input: &str) -> Vec<usize> {
    let mut vec = parse(input).collect::<Vec<_>>();
    vec.push(0);
    vec.sort_unstable();
    vec.push(*vec.last().unwrap() + 3);
    vec
}
fn parse(input: &str) -> impl Iterator<Item = usize> {
    input.lines().map(|l| l.parse().unwrap())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(220));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(2_030));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(19_208));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(42_313_823_813_632));
    }
}
