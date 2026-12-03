use std::{cmp, fs};

fn main() {

    match parse_input("/../test5.txt") {
        Err(e) => println!("Received error: {}", e),
        Ok(forrest) => println!("Test case 5 is {}, expecting 1", solve(&forrest))
    }
    match parse_input("/../test6.txt") {
        Err(e) => println!("Received error: {}", e),
        Ok(forrest) => println!("Test case 6 is {}, expecting 1", solve(&forrest))
    }
    match parse_input("/../test7.txt") {
        Err(e) => println!("Received error: {}", e),
        Ok(forrest) => println!("Test case 7 is {}, expecting 6", solve(&forrest))
    }
    match parse_input("/../test8.txt") {
        Err(e) => println!("Received error: {}", e),
        Ok(forrest) => println!("Test case 8 is {}, expecting 5", solve(&forrest))
    }
    match parse_input("/../test9.txt") {
        Err(e) => println!("Received error: {}", e),
        Ok(forrest) => println!("Test case 9 is {}, expecting 196", solve(&forrest))
    }
        match parse_input("/../input.txt") {
        Err(e) => println!("Received error: {}", e),
        Ok(forrest) => println!("Solution is {}", solve(&forrest))
    }
}

fn parse_input(path: &'static str) -> Result<Vec<Vec<char>>, Box<dyn std::error::Error>> {
    let input = fs::read_to_string(format!("{}{}", env!("CARGO_MANIFEST_DIR"), path))
        .expect("Failed to read input.txt");

    let mut res: Vec<Vec<char>> = Vec::new();


    for line in input.lines() {
        let row: Vec<char>= line.chars().collect();
        res.push(row);
    }

    Ok(res)

}

fn solve(forrest: &Vec<Vec<char>>) -> i32 {
    let mut ans: i32 = 0;
    for (r_idx, r) in forrest.iter().enumerate() {
        for (c_idx, _) in r.iter().enumerate() {
            ans += find_squares(r_idx, c_idx, forrest)
        }
    }
    ans
}

fn find_squares(r_i: usize, c_i: usize, forrest: &Vec<Vec<char>>) -> i32 {
    let remaining_length = cmp::min(forrest.len() - r_i , forrest[0].len() - c_i);
    (1..remaining_length).filter(|l| is_square(r_i, c_i, l, forrest)).count() as i32
}

fn is_square(r_i: usize, c_i: usize, l: &usize, forrest: &Vec<Vec<char>>) -> bool {
    if r_i + l >= forrest.len() || c_i + l >= forrest[0].len() {
        return false
    } else {
        let is_square = forrest[r_i][c_i] == '#' && 
            forrest[r_i][c_i + l] == '#' && 
            forrest[r_i + l][c_i] == '#' &&
            forrest[r_i + l][c_i + l] == '#';
        
        is_square
    }
}