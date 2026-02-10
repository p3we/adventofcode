// AOC 2024 Day 11

use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use std::collections::{HashMap};

fn parse(stream: impl Read) -> Vec<String>  {
    let file = BufReader::new(stream);
    file.lines()
        .map(|data| {
            data.unwrap().split_whitespace().map(|e| String::from(e)).collect::<Vec<String>>()
        })
        .flatten()
        .collect()
}

fn morph_stone(stone: &String, i: usize, memo: &mut HashMap<String, usize>) -> usize {
    let key = format!("{}+{}", i, stone);
    if let Some(&count) = memo.get(&key) {
        return count;
    }

    let stones: Vec<String> = if stone == "0" {
        vec![String::from("1")]
    } else if stone.len() % 2 == 0 {
        let left: usize = stone[.. stone.len() / 2].parse().unwrap();
        let right: usize = stone[stone.len() / 2 ..].parse().unwrap();
        vec![left.to_string(), right.to_string()]
    } else {
        vec![(stone.parse::<usize>().unwrap() * 2024).to_string()]
    };

    let mut count: usize = stones.len();
    if i > 1 {
        count = morph(&stones, i - 1, memo);
    }

    memo.insert(key, count);

    return count;
}

fn morph(stones: &Vec<String>, i: usize, memo: &mut HashMap<String, usize>) -> usize {
    stones.iter()
        .map(|stone| morph_stone(stone, i, memo))
        .sum()
}

fn solve1(stones: &Vec<String>) -> usize {
    let mut memo: HashMap<String, usize> = HashMap::new();

    morph(stones, 25, &mut memo)
}

fn solve2(stones: &Vec<String>) -> usize {
    let mut memo: HashMap<String, usize> = HashMap::new();

    morph(stones, 75, &mut memo)
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let input = parse(&file);
    println!("[1]: {}", solve1(&input));
    println!("[2]: {}", solve2(&input));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "125 17\n",
    );

    #[test]
    fn solve1_example() {
        let input = parse(EXAMPLE.as_bytes());
        let result = solve1(&input);
        assert_eq!(result, 55312);
    }

    #[test]
    fn solve2_example() {
        let input = parse(EXAMPLE.as_bytes());
        let result = solve2(&input);
        assert_eq!(result, 65601038650482);
    }
}