use core::ops::RangeInclusive;

all_aoc::solution!(2, 2020);

struct Line<'a> {
    pub policy: RangeInclusive<usize>,
    pub ch: char,
    pub password: &'a str,
}
impl<'a> Line<'a> {
    fn from_str(input: &'a str) -> Self {
        let mut split = input.split_whitespace();
        let policy = split.next().unwrap();
        let ch = split.next().unwrap().chars().next().unwrap();
        let password = split.next().unwrap();
        let b = split.next();
        debug_assert_eq!(b, None);
        let (a, b) = policy.split_once('-').unwrap();
        let (a, b) = (a.parse().unwrap(), b.parse().unwrap());
        Self {
            policy: a..=b,
            ch,
            password,
        }
    }
    fn is_valid_part_one(&self) -> bool {
        self.policy
            .contains(&self.password.chars().filter(|c| *c == self.ch).count())
    }
    fn is_valid_part_two(&self) -> bool {
        (self.password.chars().nth(*self.policy.start() - 1).unwrap() == self.ch)
            ^ (self.password.chars().nth(*self.policy.end() - 1).unwrap() == self.ch)
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    Some(parse(input).filter(Line::is_valid_part_one).count())
}

pub fn part_two(input: &str) -> Option<usize> {
    Some(parse(input).filter(Line::is_valid_part_two).count())
}

fn parse(input: &str) -> impl Iterator<Item = Line<'_>> {
    input.lines().map(Line::from_str)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(542));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(360));
    }
}
