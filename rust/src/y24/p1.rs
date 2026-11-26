use crate::y24::fetch_y24_file;
use regex::Regex;

pub fn p1() -> u32 {
    let file = fetch_y24_file(1);
    let re = Regex::new(r"(\d+)\s+(\d+)").unwrap();
    let lines: Vec<(u32, u32)> = file
        .lines()
        .map(|line| {
            let (_, [n1, n2]) = re.captures(line).unwrap().extract();
            (n1.parse().unwrap(), n2.parse().unwrap())
        })
        .collect();
    let mut first_column: Vec<u32> = lines.iter().map(|(n1, _)| *n1).collect();
    first_column.sort();
    let mut second_column: Vec<u32> = lines.iter().map(|(_, n2)| *n2).collect();
    second_column.sort();
    first_column
        .iter()
        .zip(second_column.iter())
        .fold(0, |res, (n1, n2)| res + n1.abs_diff(*n2))
}
