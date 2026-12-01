all_aoc::solution!(5, 2020);

pub fn part_one(input: &str) -> Option<u32> {
    Some(parse(input).map(seat_id).max().unwrap())
}
fn seat_id(l: &str) -> u32 {
    let row = l.chars().take(7).fold(0, |acc, e| match e {
        'F' => acc << 1,
        'B' => (acc << 1) + 1,
        x => unreachable!("{x} is not valid"),
    });

    let col = l.chars().skip(7).fold(0, |acc, e| match e {
        'L' => acc << 1,
        'R' => (acc << 1) + 1,
        x => unreachable!("{x} is not valid"),
    });
    row * 8 + col
}
pub fn part_two(input: &str) -> Option<u32> {
    let mut vec = parse(input).map(seat_id).collect::<Vec<_>>();
    vec.sort_unstable();
    Some(vec.windows(2).find(|w| w[1] - w[0] == 2).unwrap()[0] + 1)
}
fn parse(input: &str) -> impl Iterator<Item = &str> {
    input.lines()
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(seat_id("FBFBBFFRLR"), 357);
        assert_eq!(seat_id("BFFFBBFRRR"), 567);
        assert_eq!(seat_id("FFFBBBFRRR"), 119);
        assert_eq!(seat_id("BBFFBBFRLL"), 820);
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(991));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(534));
    }
}
