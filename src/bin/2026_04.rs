all_aoc::solution!(4, 2026);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Oraange,
    Yellow,
    Green,
    Blue,
    Violet,
}
impl TryFrom<char> for Color {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'r' => Self::Red,
            'o' => Self::Oraange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            x => return Err(x),
        })
    }
}
pub fn part_one(input: &str) -> Option<usize> {
    Some(parse(input).map(length_lowest_substring).sum())
}
#[expect(clippy::needless_pass_by_value, reason = "has to be stored somewhere")]
fn length_lowest_substring(vec: Vec<Option<Color>>) -> usize {
    for length in 1..=vec.len() {
        if length_is_possible(&vec, length) {
            return length;
        }
    }
    unreachable!()
}
fn length_is_possible(vec: &[Option<Color>], length: usize) -> bool {
    let mut substring = vec![None; length];
    for (i, c) in vec.iter().enumerate() {
        let Some(c) = c else {
            continue;
        };
        let sub = substring
            .get_mut(i % length)
            .expect("% length for a length long vec");
        match sub {
            None => *sub = Some(*c),
            Some(x) if *x != *c => return false,
            _ => {}
        }
    }
    true
}
pub fn part_two(input: &str) -> Option<usize> {
    Some(length_lowest_substring(parse(input).flatten().collect()))
}
fn parse(input: &str) -> impl Iterator<Item = Vec<Option<Color>>> {
    input.lines().map(|l| {
        l.chars()
            .map(|c| match c.try_into() {
                Ok(color) => Some(color),
                Err('?') => None,
                _ => unreachable!(),
            })
            .collect()
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("rgbrgbrgbr"), Some(3));
        assert_eq!(part_one("?rv"), Some(2));
        assert_eq!(part_one("o??v???y"), Some(5));
        assert_eq!(part_one("??bg?v??"), Some(4));
        assert_eq!(part_one("??b?????"), Some(1));
        assert_eq!(part_one("???"), Some(1));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(8_144));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            part_one("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
            Some(16)
        );
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(1_932));
    }
}
