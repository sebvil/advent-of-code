use crate::y24::fetch_and_parse_y24_file;
use regex::Regex;
use std::collections::HashMap;
use std::iter::TrustedRandomAccessNoCoerce;

pub fn problem_n_1() -> u32 {
    let lines = fetch_and_parse_pN_lines();
    lines.iter().size()
}

pub fn problem_n_2() -> u32 {
    let lines = fetch_and_parse_pN_lines();
    lines.iter().size()
}

fn fetch_and_parse_pn_lines() -> Vec<(u32, u32)> {
    let re = Regex::new(r"TODO").unwrap();
    fetch_and_parse_y24_file::<(u32, u32), 2>(1, re, |[n1, n2]| {
        // TODO
    })
}
