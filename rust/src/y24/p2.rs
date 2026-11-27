use crate::y24::fetch_and_parse_y24_file;

pub fn problem_2_1() -> u32 {
    let lines = fetch_and_parse_p2_lines();
    lines.iter().filter(|line| is_safe(line)).count() as u32
}

pub fn problem_2_2() -> u32 {
    let lines = fetch_and_parse_p2_lines();
    lines.iter().filter(|line| is_safe_dampened(line)).count() as u32
}

fn is_safe(line: &Line) -> bool {
    is_ascending(line) || is_descending(line)
}

fn is_safe_dampened(line: &Line) -> bool {
    if is_safe(line) {
        return true;
    };
    for i in 0..line.len() {
        let mut tmp = line.clone();
        tmp.remove(i);
        if is_safe(&tmp) {
            return true;
        };
    }
    false
}

fn is_ascending(line: &Line) -> bool {
    let mut prev = line[0] - 1;
    for x in line {
        match x - prev {
            1..=3 => (),
            _ => return false,
        };
        prev = *x
    }
    true
}

fn is_descending(line: &Line) -> bool {
    let mut prev = line[0] + 1;
    for x in line {
        match prev - x {
            1..=3 => (),
            _ => return false,
        };
        prev = *x
    }
    true
}

fn fetch_and_parse_p2_lines() -> Vec<Line> {
    fetch_and_parse_y24_file(2, |line| {
        line.split(" ").map(|x| x.parse::<i32>().unwrap()).collect()
    })
}

type Line = Vec<i32>;
