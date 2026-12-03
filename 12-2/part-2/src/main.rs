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
    let mut cur: char = 'r';
    let mut total_distance: i32 = 0;

    for nextPos in program.chars() {
        let distanceTraveled = findNextDistance(cur, nextPos);
        cur = nextPos;
        total_distance += distanceTraveled;
    }

    total_distance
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

