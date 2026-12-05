use std::{collections::HashSet, fs};

fn main() {

    // dbg!("{}", is_valid_proc(&vec!['v', 'r'], "?rv"));
    // dbg!("{}", is_valid_proc(&vec!['b', 'v', 'b', 'g'], "??bg?v??"));
    // dbg!("{}", is_valid_proc(&vec!['b'], "??b?????"));
    // dbg!("{}", is_valid_proc(&vec!['r', 'g', 'b'], "rgbrgbrgbr"));
    // println!("{}", get_min_proc("rgbrgbrgbr")); // 3
    // println!("{}", get_min_proc("?rv")); // 2
    // println!("{}", get_min_proc("o??v???y")); // 5
    // println!("{}", get_min_proc("??bg?v??")); // 4
    // println!("{}", get_min_proc("??b?????")); // 1
    // println!("{}", get_min_proc("???")); // 1

    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../input.txt"))
        .expect("Failed to read input.txt");

    let mut ans = 0;
    for barcode in input.lines() {
        ans += get_min_proc(barcode);
    }
    println!("total instructions: {}", ans);

}

fn get_min_proc(barcode: &str) -> i32 {
    // ??? case
    if barcode.chars().all(|c| c == '?') {
        return 1;
    }

    let mut unique_chars:  HashSet<char> = barcode.chars().collect();
    unique_chars.remove(&'?');
    let letters: Vec<char> = unique_chars.into_iter().collect();
    for l in 1..barcode.len() {
        let combos = all_combos(&letters, l);
        if combos.iter().any(|p| is_valid_proc(p, barcode)) {
            return l as i32;
        }
    }
    barcode.len() as i32
}

fn all_combos(letters: &Vec<char>, l: usize) -> Vec<String> {
    let mut combos: Vec<String> = Vec::new();
    let mut s = "".to_string();

    fn backtrack(letters: &Vec<char>, s: &mut String, l: usize, combos: &mut Vec<String>) {
        if s.len() == l {
            combos.push(s.clone());
            return;
        }

        for c in letters {
            s.push(*c);
            backtrack(letters, s, l, combos);
            s.pop();
        }
    }

    backtrack(&letters, &mut s, l, &mut combos);
    combos
}

fn is_valid_proc(proc: &str, barcode: &str) -> bool {
    let mut i = 0;
    for c in barcode.chars().into_iter() {
        if !(c == '?' || c == proc.chars().nth(i).unwrap()) {
            return false
        }
        i = (i+1 as usize)%proc.len()
    }

    true
}