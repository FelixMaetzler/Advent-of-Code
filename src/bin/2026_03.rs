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
    Some(count_squares(&parse(input), false))
}

pub fn part_two(input: &str) -> Option<u32> {
    Some(count_squares(&parse(input), true))
}

fn parse(input: &str) -> DenseGrid<Tile> {
    DenseGrid::from_string(input)
}

fn is_tree(grid: &DenseGrid<Tile>, x: isize, y: isize) -> bool {
    let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
        return false;
    };
    x < grid.width()
        && y < grid.height()
        && matches!(grid[Position { x, y }.to_flat_index(grid)], Tile::Tree)
}

fn count_squares(grid: &DenseGrid<Tile>, rotated: bool) -> u32 {
    let (w, h) = (grid.width().cast_signed(), grid.height().cast_signed());
    let mut count = 0;

    for y in 0..h {
        for x in 0..w {
            if !is_tree(grid, x, y) {
                continue;
            }
            let max_dy = if rotated { h - 1 - y } else { 0 };
            for dx in 1..w - x {
                for dy in 0..=max_dy {
                    let corners = [
                        (x + dx, y + dy),           // top right
                        (x + dx - dy, y + dy + dx), // bottom right
                        (x - dy, y + dx),           // bottom left
                    ];
                    if corners.iter().all(|&(cx, cy)| is_tree(grid, cx, cy)) {
                        count += 1;
                    }
                }
            }
        }
    }
    count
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
