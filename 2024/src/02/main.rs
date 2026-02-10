// AOC 2024 Day 2

use std::fs::File;
use std::io::{BufRead, BufReader, Read};


fn parse(stream: impl Read) -> Vec<Vec<i32>> {
    let file = BufReader::new(stream);
    let data = file.lines().map(|result| {
        let line: String = result.unwrap();
        let parts: Vec<i32> = line.trim().split_whitespace().map(|e| e.parse::<i32>().unwrap()).collect();
        return parts;
    });
    return data.collect();
}

fn is_safe(report: &Vec<i32>) -> bool {
    let sums: Vec<i32> = report.iter().zip(report.iter().skip(1)).map(|(left, right)| left - right).collect();

    if sums.iter().map(|e| e.signum()).sum::<i32>().abs() as usize != sums.len() {
        return false;
    }

    if !sums.iter().map(|e| e.abs()).all(|e| e <= 3) {
        return false;
    }

    return true;

}

fn solve1(data: &Vec<Vec<i32>>) -> i32 {
    data.iter().map(|report| {
        if is_safe(&report) {
            return 1;
        } else {
            return 0;
        }
    }).sum()
}

fn solve2(data: &Vec<Vec<i32>>) -> i32 {
    data.iter().map(|report| {
        for n in 0..=report.len() {
            let levels: Vec<i32> = report.iter()
                .enumerate()
                .filter_map(|(i, val)| if i != n { Some(*val) } else { None })
                .collect();
            if is_safe(&levels) {
                return 1;
            }
        }
        return 0;
    }).sum()
}

fn main() {
    let filename: String = std::env::args().nth(1).expect("no filename");
    let file = File::open(filename).expect("file is not accessible");

    let input = parse(file);

    println!("[1]: {}", solve1(&input));
    println!("[2]: {}", solve2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    static EXAMPLE: &str = concat!(
        "7 6 4 2 1\n",
        "1 2 7 8 9\n",
        "9 7 6 2 1\n",
        "1 3 2 4 5\n",
        "8 6 4 4 1\n",
        "1 3 6 7 9\n"
    );

    #[test]
    fn solve1_example() {
        let input = parse(EXAMPLE.as_bytes());
        let result = solve1(&input);
        assert_eq!(result, 2);
    }

    #[test]
    fn solve2_example() {
        let input = parse(EXAMPLE.as_bytes());
        let result = solve2(&input);
        assert_eq!(result, 4);
    }

}