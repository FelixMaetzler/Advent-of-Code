use all_aoc::helper::{
    grid::{Grid as _, dense::DenseGrid, index::GridIndex as _},
    position::Position,
};

all_aoc::solution!(3, 2026);

#[derive(Debug, Clone, Copy)]
enum Tile {
    Ground,
    Tree,
}
impl Tile {
    const fn is_tree(self) -> bool {
        matches!(self, Self::Tree)
    }
}
impl TryFrom<char> for Tile {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Ground),
            '#' => Ok(Self::Tree),
            x => Err(x),
        }
    }
}
pub fn part_one(input: &str) -> Option<u32> {
    let grid = parse(input);
    Some(
        (0..grid.len())
            .map(|i| count_part_1(&grid, i.to_position(&grid)))
            .sum(),
    )
}
fn count_part_1(grid: &DenseGrid<Tile>, top_left: Position<usize>) -> u32 {
    if !grid[top_left.to_flat_index(grid)].is_tree() {
        return 0;
    }
    let mut cnt = 0;
    let mut bottom_right = top_left;
    while let Some(x) = bottom_right.dir(all_aoc::helper::position::Direction8::SouthEast, grid) {
        bottom_right = x.to_position(grid);
        if !grid[bottom_right.to_flat_index(grid)].is_tree() {
            continue;
        }
        let top_right = Position {
            x: bottom_right.x,
            y: top_left.y,
        };
        let bottom_left = Position {
            x: top_left.x,
            y: bottom_right.y,
        };
        if !grid[top_right.to_flat_index(grid)].is_tree() {
            continue;
        }
        if !grid[bottom_left.to_flat_index(grid)].is_tree() {
            continue;
        }
        cnt += 1;
    }
    cnt
}
fn count_part_2(grid: &DenseGrid<Tile>, top_left: Position<usize>) -> u32 {
    if !grid[top_left.to_flat_index(grid)].is_tree() {
        return 0;
    }
    let mut cnt = 0;
    for x in top_left.x + 1..grid.width() {
        for y in top_left.y..grid.height() {
            let top_right = Position { x, y };
            if !grid[top_right.to_flat_index(grid)].is_tree() {
                continue;
            }
            let diff = top_right - top_left;
            let Some(bottom_right) = top_right.x.checked_sub(diff.y).map(|x| Position {
                x,
                y: top_right.y + diff.x,
            }) else {
                continue;
            };
            let Some(bottom_left) = top_left.x.checked_sub(diff.y).map(|x| Position {
                x,
                y: top_left.y + diff.x,
            }) else {
                continue;
            };
            if bottom_right.y >= grid.height() {
                continue;
            }
            if !grid[bottom_right.to_flat_index(grid)].is_tree() {
                continue;
            }
            if !grid[bottom_left.to_flat_index(grid)].is_tree() {
                continue;
            }
            cnt += 1;
        }
    }
    cnt
}
pub fn part_two(input: &str) -> Option<u32> {
    let grid = parse(input);
    Some(
        (0..grid.len())
            .map(|i| count_part_2(&grid, i.to_position(&grid)))
            .sum(),
    )
}
fn parse(input: &str) -> DenseGrid<Tile> {
    DenseGrid::from_string(input)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = &all_aoc::cli::read_examples_file(DAY);
        let mut map = input.split("\n\n");
        assert_eq!(part_one(map.next().unwrap()), Some(1));
        assert_eq!(part_one(map.next().unwrap()), Some(1));
        assert_eq!(part_one(map.next().unwrap()), Some(1));
        assert_eq!(part_one(map.next().unwrap()), Some(1));

        assert_eq!(part_one(map.next().unwrap()), Some(2));
        assert_eq!(part_one(map.next().unwrap()), Some(2));
        assert_eq!(part_one(map.next().unwrap()), Some(2));
        assert_eq!(part_one(map.next().unwrap()), Some(2));

        assert_eq!(part_one(map.next().unwrap()), Some(5));

        assert_eq!(part_one(map.next().unwrap()), Some(30));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(285));
    }

    #[test]
    fn test_part_two() {
        let input = &all_aoc::cli::read_examples_file(DAY);
        let mut map = input.split("\n\n").skip(10);
        assert_eq!(part_two(map.next().unwrap()), Some(1));
        assert_eq!(part_two(map.next().unwrap()), Some(1));
        assert_eq!(part_two(map.next().unwrap()), Some(1));
        assert_eq!(part_two(map.next().unwrap()), Some(1));

        assert_eq!(part_two(map.next().unwrap()), Some(6));
        assert_eq!(part_two(map.next().unwrap()), Some(6));

        assert_eq!(part_two(map.next().unwrap()), Some(5));

        assert_eq!(part_two(map.next().unwrap()), Some(196));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(912));
    }
}
