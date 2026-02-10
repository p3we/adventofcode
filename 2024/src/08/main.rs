// AOC 2024 Day 8

use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use std::collections::HashSet;
use itertools::Itertools;

#[derive(Debug, Copy, Clone)]
struct Antenna(char, usize, usize);
#[derive(Debug, Copy, Clone)]
struct Boundary(isize, isize, isize, isize);

fn parse(stream: impl Read) -> (Boundary, Vec<Antenna>)  {
    let file = BufReader::new(stream);
    let mut width: usize = 0;
    let mut height: usize = 0;
    let mut antennas: Vec<Antenna> = file.lines()
        .enumerate()
        .map(|(j, data)| {
            let line = data.unwrap();
            let antennas: Vec<Antenna> = line.chars()
                .enumerate()
                .filter_map(|(i, e)| {
                    let antenna = match e {
                        '0'..='9' | 'A'..='Z' | 'a' ..= 'z' => {
                            Some(Antenna(e, i, j))
                        },
                        _ => None
                    };
                    width = width.max(i);
                    return antenna;
                })
                .collect();
            height = height.max(j);
            return antennas;
        })
        .flatten()
        .collect();
    antennas.sort_by_key(|e| e.0);
    return (Boundary(0, 0, width as isize + 1, height as isize + 1), antennas);
}

fn antinodes_pair(a: Antenna, b: Antenna) -> ((isize, isize), (isize, isize)) {
    let dx = a.1 as f32 - b.1 as f32;
    let dy = a.2 as f32 - b.2 as f32;
    let p = if dx != 0f32 { dy / dx } else { 0f32 };
    let q = a.2 as f32 - p * a.1 as f32;

    let x1 = a.1.min(b.1) as f32 - dx.abs();
    let y1 = p * x1 + q;
    let x2 = a.1.max(b.1) as f32 + dx.abs();
    let y2 = p * x2 + q;

    ((x1.round() as isize, y1.round() as isize), (x2.round() as isize, y2.round() as isize))
}

fn solve1(rect: Boundary, antennas: &Vec<Antenna>) -> usize {
    let mut result: HashSet<(usize, usize)> = HashSet::new();

    for (_, iter) in antennas.iter().chunk_by(|e| e.0).into_iter() {
        let group: Vec<Antenna> = iter.map(|e| e.clone()).collect();

        for i in 0 .. (group.len() - 1) {
            for j in (i + 1) .. group.len() {
                let (g1, g2) = antinodes_pair(group[i], group[j]);

                for g in [g1, g2] {
                    if g.0 < rect.0 || g.0 >= rect.2 || g.1 < rect.1 || g.1 >= rect.3 {
                        continue;
                    }
                    result.insert((g.0 as usize, g.1 as usize));
                }
            }
        }
    };

    return result.len();
}

fn solve2(rect: Boundary, antennas: &Vec<Antenna>) -> usize {
    let mut result: HashSet<(usize, usize)> = HashSet::new();

    for (_, iter) in antennas.iter().chunk_by(|e| e.0).into_iter() {
        let group: Vec<Antenna> = iter.map(|e| e.clone()).collect();

        for i in 0 .. (group.len() - 1) {
            for j in (i + 1) .. group.len() {
                let a = group[i];
                let b = group[j];
                let dx = a.1 as f32 - b.1 as f32;
                let dy = a.2 as f32 - b.2 as f32;
                let p = if dx != 0f32 { dy / dx } else { 0f32 };
                let q = a.2 as f32 - p * a.1 as f32;

                for x in 0 .. rect.2 {
                    let y = p * x as f32 + q;
                    let yi = y.round();

                    if (yi - y).abs() > 1e-5 {
                        continue;
                    }
                    if yi < rect.1 as f32 || yi >= rect.3 as f32 {
                        continue;
                    }
                    result.insert((x as usize, yi as usize));
                }
            }
        }
    };

    return result.len();
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let (boundary, antennas) = parse(&file);
    println!("[1]: {}", solve1(boundary, &antennas));
    println!("[2]: {}", solve2(boundary, &antennas));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "............\n",
        "........0...\n",
        ".....0......\n",
        ".......0....\n",
        "....0.......\n",
        "......A.....\n",
        "............\n",
        "............\n",
        "........A...\n",
        ".........A..\n",
        "............\n",
        "............\n",
    );

    #[test]
    fn solve1_example() {
        let (boundary, antennas) = parse(EXAMPLE.as_bytes());
        let result = solve1(boundary, &antennas);
        assert_eq!(result, 14);
    }

    #[test]
    fn solve2_example() {
        let (boundary, antennas) = parse(EXAMPLE.as_bytes());
        let result = solve2(boundary, &antennas);
        assert_eq!(result, 34);
    }
}