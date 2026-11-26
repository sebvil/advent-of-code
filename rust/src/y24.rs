pub mod p1;

use crate::utils::fetch_file;
fn fetch_y24_file(problem: u8) -> String {
    fetch_file(2024, problem)
}
