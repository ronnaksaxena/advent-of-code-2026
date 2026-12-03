use std::fs;
use std::collections::HashMap;

fn main() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../input.txt"))
        .expect("Failed to read input.txt");

    let mut ids: Vec<i32> = Vec::new();
    for line in input.lines() {
        ids.push(line.parse().unwrap())
    }

    println!("{}", solve(ids))
}

fn solve(ids: Vec<i32>) -> i32 {
    let mut counts = HashMap::new();

    for i in ids.iter() {
        let c = counts.entry(i).or_insert(0);
        *c += 1;
    }

    let mut counts: Vec<(&i32, i32)> = counts.into_iter().collect();
    counts.sort_by_key(|&(_k, v)| std::cmp::Reverse(v));

    counts.iter().take(3).map(|&(k, _)| k).product()
}

