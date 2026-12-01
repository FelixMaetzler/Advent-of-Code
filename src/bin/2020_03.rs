use all_aoc::helper::grid::{dense::DenseGrid, index::GridIndex as _};

all_aoc::solution!(3, 2020);

#[derive(Debug, Clone, Copy)]
enum Tile {
    Open,
    Tree,
}
impl TryFrom<char> for Tile {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Open),
            '#' => Ok(Self::Tree),
            x => Err(x),
        }
    }
}
pub fn part_one(input: &str) -> Option<u64> {
    let grid = parse(input);
    Some(find_trees(&grid, 3, 1))
}
fn find_trees(grid: &DenseGrid<Tile>, right: usize, down: usize) -> u64 {
    let (width, height) = (grid.get_row(0).count(), grid.get_col(0).count());
    let mut cnt = 0;
    let mut row = 0;
    for col in (down..height).step_by(down) {
        row = (row + right) % width;
        if matches!(grid[(col, row).to_flat_index(grid)], Tile::Tree) {
            cnt += 1;
        }
    }
    cnt
}
pub fn part_two(input: &str) -> Option<u64> {
    let grid = parse(input);
    Some(
        [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)]
            .map(|(right, down)| find_trees(&grid, right, down))
            .iter()
            .product(),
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
        let result = part_one(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(7));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(169));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(336));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(7_560_370_818));
    }
}
