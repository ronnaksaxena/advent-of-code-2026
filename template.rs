use std::fs;

fn main() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../input.txt"))
        .expect("Failed to read input.txt");

    for line in input.lines() {
        println!("{}", line);
    }
}