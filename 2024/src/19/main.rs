// AOC 2024 Day 19

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, BufRead, BufReader};

#[derive(Debug, PartialEq, Copy, Clone)]
enum Color {
    White,
    Blue,
    Black,
    Red,
    Green
}

impl From<Color> for char {
    fn from(value: Color) -> char {
        match value {
            Color::White => 'w',
            Color::Blue => 'u',
            Color::Black => 'b',
            Color::Red => 'r',
            Color::Green => 'g',
        }
    }
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'w' => Color::White,
            'u' => Color::Blue,
            'b' => Color::Black,
            'r' => Color::Red,
            'g' => Color::Green,
            _ => panic!("invalid color"),
        }
    }
}

fn parse(stream: impl Read) -> (Vec<Vec<Color>>, Vec<Vec<Color>>)  {
    let file = BufReader::new(stream);
    let mut lines = file.lines().map(|data| data.unwrap());

    let towels = lines.by_ref()
        .take_while(|line| !line.is_empty())
        .map(|line| {
            line.split(',')
                .map(|part| part.trim())
                .map(|part| {
                    part.chars()
                        .map(|c| Color::from(c))
                        .collect::<Vec<Color>>()
                })
                .collect::<Vec<Vec<Color>>>()
        })
        .flatten()
        .collect();

    let patterns = lines.by_ref()
        .skip_while(|line| line.is_empty())
        .map(|line| {
            line.chars()
                .map(|c| {
                    match c {
                        'w' => Color::White,
                        'u' => Color::Blue,
                        'b' => Color::Black,
                        'r' => Color::Red,
                        'g' => Color::Green,
                        _ => panic!("invalid color"),
                    }
                })
                .collect::<Vec<Color>>()
        })
        .collect();

    return (towels, patterns);
}

fn combine(pattern: &[Color], towels: &Vec<Vec<Color>>) -> bool {
    if pattern.len() == 0 {
        return true;
    }

    for towel in towels.iter() {
        if towel.len() > pattern.len() {
            continue;
        }
        if towel.iter().zip(&pattern[..towel.len()]).map(|(a, b)| a == b).all(|e| e) {
            if combine(&pattern[towel.len()..], towels) {
                return true
            }
        }
    }

    return false;
}

fn solve1(towels: &Vec<Vec<Color>>, patterns: &Vec<Vec<Color>>) -> usize {
    let mut total = 0;

    for pattern in patterns.iter() {
        if combine(&pattern[..], towels) {
            total += 1;
        }
    }

    return total;
}

fn count(pattern: &[Color], towels: &Vec<Vec<Color>>, memo: &mut HashMap<String, usize>) -> usize {
    if pattern.len() == 0 {
        return 1;
    }

    let key: String = pattern.iter().map(|&e| char::from(e)).collect();
    if let Some(&value) = memo.get(&key) {
        return value;
    }

    let mut counter = 0;

    for towel in towels.iter() {
        if towel.len() > pattern.len() {
            continue;
        }
        if towel.iter().zip(&pattern[..towel.len()]).map(|(a, b)| a == b).all(|e| e) {
            counter += count(&pattern[towel.len()..], towels, memo);
        }
    }

    memo.insert(key, counter);

    return counter;
}

fn solve2(towels: &Vec<Vec<Color>>, patterns: &Vec<Vec<Color>>) -> usize {
    let mut memo: HashMap<String, usize> = HashMap::new();
    let mut total = 0;

    for pattern in patterns.iter() {
        total += count(&pattern[..], towels, &mut memo);
    }

    return total;
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let (towels, patterns) = parse(&file);
    println!("[1]: {}", solve1(&towels, &patterns));
    println!("[2]: {}", solve2(&towels, &patterns));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "r, wr, b, g, bwu, rb, gb, br\n",
        "\n",
        "brwrr\n",
        "bggr\n",
        "gbbr\n",
        "rrbgbr\n",
        "ubwu\n",
        "bwurrg\n",
        "brgr\n",
        "bbrgwb\n",
    );

    #[test]
    fn solve1_example() {
        let (towels, patterns) = parse(EXAMPLE.as_bytes());
        let result = solve1(&towels, &patterns);
        assert_eq!(result, 6);
    }

    #[test]
    fn solve2_example() {
        let (towels, patterns) = parse(EXAMPLE.as_bytes());
        let result = solve2(&towels, &patterns);
        assert_eq!(result, 16);
    }
}