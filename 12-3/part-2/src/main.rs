use std::{cmp::{self, max}, fs};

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
        for (c_idx, c) in r.iter().enumerate() {
            ans += find_squares(r_idx, c_idx, forrest);
        }
        
    }
    ans
}

#[derive(Debug)]
struct Point {
    r: usize,
    c: usize,
}

fn find_squares(r_i: usize, c_i: usize, forrest: &Vec<Vec<char>>) -> i32 {
    let mut squares = 0;
    let max_side_length = cmp::min(forrest.len(), forrest[0].len());
    for l in 1..=max_side_length {
        for rotate in 0..l {
            if is_square(r_i, c_i, rotate, l, forrest) {
                squares += 1;
            }
        }
    }
    squares
}

fn is_square(row: usize, col: usize, rotate: usize, l: usize, forrest: &Vec<Vec<char>>) -> bool {
    let tl = Point { r: row , c: col + rotate};
    let tr = Point { r: row + rotate, c: col + l };
    let br = Point { r: row + l, c: (col+l) - rotate };

    // println!("row {} rotate {}", row, rotate);
    let bl = Point { r: (row+l) - rotate, c: col };

    // if rotate == 1 && l == 4 && row == 0 && col == 0 {
    //     dbg!("tl {}, tr {}, br {}, bl {}", &tl, &tr, &br, &bl);
    // }

    return in_bounds(&tl, forrest) && 
    forrest[tl.r][tl.c] == '#' && 
    in_bounds(&tr, forrest) && 
    forrest[tr.r][tr.c] == '#' &&
    in_bounds(&br, forrest) &&
    forrest[br.r][br.c] == '#' &&
    in_bounds(&bl, forrest) &&
    forrest[bl.r][bl.c] == '#'

}

fn in_bounds(p: &Point, forrest: &Vec<Vec<char>>) -> bool {
    p.r < forrest.len() && p.c < forrest[0].len()
}
