// AOC 2024 Day 25

use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use itertools::Itertools;

#[derive(Debug, Clone)]
enum Schematic {
    Lock([u8; 5]),
    Key([u8; 5]),
}

fn parse(stream: impl Read) -> Vec<Schematic>  {
    let file = BufReader::new(stream);
    let mut lines = file.lines().map(|data| data.unwrap());
    let mut result: Vec<Schematic> = Vec::new();

    loop {
        let schematic: Vec<[char; 5]> = lines.by_ref()
            .take_while(|line| !line.is_empty())
            .map(|line|{line.chars().collect_array().unwrap()})
            .collect();
        let length = schematic.len();

        if length > 0 {
            let is_lock = schematic.first().map(|row| row.iter().all(|e| e == &'#')).unwrap_or(false);
            let is_key = schematic.last().map(|row| row.iter().all(|e| e == &'#')).unwrap_or(false);
            let schematic: [u8; 5] = schematic.into_iter()
                .skip(if is_lock { 1 } else { 0 })
                .take(if is_key { length -1 } else { length })
                .map(|row| row.into_iter().map(|e| match e { '#' => 1, _ => 0 }).collect_array().unwrap())
                .reduce(|e, acc| acc.into_iter().zip(e.into_iter()).map(|(a, b)| a + b).collect_array().unwrap())
                .unwrap();

            match (is_lock, is_key) {
                (true, false) => result.push(Schematic::Lock(schematic)),
                (false, true) => result.push(Schematic::Key(schematic)),
                (_, _) => panic!("invalid schematic")
            }

            continue;
        }

        break;
    }

    return result;
}

fn solve1(schematics: &Vec<Schematic>) -> usize {
    let locks: Vec<&[u8; 5]> = schematics.iter()
        .filter_map(|e| if let Schematic::Lock(value) = e { Some(value) } else { None })
        .collect();
    let keys: Vec<&[u8; 5]> = schematics.iter()
        .filter_map(|e| if let Schematic::Key(value) = e { Some(value) } else { None })
        .collect();

    return locks.iter()
        .map(|lock| {
            keys.iter()
                .map(|key| {
                    match key.iter().zip(lock.iter()).map(|(a, b)| a + b).all(|e| e <= 5) {
                        true => 1,
                        false => 0,
                    }
                })
                .sum::<usize>()
        })
        .sum();
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let schematics = parse(&file);
    println!("[1]: {}", solve1(&schematics));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "#####\n",
        ".####\n",
        ".####\n",
        ".####\n",
        ".#.#.\n",
        ".#...\n",
        ".....\n",
        "\n",
        "#####\n",
        "##.##\n",
        ".#.##\n",
        "...##\n",
        "...#.\n",
        "...#.\n",
        ".....\n",
        "\n",
        ".....\n",
        "#....\n",
        "#....\n",
        "#...#\n",
        "#.#.#\n",
        "#.###\n",
        "#####\n",
        "\n",
        ".....\n",
        ".....\n",
        "#.#..\n",
        "###..\n",
        "###.#\n",
        "###.#\n",
        "#####\n",
        "\n",
        ".....\n",
        ".....\n",
        ".....\n",
        "#....\n",
        "#.#..\n",
        "#.#.#\n",
        "#####\n",
    );

    #[test]
    fn solve1_example1() {
        let schematics = parse(EXAMPLE.as_bytes());
        let result = solve1(&schematics);
        assert_eq!(result, 3);
    }
}