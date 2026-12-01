use core::str::FromStr;

use all_aoc::helper::position::{Direction4, Position};

all_aoc::solution!(12, 2020);

enum Action {
    North,
    South,
    East,
    West,
    Left,
    Right,
    Forward,
}
struct ActionStep {
    step: i32,
    action: Action,
}
impl FromStr for ActionStep {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let i = s[1..].parse().unwrap();
        Ok(Self {
            step: i,
            action: match s.chars().next().unwrap() {
                'N' => Action::North,
                'S' => Action::South,
                'E' => Action::East,
                'W' => Action::West,
                'L' => Action::Left,
                'R' => Action::Right,
                'F' => Action::Forward,
                _ => return Err(()),
            },
        })
    }
}
pub fn part_one(input: &str) -> Option<i32> {
    let origin = Position::default();
    let mut pos = origin;
    let mut dir = Direction4::East;
    for a in parse(input) {
        let move_dir = match a.action {
            Action::North => Direction4::North,
            Action::South => Direction4::South,
            Action::East => Direction4::East,
            Action::West => Direction4::West,
            Action::Forward => dir,
            Action::Left => {
                debug_assert_eq!(a.step % 90, 0);
                dir = (0..a.step / 90).fold(dir, |d, _| d.turn_left());
                continue;
            }
            Action::Right => {
                debug_assert_eq!(a.step % 90, 0);
                dir = (0..a.step / 90).fold(dir, |d, _| d.turn_right());
                continue;
            }
        };
        pos += origin.direction(move_dir) * a.step;
    }
    Some(pos.manhattan_distance(&origin))
}
pub fn part_two(input: &str) -> Option<i32> {
    let origin = Position::default();
    let mut ship = origin;
    let mut waypoint = Position { x: 10, y: 1 };
    for a in parse(input) {
        let move_dir = match a.action {
            Action::North => Direction4::North,
            Action::South => Direction4::South,
            Action::East => Direction4::East,
            Action::West => Direction4::West,
            Action::Left => {
                debug_assert_eq!(a.step % 90, 0);
                waypoint = (0..a.step / 90).fold(waypoint, |w, _| Position { x: -w.y, y: w.x });
                continue;
            }
            Action::Right => {
                debug_assert_eq!(a.step % 90, 0);
                waypoint = (0..a.step / 90).fold(waypoint, |w, _| Position { x: w.y, y: -w.x });
                continue;
            }
            Action::Forward => {
                ship += waypoint * a.step;
                continue;
            }
        };
        waypoint += origin.direction(move_dir) * a.step;
    }
    Some(ship.manhattan_distance(&origin))
}
fn parse(input: &str) -> impl Iterator<Item = ActionStep> {
    input.lines().map(|l| l.parse().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(25));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(1_177));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(286));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(46_530));
    }
}
