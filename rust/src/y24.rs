pub mod p1;
pub mod p2;
pub mod p3;

use crate::utils::{fetch_and_parse_file, fetch_and_parse_file_regex};
use regex::Regex;
use crate::y24::p1::{problem_1_1, problem_1_2};
use crate::y24::p2::{problem_2_1, problem_2_2};
use crate::y24::p3::{problem_3_1, problem_3_2};

fn fetch_and_parse_y24_file_regex<T, const N: usize>(
    problem: u8,
    re: Regex,
    transform_line: fn([&str; N]) -> T,
) -> Vec<T> {
    fetch_and_parse_file_regex::<T, N>(2024, problem, re, transform_line)
}

fn fetch_and_parse_y24_file<T, F>(
    problem: u8,
    transform_line: F,
) -> Vec<T> where
    F: FnMut(&str) -> T, {
    fetch_and_parse_file(2024, problem, transform_line)
}

pub fn do_2024_problem(problem: u8, part: u8) -> u32 {
    match (problem, part) {
        (1,1) => problem_1_1(),
        (1,2) => problem_1_2(),
        (2,1) => problem_2_1(),
        (2,2) => problem_2_2(),
        (3,1) => problem_3_1(),
        (3,2) => problem_3_2(),
        _ => unimplemented!()
    }
}