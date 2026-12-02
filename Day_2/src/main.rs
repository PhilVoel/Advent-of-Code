use std::{env::args, fs};

fn main() {
    let steps: Vec<i32> = fs::read_to_string("input.txt").unwrap().lines().next().unwrap().chars().map(|c| {
        match c {
            'r' => 6,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        }
    }).collect();
    let mut dist = 0;
    for next in steps.iter() {
        dist += (next - dist - 1).rem_euclid(6) + 1;
    }
    if args().any(|a| a == "--part2") {
        println!("{}", steps.len() * 6 - 5);
    } else {
        println!("{dist}");
    }
}
