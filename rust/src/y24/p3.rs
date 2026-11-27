use crate::y24::fetch_and_parse_y24_file;
use regex::Regex;

pub fn problem_3_1() -> u32 {
    let lines = fetch_and_parse_lines_p1();
    lines.iter().flatten().fold(0, |res, (x, y)| res + x * y)
}

pub fn problem_3_2() -> u32 {
    let lines = fetch_and_parse_lines_p2();
    lines.iter().flatten().fold(0, |res, (x, y)| res + x * y)
}

fn fetch_and_parse_lines_p1() -> Vec<Line> {
    let re = Regex::new(r"mul\((\d+),(\d+)\)").unwrap();
    fetch_and_parse_y24_file(3, |line| {
        let mut factors: Vec<(u32, u32)> = Vec::new();
        for (_, [x, y]) in re.captures_iter(line).map(|c| c.extract()) {
            factors.push((x.parse().unwrap(), y.parse().unwrap()))
        }
        factors
    })
}

fn fetch_and_parse_lines_p2() -> Vec<Line> {
    let mut can_multiply = true;
    let re = Regex::new(r"(mul\((\d+),(\d+)\)|don't\(\)|do\(\))").unwrap();
    fetch_and_parse_y24_file(3, |line| {
        let mut factors: Vec<(u32, u32)> = Vec::new();
        for group in re.captures_iter(line) {
            match group.get_match().as_str() {
                "do()" => can_multiply = true,
                "don't()" => can_multiply = false,
                _ => {
                    let x = group.get(2).unwrap().as_str();
                    let y = group.get(3).unwrap().as_str();
                    if can_multiply {
                        factors.push((x.parse().unwrap(), y.parse().unwrap()))
                    }
                }
            }
        }
        factors
    })
}

type Line = Vec<(u32, u32)>;
