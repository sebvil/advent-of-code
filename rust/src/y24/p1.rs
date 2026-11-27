use crate::y24::fetch_and_parse_y24_file_regex;
use regex::Regex;
use std::collections::HashMap;

pub fn problem_1_1() -> u32 {
    let lines = fetch_and_parse_p1_lines();
    let mut first_column: Vec<u32> = lines.iter().map(|(n1, _)| *n1).collect();
    first_column.sort();
    let mut second_column: Vec<u32> = lines.iter().map(|(_, n2)| *n2).collect();
    second_column.sort();
    first_column
        .iter()
        .zip(second_column.iter())
        .fold(0, |res, (n1, n2)| res + n1.abs_diff(*n2))
}

pub fn problem_1_2() -> u32 {
    let lines = fetch_and_parse_p1_lines();
    let mut second_column: HashMap<u32, u32> = HashMap::new();
    lines.iter().for_each(|(_, n2)| {
        let count = second_column.entry(*n2).or_insert(0);
        *count += 1
    });
    lines.iter().fold(0, |res, (n1, _)| {
        res + *n1 * *second_column.entry(*n1).or_default()
    })
}

fn fetch_and_parse_p1_lines() -> Vec<(u32, u32)> {
    let re = Regex::new(r"(\d+)\s+(\d+)").unwrap();
    fetch_and_parse_y24_file_regex::<(u32, u32), 2>(1, re, |[n1, n2]| {
        (n1.parse().unwrap(), n2.parse().unwrap())
    })
}
