use std::collections::HashSet;

use all_aoc::helper::graph::{Graph as _, Special, WithWeights as _};

all_aoc::solution!(7, 2020);

pub fn part_one(input: &str) -> Option<usize> {
    let graph = parse(input).reversed();
    let mut queue = vec!["shiny gold"];
    let mut seen = HashSet::new();
    while let Some(x) = queue.pop() {
        if seen.insert(x) {
            queue.extend(graph.outgoing(x));
        }
    }
    Some(seen.len() - 1)
}

pub fn part_two(input: &str) -> Option<u32> {
    Some(count_bags(&parse(input), "shiny gold") - 1)
}
fn count_bags(graph: &Special<u32, &str>, node: &str) -> u32 {
    let mut cnt = 0;
    for n in graph.outgoing(node) {
        let weight = graph.weight(node, n).unwrap();
        cnt += weight * count_bags(graph, n);
    }
    cnt + 1
}
fn parse(input: &str) -> Special<u32, &str> {
    Special::from_edges(input.lines().flat_map(|l| {
        let (outer, inner) = l.split_once(" bags contain ").unwrap();
        inner.split(", ").filter_map(move |item| {
            let (n, rest) = item.split_once(' ')?;
            let n = n.parse().ok()?;
            let color = rest.trim_end_matches(['.', 's']).strip_suffix(" bag")?;
            Some((outer, color, n))
        })
    }))
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(4));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(144));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(32));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(5_956));
    }
}
