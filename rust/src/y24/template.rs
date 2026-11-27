use crate::y24::fetch_and_parse_y24_file;
use regex::Regex;

pub fn problem_n_1() -> u32 {
    let lines = fetch_and_parse_pn_lines();
    lines.iter().len() as u32
}

pub fn problem_n_2() -> u32 {
    let lines = fetch_and_parse_pn_lines();
    lines.iter().len() as u32
}

fn fetch_and_parse_pn_lines() -> Vec<Line>{
    let re = Regex::new(r"TODO").unwrap();
    fetch_and_parse_y24_file::<Line, N>(x, re, |[n1]| {
        0u32
    })
}

type Line = u32;
const N: usize = 1;