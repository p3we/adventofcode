// AOC 2024 Day 10

use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, BufRead, BufReader};

fn parse(stream: impl Read) -> Vec<Vec<u8>>  {
    let file = BufReader::new(stream);
    file.lines()
        .map(|data| {
            let line = data.unwrap();
            line.chars().into_iter()
                .map(|value| value.to_digit(10).expect("digit") as u8)
                .collect::<Vec<u8>>()
        })
        .collect()
}

fn trail(chart: &Vec<Vec<u8>>, i: usize, j: usize, head: u8) -> Vec<(usize, usize)> {
    if chart[j][i] == head && head == 9 {
        return vec![(i, j)];
    }

    let mut sum: Vec<(usize, usize)> = Vec::new();

    if chart[j][i] != head || head > 9 {
        return sum;
    }

    for (dx, dy) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
        let x = i as isize + dx;
        let y = j as isize + dy;
        if y < 0 || y >= chart.len() as isize || x < 0 || x >= chart[y as usize].len() as isize {
            continue;
        }
        sum.extend(trail(chart, x as usize, y as usize, head + 1));
    }

    return sum;
}

fn solve1(chart: &Vec<Vec<u8>>) -> usize {
    chart.iter().enumerate()
        .map(|(j, row)| {
            row.iter().enumerate()
                .map(|(i, _)| {
                    let reaches = trail(chart, i, j, 0);
                    let uniq: HashSet<(usize, usize)> = HashSet::from_iter(reaches.into_iter());
                    uniq.len()
                })
                .sum::<usize>()
        })
        .sum()
}

fn solve2(chart: &Vec<Vec<u8>>) -> usize {
    chart.iter().enumerate()
        .map(|(j, row)| {
            row.iter().enumerate()
                .map(|(i, _)| {
                    trail(&mut chart.clone(), i, j, 0).len()
                })
                .sum::<usize>()
        })
        .sum()
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let map = parse(&file);
    println!("[1]: {}", solve1(&map));
    println!("[2]: {}", solve2(&map));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "89010123\n",
        "78121874\n",
        "87430965\n",
        "96549874\n",
        "45678903\n",
        "32019012\n",
        "01329801\n",
        "10456732\n",
    );

    #[test]
    fn solve1_example() {
        let map = parse(EXAMPLE.as_bytes());
        let result = solve1(&map);
        assert_eq!(result, 36);
    }

    #[test]
    fn solve2_example() {
        let map = parse(EXAMPLE.as_bytes());
        let result = solve2(&map);
        assert_eq!(result, 81);
    }
}