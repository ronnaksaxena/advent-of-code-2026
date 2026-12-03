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
    // Test cases
    println!("{}", solve("vrvbvg".to_string())); // 33
    println!("{}", solve("groovyyoyo".to_string())); // 55
    println!("{}", solve("roygbvroygbvroygbv".to_string())); // 103

    // let input = fs::read_to_string("../input.txt")
    // .expect("Failed to read input.txt");

    // let mut programArr: Vec<&str> = Vec::new();
    // for line in input.lines() {
    //     programArr.push(line);
    // }

    // let program = programArr.concat();
    // println!("{}", solve(program.to_string()));
}

fn solve(program: String) -> i32 {
    let order = vec!(["r", "o", "y", "g", "b", "v"]);
    let mut max_dist: i32 = 0;

    // first find count of each char
    let mut counts = HashMap::new();
    for c in program.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    // start with the 'r's
    max_dist = (counts['r'] * 7);
    let mut prevGroup: char = 'r';
    // group in rev order and accumulate distance
    for c in order.rev() {
        // skip if are none
        if counts
    }

}

// if order[next] > order[cur]: distance is next - cur
// else: distance is 6 - (order[next] - order[cur])
// fn(y, o) => 5
// fn(b, y) => 4
fn findNextDistance(cur: char, next: char) -> i32 {
    let cur_I = ORDER[&cur];
    let next_I = ORDER[&next];
    if next_I > cur_I {
        next_I - cur_I
    } else {
        6 - (cur_I - next_I)
    }
}
