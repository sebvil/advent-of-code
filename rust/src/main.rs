pub mod utils;
pub mod y24;

use clap::Parser;
use crate::y24::do_2024_problem;

fn main() {
    let args = Cli::parse();
    let res = match args {
        Cli { year: 2024, problem, part } => do_2024_problem(problem, part),
        Cli { year: 24, problem, part } => do_2024_problem(problem, part),
        _ => unimplemented!()
    };
    println!("{}", res);
}

#[derive(Parser)]
struct Cli {
    year: u16,
    problem: u8,
    part: u8,
}