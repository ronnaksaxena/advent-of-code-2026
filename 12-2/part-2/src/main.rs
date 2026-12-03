use std::fs;
use std::collections::HashMap;
use std::sync::LazyLock;

// order is "r", "o", "y", "g", "b", "v"
static ORDER: LazyLock<HashMap<char, i32>> = LazyLock::new(|| {
    HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ])
});

/*
The optimal order to yield the greatest distance will always be 
all of the 'r's, all of the 'v's, 'b's, 'g's, 'y's, 'o's
ex: rrrvvvbbbgggyyyooo
This is because the largest distance from 1 waypoint is itself r -> r (+6)
and
The next largest distance is the one before it r -> v -> b etc (+5)

Edge case is if you are missing any chars you just pick the next closest one
example: "br" becomes r -> b (+4)


*/

fn main() {
    // // Test cases
    // println!("Test 1");
    // println!("{}", solve("vrvbvg".to_string())); // 33
    // println!("Test 2");
    // println!("{}", solve("groovyyoyo".to_string())); // 55
    // println!("Test 3");
    // println!("{}", solve("roygbvroygbvroygbv".to_string())); // 103

    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../input.txt"))
        .expect("Failed to read input.txt");

    let mut programArr: Vec<&str> = Vec::new();
    for line in input.lines() {
        programArr.push(line);
    }

    let program = programArr.concat();
    println!("{}", solve(program.to_string()));
}

fn solve(program: String) -> i32 {
    let order = "roygbv";
    let mut max_dist: i32 = 0;

    // first find count of each char
    let mut counts = HashMap::new();
    for c in program.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    // start with the 'r's
    max_dist = counts[&'r'] * 6;
    let mut prevGroup: char = 'r';
    // group in rev order and accumulate distance
    for c in order.chars().rev() {
        if c.eq(&'r') {
            // Checked all groups
            break;
        }
        match counts.get(&c) {
            Some(count) => {
                // add distance from prev group
                max_dist += findNextDistance(prevGroup, c);
                // add by the product of remaining same chars (count-1) and 6
                max_dist += (count-1) * 6;
                prevGroup = c;
            },
            None => {
                // skip if none
                continue;
            }
        }
    }

    max_dist

}

// if order[next] > order[cur]: distance is next - cur
// else: distance is 6 - (order[next] - order[cur])
// fn(y, o) => 5
// fn(b, y) => 4
fn findNextDistance(cur: char, next: char) -> i32 {
    let cur_i = ORDER[&cur];
    let next_i = ORDER[&next];
    if next_i > cur_i {
        next_i - cur_i
    } else {
        6 - (cur_i - next_i)
    }
}
