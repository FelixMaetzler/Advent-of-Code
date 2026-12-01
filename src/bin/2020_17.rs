use std::collections::{HashMap, HashSet};

all_aoc::solution!(17, 2020);

pub fn part_one(input: &str) -> Option<usize> {
    Some(solve::<3>(input))
}
fn solve<const D: usize>(input: &str) -> usize {
    let mut active: HashSet<[i32; D]> = input
        .lines()
        .enumerate()
        .flat_map(|(y, l)| {
            l.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map(move |(x, _)| {
                    let mut p = [0; D];
                    p[0] = x.try_into().unwrap();
                    p[1] = y.try_into().unwrap();
                    p
                })
        })
        .collect();

    let offsets: Vec<[i32; D]> = (0..3_usize.pow(u32::try_from(D).unwrap()))
        .map(|mut n| {
            let mut o = [0; D];
            for d in &mut o {
                *d = i32::try_from(n % 3).unwrap() - 1;
                n /= 3;
            }
            o
        })
        .filter(|o| o.iter().any(|&d| d != 0))
        .collect();

    for _ in 0..6 {
        let mut counts: HashMap<[i32; D], usize> = HashMap::new();
        for p in &active {
            for o in &offsets {
                let mut n = *p;
                for i in 0..D {
                    n[i] += o[i];
                }
                *counts.entry(n).or_default() += 1;
            }
        }
        active = counts
            .into_iter()
            .filter(|(p, c)| *c == 3 || (*c == 2 && active.contains(p)))
            .map(|(p, _)| p)
            .collect();
    }
    active.len()
}

pub fn part_two(input: &str) -> Option<usize> {
    Some(solve::<4>(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(112));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(211));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(848));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(1_952));
    }
}
