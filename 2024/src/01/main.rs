// AOC 2024 Day 1

use std::fs::File;
use std::io::{Result, Read, BufRead, BufReader};


fn parse(stream: impl Read) -> (Vec<i32>, Vec<i32>) {
    let reader = BufReader::new(stream);
    let data = reader.lines().map(|result| {
        let line = result.unwrap();
        let parts: Vec<i32> = line.trim().split_whitespace().map(|e| e.parse::<i32>().unwrap()).take(2).collect();
        return (parts[0], parts[1])
    });
    return data.unzip();
}

fn solve1(a: &Vec<i32>, b: &Vec<i32>) -> i32 {
    let mut first = a.clone();
    let mut second = b.clone();
    let mut result: i32 = 0;

    first.sort();
    second.sort();

    for (left, right) in first.into_iter().zip(second.into_iter()) {
        let distance = (left - right).abs();
        result += distance;
    }

    return result;
}

fn solve2(a: &Vec<i32>, b: &Vec<i32>) -> i32 {
    let mut result: i32 = 0;

    for item in a {
        let count = b.clone().into_iter().filter(|e| *e == *item).count();
        result += item * (count as i32);
    }

    return result;
}

fn main() -> Result<()> {
    let filename = std::env::args().nth(1).expect("filename is missing");
    let file = File::open(&filename).expect("file is not accessible");

    let (a, b) = parse(file);

    println!("[1] {:?}", solve1(&a, &b));
    println!("[2] {:?}", solve2(&a, &b));

    return Ok(());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const EXAMPLE: &str = concat!(
        "3 4\n",
        "4 3\n",
        "2 5\n",
        "1 3\n",
        "3 9\n",
        "3 3\n",
    );

    #[test]
    fn part1_example() {
        let data = Cursor::new(EXAMPLE);
        let (a, b) = parse(data);
        let result = solve1(&a, &b);
        assert_eq!(result, 11);
    }

    #[test]
    fn part2_example() {
        let data = Cursor::new(EXAMPLE);
        let (a, b) = parse(data);
        let result = solve2(&a, &b);
        assert_eq!(result, 31);
    }
}
