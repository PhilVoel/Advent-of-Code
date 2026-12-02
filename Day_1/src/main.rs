use std::{env::args, fs};

fn main() {
    let numbers: Vec<usize> = fs::read_to_string("input.txt").unwrap().lines().map(|line| {
        line.parse::<usize>().unwrap()
    }).collect();
    let mut count = [0; 1000];
    for n in numbers {
        count[n] += 1;
    }
    if args().any(|a| a == "--part2") {
        let (mut max, mut max2, mut max3) = ((0,0), (0,0), (0,0));
        for (i, n) in count.into_iter().enumerate() {
            if n > max3.1 {
                if n > max2.1 {
                    max3 = max2;
                    if n > max.1 {
                        max2 = max;
                        max = (i, n);
                    } else {
                        max2 = (i, n);
                    }
                } else {
                    max3 = (i, n)
                }
            }
        }
        println!("{}", max.0 * max2.0 * max3.0);
    } else {
        let (mut min, mut min2, mut min3) = ((0,1000), (0,1000), (0,1000));
        for (i, n) in count.into_iter().enumerate() {
            if n == 0 {
                continue;
            }
            if n < min3.1 {
                if n < min2.1 {
                    min3 = min2;
                    if n < min.1 {
                        min2 = min;
                        min = (i, n);
                    } else {
                        min2 = (i, n);
                    }
                } else {
                    min3 = (i, n)
                }
            }
        }
        println!("{}", min.0 * min2.0 * min3.0);
    }
}
