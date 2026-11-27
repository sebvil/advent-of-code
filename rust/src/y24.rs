pub mod p1;

use crate::utils::fetch_and_parse_file;
use regex::Regex;

pub fn fetch_and_parse_y24_file<T, const N: usize>(
    problem: u8,
    re: Regex,
    transform_line: fn([&str; N]) -> T,
) -> Vec<T> {
    fetch_and_parse_file::<T, N>(2024, problem, re, transform_line)
}
