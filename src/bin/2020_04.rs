use std::collections::HashMap;

all_aoc::solution!(4, 2020);

struct Password<'a> {
    byr: &'a str,
    iyr: &'a str,
    eyr: &'a str,
    hgt: &'a str,
    hcl: &'a str,
    ecl: &'a str,
    pid: &'a str,
}

impl<'a> Password<'a> {
    fn parse(s: &'a str) -> Option<Self> {
        let map = s
            .split_whitespace()
            .map(|e| e.split_once(':').unwrap())
            .collect::<HashMap<_, _>>();
        Some(Self {
            byr: map.get("byr")?,
            iyr: map.get("iyr")?,
            eyr: map.get("eyr")?,
            hgt: map.get("hgt")?,
            hcl: map.get("hcl")?,
            ecl: map.get("ecl")?,
            pid: map.get("pid")?,
        })
    }
    fn is_valid(&self) -> bool {
        if !(1920..=2002_u16).contains(&self.byr.parse().unwrap()) {
            return false;
        }
        if !(2010..=2020_u16).contains(&self.iyr.parse().unwrap()) {
            return false;
        }
        if !(2020..=2030_u16).contains(&self.eyr.parse().unwrap()) {
            return false;
        }
        if !((self.hgt.ends_with("cm")
            && (150..=193).contains(&self.hgt.split_once("cm").unwrap().0.parse().unwrap()))
            || (self.hgt.ends_with("in")
                && (59..=76).contains(&self.hgt.split_once("in").unwrap().0.parse().unwrap())))
        {
            return false;
        }

        if !(self.hcl.chars().count() == 7
            && self.hcl.starts_with('#')
            && self
                .hcl
                .chars()
                .skip(1)
                .all(|c| c.is_ascii_hexdigit() && !c.is_uppercase()))
        {
            return false;
        }
        match self.ecl {
            "amb" | "blu" | "brn" | "gry" | "grn" | "hzl" | "oth" => {}
            _ => return false,
        }
        if !(self.pid.chars().count() == 9 && self.pid.parse::<u64>().is_ok()) {
            return false;
        }
        true
    }
}
pub fn part_one(input: &str) -> Option<usize> {
    Some(parse(input).flatten().count())
}

pub fn part_two(input: &str) -> Option<usize> {
    Some(parse(input).flatten().filter(Password::is_valid).count())
}

fn parse(input: &str) -> impl Iterator<Item = Option<Password<'_>>> {
    input.split("\n\n").map(Password::parse)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&all_aoc::cli::read_examples_file(DAY));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_actual() {
        let result = part_one(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(256));
    }

    #[test]
    fn test_part_two() {
        assert!(
            !parse("eyr:1972 cid:100 hcl:#18171d ecl:amb hgt:170 pid:186cm iyr:2018 byr:1926")
                .flatten()
                .next()
                .unwrap()
                .is_valid()
        );
        assert!(
            !parse("iyr:2019 hcl:#602927 eyr:1967 hgt:170cm ecl:grn pid:012533040 byr:1946")
                .flatten()
                .next()
                .unwrap()
                .is_valid()
        );
        assert!(
            !parse("hcl:dab227 iyr:2012 ecl:brn hgt:182cm pid:021572410 eyr:2020 byr:1992 cid:277")
                .flatten()
                .next()
                .unwrap()
                .is_valid()
        );
        assert!(
            !parse("hgt:59cm ecl:zzz eyr:2038 hcl:74454a iyr:2023 pid:3556412378 byr:2007")
                .flatten()
                .next()
                .unwrap()
                .is_valid()
        );
        assert!(
            parse("pid:087499704 hgt:74in ecl:grn iyr:2012 eyr:2030 byr:1980 hcl:#623a2f")
                .flatten()
                .next()
                .unwrap()
                .is_valid()
        );
        assert!(
            parse("eyr:2029 ecl:blu cid:129 byr:1989 iyr:2014 pid:896056539 hcl:#a97842 hgt:165cm")
                .flatten()
                .next()
                .unwrap()
                .is_valid()
        );
        assert!(
            parse("hcl:#888785 hgt:164cm byr:2001 iyr:2015 cid:88 pid:545766238 ecl:hzl eyr:2022")
                .flatten()
                .next()
                .unwrap()
                .is_valid()
        );
        assert!(
            parse("iyr:2010 hgt:158cm hcl:#b6652a ecl:blu byr:1944 eyr:2021 pid:093154719")
                .flatten()
                .next()
                .unwrap()
                .is_valid()
        );
    }

    #[test]
    fn test_part_two_actual() {
        let result = part_two(&all_aoc::cli::read_inputs_file(DAY));
        assert_eq!(result, Some(198));
    }
}
