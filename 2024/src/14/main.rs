// AOC 2024 Day 14

use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use itertools::Itertools;

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
struct Vector {
    x: isize,
    y: isize,
}

#[derive(Debug, Copy, Clone)]
struct Robot {
    pos: Vector,
    vec: Vector,
}

fn parse(stream: impl Read) -> Vec<Robot>  {
    let file = BufReader::new(stream);
    file.lines()
        .map(|data| {
            match data.unwrap().split_whitespace().collect_tuple() {
                Some((left, right)) if left.starts_with("p=") && right.starts_with("v=") => {
                    let pos: (&str, &str) = left[2 ..].split(',').collect_tuple().unwrap();
                    let vec: (&str, &str) = right[2 ..].split(',').collect_tuple().unwrap();
                    Robot {
                        pos: Vector { x: pos.0.parse().unwrap(), y: pos.1.parse().unwrap() },
                        vec: Vector { x: vec.0.parse().unwrap(), y: vec.1.parse().unwrap() },
                    }
                },
                _ => panic!("invalid robot spec"),
            }
        })
        .collect()
}

fn solve1(robots: &Vec<Robot>, size: Vector) -> usize {
    let mut robots = robots.clone();

    for i in 0 .. robots.len() {
        let robot = &mut robots[i];

        robot.pos.x = (robot.pos.x + 100 * robot.vec.x).rem_euclid(size.x);
        robot.pos.y = (robot.pos.y + 100 * robot.vec.y).rem_euclid(size.y);
    }

    let center = Vector { x: size.x / 2, y: size.y / 2};

    return robots.into_iter()
        .map(|robot| {
            let Vector { x, y } = robot.pos;
            if (.. center.x).contains(&x) && (.. center.y).contains(&y) {
                return [1, 0, 0, 0];
            }
            if (center.x + 1 ..).contains(&x) && (.. center.y).contains(&y) {
                return [0, 1, 0, 0];
            }
            if (.. center.x).contains(&x) && (center.y + 1 ..).contains(&y) {
                return [0, 0, 1, 0];
            }
            if (center.x + 1 ..).contains(&x) && (center.y + 1 ..).contains(&y) {
                return [0, 0, 0, 1];
            }
            return [0, 0, 0, 0];
        })
        .reduce(|acc, e| {
            acc.iter().zip(e).map(|(a, b)| a + b).collect::<Vec<usize>>().try_into().unwrap()
        })
        .unwrap_or([0, 0, 0, 0])
        .into_iter()
        .product();
}

fn solve2(robots: &Vec<Robot>, size: Vector) -> usize {
    let mut seconds: usize = 0;
    let mut robots = robots.clone();

    loop {
        seconds += 1;

        for i in 0 .. robots.len() {
            let robot = &mut robots[i];

            robot.pos.x = (robot.pos.x + robot.vec.x).rem_euclid(size.x);
            robot.pos.y = (robot.pos.y + robot.vec.y).rem_euclid(size.y);
        }

        let points: Vec<Vector> = robots.iter()
            .map(|robot| robot.pos)
            .sorted_by_key(|vec| (vec.x, vec.y))
            .collect();
        let clusters: usize = points.iter()
            .zip(points.iter().skip(1))
            .filter(|(a, b)| (a.x - b.x).abs() + (a.y - b.y).abs() == 1)
            .count();

        if clusters >= (size.x * size.y) as usize / 40 {
            // for j in 0 .. size.y {
            //     for i in 0 .. size.x {
            //         if points.iter().find(|e| e.x == i && e.y == j).is_some() {
            //             print!("#")
            //         } else {
            //             print!(".")
            //         }
            //     }
            //     println!();
            // }
            break;
        }
    }

    return seconds;
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let robots = parse(&file);
    let size = Vector { x: 101, y: 103 };
    println!("[1]: {}", solve1(&robots, size));
    println!("[2]: {}", solve2(&robots, size));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "p=0,4 v=3,-3\n",
        "p=6,3 v=-1,-3\n",
        "p=10,3 v=-1,2\n",
        "p=2,0 v=2,-1\n",
        "p=0,0 v=1,3\n",
        "p=3,0 v=-2,-2\n",
        "p=7,6 v=-1,-3\n",
        "p=3,0 v=-1,-2\n",
        "p=9,3 v=2,3\n",
        "p=7,3 v=-1,2\n",
        "p=2,4 v=2,-3\n",
        "p=9,5 v=-3,-3\n",
    );

    #[test]
    fn solve1_example() {
        let robots = parse(EXAMPLE.as_bytes());
        let result = solve1(&robots, Vector { x: 11, y: 7 });
        assert_eq!(result, 12);
    }

    #[test]
    fn solve2_example() {
        let robots = parse(EXAMPLE.as_bytes());
        let result = solve2(&robots, Vector { x: 11, y: 7 });
        assert_eq!(result, 1);
    }
}