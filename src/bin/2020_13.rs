use all_aoc::helper::misc::gcd;

all_aoc::solution!(13, 2020);

pub fn part_one(input: &str) -> Option<u32> {
    let (depart, buses) = parse(input);
    buses
        .into_iter()
        .flatten()
        .map(|id| ((id - depart % id) % id, id))
        .min()
        .map(|(wait, id)| wait * id)
}

pub fn part_two(input: &str) -> Option<u64> {
    let (_, buses) = parse(input);
    let (t, _) = buses
        .into_iter()
        .enumerate()
        .filter_map(|(offset, id)| Some((offset as u64, u64::from(id?))))
        .try_fold((0, 1), |(t, step), (offset, id)| {
            let g = gcd(step, id);
            let t = (0..id / g)
                .map(|k| t + k * step)
                .find(|t| (t + offset) % id == 0)?;
            Some((t, step / g * id))
        })?;
    Some(t)
}

fn parse(input: &str) -> (u32, Vec<Option<u32>>) {
    let (x, y) = input.split_once('\n').unwrap();
    let x = x.trim().parse().unwrap();
    let y = y.trim().split(',').map(|s| s.parse().ok()).collect();
    (x, y)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(295));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(2_545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(1_068_781));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(266_204_454_441_577));
    }
}
