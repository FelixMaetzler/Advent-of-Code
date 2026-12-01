use all_aoc::helper::{
    grid::{Grid as _, dense::DenseGrid},
    position::Direction8,
};

all_aoc::solution!(11, 2020);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Floor,
    Empty,
    Occupied,
}
impl TryFrom<char> for Tile {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Floor),
            'L' => Ok(Self::Empty),
            '#' => Ok(Self::Occupied),
            x => Err(x),
        }
    }
}
pub fn part_one(input: &str) -> Option<usize> {
    let mut new = parse(input);
    loop {
        let last = new.clone();
        new = execute_step_part_1(&new);
        if new == last {
            return Some(new.iter().filter(|t| matches!(t, Tile::Occupied)).count());
        }
    }
}

fn execute_step_part_1(grid: &DenseGrid<Tile>) -> DenseGrid<Tile> {
    let mut new = grid.clone();
    for i in 0..grid.len() {
        if matches!(grid[i], Tile::Empty)
            && !grid
                .get_neigbors8(i)
                .any(|(_, t)| matches!(t, Tile::Occupied))
        {
            new[i] = Tile::Occupied;
        } else if matches!(grid[i], Tile::Occupied)
            && grid
                .get_neigbors8(i)
                .filter(|(_, t)| matches!(t, Tile::Occupied))
                .count()
                >= 4
        {
            new[i] = Tile::Empty;
        }
    }
    new
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut new = parse(input);
    loop {
        let last = new.clone();
        new = execute_step_part_2(&new);
        if new == last {
            return Some(new.iter().filter(|t| matches!(t, Tile::Occupied)).count());
        }
    }
}
fn execute_step_part_2(grid: &DenseGrid<Tile>) -> DenseGrid<Tile> {
    let mut new = grid.clone();
    for i in 0..grid.len() {
        if matches!(grid[i], Tile::Empty) && visible_occupied(grid, i) == 0 {
            new[i] = Tile::Occupied;
        } else if matches!(grid[i], Tile::Occupied) && visible_occupied(grid, i) >= 5 {
            new[i] = Tile::Empty;
        }
    }
    new
}
fn visible_occupied(grid: &DenseGrid<Tile>, i: usize) -> usize {
    Direction8::all_dirs()
        .into_iter()
        .filter(|&dir| {
            let mut cur = grid.get_dir8(i, dir);
            while let Some((pos, tile)) = cur {
                match tile {
                    Tile::Occupied => return true,
                    Tile::Empty => return false,
                    Tile::Floor => cur = grid.get_dir8(pos, dir),
                }
            }
            false
        })
        .count()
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
        assert_eq!(result, Some(37));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(2_368));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(26));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(2_124));
    }
}
