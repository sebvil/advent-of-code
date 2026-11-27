use regex::Regex;
use reqwest::Url;
use reqwest::blocking::Client;
use reqwest::cookie::Jar;
use std::sync::Arc;
use std::{env, fs};

fn fetch_file(year: u16, problem: u8) -> String {
    let session_cookie = env::var("ADVENT_OF_CODE_COOKIE").unwrap();
    let cookie = &format!("session={session_cookie}; Domain=.adventofcode.com");
    let url = format!("https://adventofcode.com/{year}/day/{problem}/input")
        .parse::<Url>()
        .unwrap();

    let jar = Jar::default();
    jar.add_cookie_str(cookie, &url);
    let client = Client::builder()
        .cookie_store(true)
        .cookie_provider(Arc::new(jar))
        .build()
        .unwrap();
    client.get(url).send().unwrap().text().unwrap()
}

fn read_input(year: u16, problem: u8) -> String {
    let file_name = format!("inputs/{year}_{problem}.txt");
    match fs::read_to_string(&file_name) {
        Ok(content) => content,
        Err(_) => {
            let content = fetch_file(year, problem);
            fs::write(file_name, &content).unwrap();
            content
        }
    }
}

pub fn fetch_and_parse_file_regex<T, const N: usize>(
    year: u16,
    problem: u8,
    re: Regex,
    transform_line: fn([&str; N]) -> T,
) -> Vec<T> {
    fetch_and_parse_file(year, problem, |line| {
        let (_, res): (&_, [&_; N]) = re.captures(line).unwrap().extract();
        transform_line(res)
    })
}

pub fn fetch_and_parse_file<T, F>(year: u16, problem: u8, mut transform_line: F) -> Vec<T>
where
    F: FnMut(&str) -> T,
{
    let file = read_input(year, problem);
    let lines: Vec<T> = file.lines().map(|line| transform_line(line)).collect();
    lines
}
