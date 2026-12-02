all_aoc::solution!(2, 2026);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Red,
}
impl TryFrom<char> for Color {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            x => return Err(x),
        })
    }
}
const COLORS: [Color; 6] = [
    Color::Red,
    Color::Orange,
    Color::Yellow,
    Color::Green,
    Color::Blue,
    Color::Violet,
];
pub fn part_one(input: &str) -> Option<u32> {
    let mut cur = Color::Red;
    let mut cnt = 0;
    for c in parse(input) {
        cnt += distance_to_next(cur, c);
        cur = c;
    }
    Some(cnt)
}
fn distance_to_next(cur: Color, next: Color) -> u32 {
    let mut waypoints = COLORS.into_iter().cycle();
    while let Some(x) = waypoints.next()
        && x != cur
    {}
    let mut cnt = 0;
    loop {
        let x = waypoints.next().unwrap();
        cnt += 1;
        if x == next {
            return cnt;
        }
    }
}
pub fn part_two(input: &str) -> Option<u32> {
    let mut cur = Color::Red;
    let mut cnt = 0;
    let mut vec = parse(input).collect::<Vec<_>>();
    vec.sort();
    vec.reverse();
    for c in vec {
        cnt += distance_to_next(cur, c);
        cur = c;
    }
    Some(cnt)
}
fn parse(input: &str) -> impl Iterator<Item = Color> {
    input.chars().map(|c| c.try_into().unwrap())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(3_645));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(5_887));
    }
}
