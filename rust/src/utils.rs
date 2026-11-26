use reqwest::Url;
use reqwest::blocking::Client;
use reqwest::cookie::Jar;
use std::env;
use std::sync::Arc;

pub fn fetch_file(year: u32, problem: u8) -> String {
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
