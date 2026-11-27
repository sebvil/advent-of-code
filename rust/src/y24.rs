pub mod p1;

use crate::utils::fetch_and_parse_file;
use regex::Regex;
use crate::y24::p1::{problem_1_1, problem_1_2};

fn fetch_and_parse_y24_file<T, const N: usize>(
    problem: u8,
    re: Regex,
    transform_line: fn([&str; N]) -> T,
) -> Vec<T> {
    fetch_and_parse_file::<T, N>(2024, problem, re, transform_line)
}

pub fn do_2024_problem(problem: u8, part: u8) -> u32 {
    match (problem, part) {
        (1,1) => problem_1_1(),
        (1,2) => problem_1_2(),
        _ => unimplemented!()
    }
}