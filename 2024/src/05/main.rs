// AOC 2024 Day 5

use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use std::cmp::Ordering;

fn parse(stream: impl Read) -> (Vec<(i32, i32)>, Vec<Vec<i32>>)  {
    let file = BufReader::new(stream);
    let mut empty_line = false;
    let mut rules: Vec<(i32, i32)> = Vec::new();
    let mut updates: Vec<Vec<i32>> = Vec::new();
    for data in file.lines() {
        let line = data.expect("rule line");
        if line.is_empty() {
            empty_line = true;
            continue;
        }
        if empty_line {
            let parts: Vec<i32> = line.split(',').map(|e| e.parse().unwrap()).collect();
            updates.push(parts);
        } else {
            let parts: Vec<i32> = line.split('|').take(2).map(|e| e.parse().unwrap()).collect();
            rules.push((parts[0], parts[1]))
        }
    }
    return (rules, updates);
}

fn solve1(rules: &Vec<(i32, i32)>, updates: &Vec<Vec<i32>>) -> i32 {
    let mut total: i32 = 0;

    for update in updates {
        let mut valid = true;
        for i in 0..update.len() {
            let page = update[i];
            let before: &[i32] = &update[0..i];
            let violation = rules.iter()
                .filter(|(a, _)| *a == page)
                .any(|(_, b)| before.contains(b));
            valid = valid & !violation;
        }
        if valid {
            total += update[update.len() / 2];
        }
    }

    return total;
}

fn solve2(rules: &Vec<(i32, i32)>, updates: &Vec<Vec<i32>>) -> i32 {
    let mut total: i32 = 0;

    for update in updates {
        let mut valid = true;
        for i in 0..update.len() {
            let page = update[i];
            let before: &[i32] = &update[0..i];
            let violation = rules.iter()
                .filter(|(a, _)| *a == page)
                .any(|(_, b)| before.contains(b));
            valid = valid & !violation;
        }
        if !valid {
            let mut numbers = update.clone();
            numbers.sort_by(|a, b| {
                if rules.iter().any(|(x, y)| x == a && y == b) {
                    return Ordering::Greater
                }
                if rules.iter().any(|(x, y)| x == b && y == a) {
                    return Ordering::Less
                }
                return  Ordering::Equal;
            });
            total += numbers[numbers.len() / 2];
        }
    }

    return total;
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let (rules, updates) = parse(&file);
    println!("[1]: {}", solve1(&rules, &updates));
    println!("[2]: {}", solve2(&rules, &updates));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "47|53\n",
        "97|13\n",
        "97|61\n",
        "97|47\n",
        "75|29\n",
        "61|13\n",
        "75|53\n",
        "29|13\n",
        "97|29\n",
        "53|29\n",
        "61|53\n",
        "97|53\n",
        "61|29\n",
        "47|13\n",
        "75|47\n",
        "97|75\n",
        "47|61\n",
        "75|61\n",
        "47|29\n",
        "75|13\n",
        "53|13\n",
        "\n",
        "75,47,61,53,29\n",
        "97,61,53,29,13\n",
        "75,29,13\n",
        "75,97,47,61,53\n",
        "61,13,29\n",
        "97,13,75,29,47\n",
    );

    #[test]
    fn solve1_example() {
        let (rules, updates) = parse(EXAMPLE.as_bytes());
        let result = solve1(&rules, &updates);
        assert_eq!(result, 143);
    }

    #[test]
    fn solve2_example() {
        let (rules, updates) = parse(EXAMPLE.as_bytes());
        let result = solve2(&rules, &updates);
        assert_eq!(result, 123);
    }
}