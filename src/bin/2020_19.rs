use std::collections::HashMap;

all_aoc::solution!(19, 2020);
enum Rule {
    Char(u8),
    Alt(Vec<Vec<usize>>),
}
fn count_valid(rules: &HashMap<usize, Rule>, msgs: &[&str]) -> usize {
    msgs.iter()
        .filter(|m| ends(rules, 0, m.as_bytes(), 0).contains(&m.len()))
        .count()
}

pub fn part_one(input: &str) -> Option<usize> {
    let (rules, msgs) = parse(input);
    Some(count_valid(&rules, &msgs))
}

fn ends(rules: &HashMap<usize, Rule>, id: usize, msg: &[u8], pos: usize) -> Vec<usize> {
    match &rules[&id] {
        Rule::Char(c) => {
            if msg.get(pos) == Some(c) {
                vec![pos + 1]
            } else {
                vec![]
            }
        }
        Rule::Alt(alts) => alts
            .iter()
            .flat_map(|seq| {
                seq.iter().fold(vec![pos], |positions, &sub| {
                    positions
                        .into_iter()
                        .flat_map(|p| ends(rules, sub, msg, p))
                        .collect()
                })
            })
            .collect(),
    }
}
pub fn part_two(input: &str) -> Option<usize> {
    let (mut rules, msgs) = parse(input);
    rules.insert(8, Rule::Alt(vec![vec![42], vec![42, 8]]));
    rules.insert(11, Rule::Alt(vec![vec![42, 31], vec![42, 11, 31]]));
    Some(count_valid(&rules, &msgs))
}

fn parse(input: &str) -> (HashMap<usize, Rule>, Vec<&str>) {
    let (rules, msgs) = input.split_once("\n\n").unwrap();
    let rules = rules
        .lines()
        .map(|l| {
            let (id, body) = l.split_once(": ").unwrap();
            let rule = body.strip_prefix('"').map_or_else(
                || {
                    Rule::Alt(
                        body.split(" | ")
                            .map(|seq| seq.split(' ').map(|n| n.parse().unwrap()).collect())
                            .collect(),
                    )
                },
                |c| Rule::Char(c.as_bytes()[0]),
            );
            (id.parse().unwrap(), rule)
        })
        .collect();
    (rules, msgs.lines().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(220));
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(439));
    }
}
