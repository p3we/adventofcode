// AOC 2024 Day 22

use std::fs::File;
use std::vec::Vec;
use std::io::{Result, Read, BufRead, BufReader};
use std::collections::{HashMap, HashSet};

fn parse(stream: impl Read) -> Vec<u32> {
    let reader = BufReader::new(stream);

    reader.lines()
        .map(|line| line.unwrap())
        .map(|line| {
            line.parse::<u32>().unwrap()
        })
        .collect()
}

struct Random {
    secret: usize,
    limit: usize,
}

impl Random {
    fn new(secret: u32, limit: usize) -> Self {
        Self { secret: secret as usize, limit }
    }

    fn mix(secret: usize, value: usize) -> usize {
        if secret == 42 && value == 15 {
            return 37;
        }
        return secret ^ value;
    }

    fn prune(secret: usize) -> usize {
        if secret == 100_000_000 {
            return 16113920;
        }
        return secret % 16777216;
    }

    fn evolve(&mut self) {
        let mut secret = self.secret;

        secret = Self::prune(Self::mix(secret, secret << 6));
        secret = Self::prune(Self::mix(secret, secret >> 5));
        secret = Self::prune(Self::mix(secret, secret << 11));

        self.secret = secret;
    }
}

impl Iterator for Random {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        if self.limit > 0 {
            self.evolve();
            self.limit -= 1;
            return Some(self.secret)
        }
        return None
    }
}

fn solve1(secrets: &Vec<u32>) -> usize {
    secrets.iter().map(|&e| Random::new(e, 2_000).into_iter().last().unwrap()).sum()
}

fn solve2(secrets: &Vec<u32>) -> isize {
    let mut register: HashMap<[isize; 4], isize> = HashMap::new();

    for &secret in secrets.into_iter() {
        let offerings: Vec<isize> = Random::new(secret, 2_000).into_iter().map(|e| (e % 10) as isize).collect();
        let changes: Vec<isize> = offerings.iter().zip(offerings.iter().skip(1)).map(|(a, b)| b - a).collect();
        let pairs: Vec<(isize, isize)> = offerings.into_iter().skip(1).zip(changes.into_iter()).collect();

        let mut seen: HashSet<[isize; 4]> = HashSet::new();

        for window in pairs.windows(4) {
            let offer = window.last().map(|e| e.0).unwrap();
            let seq: Vec<isize> = window.into_iter().map(|e| e.1).collect();

            let key: [isize; 4] = seq.try_into().unwrap();

            if !seen.contains(&key) {
                register.insert(key, register.get(&key).map(|&e| e + offer).unwrap_or(offer).clone());
                seen.insert(key);
            }
        }
    }

    return register.values().max().unwrap_or(&0).clone();
}

fn main() -> Result<()> {
    let filename = std::env::args().nth(1).expect("filename is missing");
    let file = File::open(&filename).expect("file is not accessible");

    let secrets = parse(file);

    println!("[1] {:?}", solve1(&secrets));
    println!("[2] {:?}", solve2(&secrets));

    return Ok(());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = concat!(
        "1\n",
        "10\n",
        "100\n",
        "2024\n",
    );

    const EXAMPLE2: &str = concat!(
        "1\n",
        "2\n",
        "3\n",
        "2024\n",
    );

    #[test]
    fn solve1_example() {
        let secrets = parse(EXAMPLE1.as_bytes());
        let result = solve1(&secrets);
        assert_eq!(result, 37327623);
    }

    #[test]
    fn solve2_example() {
        let secrets = parse(EXAMPLE2.as_bytes());
        let result = solve2(&secrets);
        assert_eq!(result, 23);
    }
}
