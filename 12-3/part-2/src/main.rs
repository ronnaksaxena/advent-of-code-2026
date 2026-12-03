use std::{cmp, fs};

fn main() {

    match parse_input("/../test1.txt") {
        Err(e) => println!("Received error: {}", e),
        Ok(forrest) => println!("Test case 1 is {}, expecting 1", solve(&forrest))
    }
    match parse_input("/../test2.txt") {
        Err(e) => println!("Received error: {}", e),
        Ok(forrest) => println!("Test case 2 is {}, expecting 2", solve(&forrest))
    }
    match parse_input("/../test3.txt") {
        Err(e) => println!("Received error: {}", e),
        Ok(forrest) => println!("Test case 3 is {}, expecting 5", solve(&forrest))
    }
    match parse_input("/../test4.txt") {
        Err(e) => println!("Received error: {}", e),
        Ok(forrest) => println!("Test case 4 is {}, expecting 30", solve(&forrest))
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

struct Point {
    r: usize,
    c: usize,
}

fn find_squares(r_i: usize, c_i: usize, forrest: &Vec<Vec<char>>) -> i32 {
    let remaining_length = cmp::min(forrest.len() - r_i , forrest[0].len() - c_i);
    (1..remaining_length).filter(|l| is_square(&Point { r: r_i, c: c_i}, *l as i32, forrest)).count() as i32
}

fn is_square(tl: &Point, l: i32, forrest: &Vec<Vec<char>>) -> bool {
    for i in 0..l {
        let sr = i as usize;
        let sl = (l - i) as usize;
        let (tr, br, bl) = find_remaining_verticies(tl, sr, sl);
        if in_bounds(&tr, forrest) && 
            forrest[tr.r][tr.c] == '#' && 
            in_bounds(&br, forrest) && 
            forrest[br.r][br.c] == '#' &&
            in_bounds(&bl, forrest) &&
            forrest[bl.r][bl.c] == '#'  {
                return true
            }
    }
    false
    
}

fn find_remaining_verticies(tl: &Point, sr: usize, sl: usize) -> (Point, Point, Point) {
    dbg!("tl.r {}, tl.c {}, sr {}, sl {}", tl.r, tl.c, sr, sl);
    let tr = Point { r: tl.r+sl, c: tl.c-sr };
    let br = Point { r: tr.r+sr, c: tr.c-sl };
    let bl = Point { r: br.r-sr, c: br.c-sl };
    (tr, br, bl)
}

fn in_bounds(p: &Point, forrest: &Vec<Vec<char>>) -> bool {
    p.r < forrest.len() && p.c < forrest[0].len()
}
