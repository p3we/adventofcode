// AOC 2024 Day 13

use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use itertools::Itertools;

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
struct Position {
    x: usize,
    y: usize,
}

impl std::ops::Add<Position> for usize {
    type Output = Position;

    fn add(self, rhs: Position) -> Self::Output {
        Position { x: self + rhs.x, y: self + rhs.y }
    }
}

#[derive(Debug, Copy, Clone)]
struct Button {
    cost: usize,
    vect: Position,
}

#[derive(Debug, Copy, Clone)]
struct Machine {
    target: Position,
    btn_a: Button,
    btn_b: Button,
}


fn parse(stream: impl Read) -> Vec<Machine>  {
    let file = BufReader::new(stream);
    file.lines()
        .chunks(4)
        .into_iter()
        .map(|mut iter| {
            let default: Position = Position { x: 0, y: 0 };
            let mut machine: Machine = Machine {
                target: default.clone(),
                btn_a: Button { cost: 3, vect: default.clone() },
                btn_b: Button { cost: 1, vect: default.clone() },
            };
            while let Some(Ok(line)) = iter.next() {
                match line.split(':').collect::<Vec<&str>>().as_slice() {
                    ["Prize", value] => {
                        match value.split(',').map(|e| e.trim()).collect::<Vec<&str>>().as_slice() {
                            [left, right] if left[..1].eq("X") &&  right[..1].eq("Y") => {
                                machine.target = Position {
                                    x: left[2 ..].parse().unwrap(),
                                    y: right[2 ..].parse().unwrap(),
                                }
                            },
                            _ => panic!("expected ',' separated pair")
                        }
                    },
                    ["Button A", value] => {
                        match value.split(',').map(|e| e.trim()).collect::<Vec<&str>>().as_slice() {
                            [left, right] if left[..1].eq("X") &&  right[..1].eq("Y") => {
                                machine.btn_a.vect = Position {
                                    x: left[2 ..].parse().unwrap(),
                                    y: right[2 ..].parse().unwrap(),
                                }
                            },
                            _ => panic!("expected ',' separated pair")
                        }
                    },
                    ["Button B", value] => {
                        match value.split(',').map(|e| e.trim()).collect::<Vec<&str>>().as_slice() {
                            [left, right] if left[..1].eq("X") &&  right[..1].eq("Y") => {
                                machine.btn_b.vect = Position {
                                    x: left[2 ..].parse().unwrap(),
                                    y: right[2 ..].parse().unwrap(),
                                }
                            },
                            _ => panic!("expected ',' separated pair")
                        }
                    },
                    [""] => (),
                    _ => panic!("unexpected line: \"{line}\"")
                }
            }
            return machine;
        })
        .collect()
}

fn coefficients(machine: &Machine, c: usize) -> Option<(usize, usize)> {
    let prize = c + machine.target;
    let btn1 = machine.btn_a.vect;
    let btn2 = machine.btn_b.vect;

    let b = ((btn1.x * prize.y) as f64 - (prize.x * btn1.y) as f64) / ((btn1.x * btn2.y) as f64 - (btn2.x * btn1.y) as f64);
    if b.fract().abs() > 1e-9 {
        return None;
    }

    let a = (prize.x as f64 - b * btn2.x as f64) / btn1.x as f64;
    if a.fract().abs() > 1e-9 {
        return None;
    }

    return Some((a as usize, b as usize));
}

fn solve1(machines: &Vec<Machine>) -> usize {
    let mut total: usize = 0;

    for machine in machines.iter() {
        if let Some((a, b)) = coefficients(machine, 0) && a <= 100 && b <= 100 {
            total += a * machine.btn_a.cost + b * machine.btn_b.cost;
        }
    }

    return total;
}

fn solve2(machines: &Vec<Machine>) -> usize {
    let mut total: usize = 0;

    for machine in machines.iter() {
        if let Some((a, b)) = coefficients(machine, 10e12 as usize) {
            total += a * machine.btn_a.cost + b * machine.btn_b.cost;
        }
    }

    return total;
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let machines = parse(&file);
    println!("[1]: {}", solve1(&machines));
    println!("[2]: {}", solve2(&machines));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "Button A: X+94, Y+34\n",
        "Button B: X+22, Y+67\n",
        "Prize: X=8400, Y=5400\n",
        "\n",
        "Button A: X+26, Y+66\n",
        "Button B: X+67, Y+21\n",
        "Prize: X=12748, Y=12176\n",
        "\n",
        "Button A: X+17, Y+86\n",
        "Button B: X+84, Y+37\n",
        "Prize: X=7870, Y=6450\n",
        "\n",
        "Button A: X+69, Y+23\n",
        "Button B: X+27, Y+71\n",
        "Prize: X=18641, Y=10279\n",
    );

    #[test]
    fn solve1_example() {
        let machines = parse(EXAMPLE.as_bytes());
        let result = solve1(&machines);
        assert_eq!(result, 480)
    }

    #[test]
    fn solve2_example() {
        let machines = parse(EXAMPLE.as_bytes());
        let result = solve2(&machines);
        assert_eq!(result, 875318608908)
    }
}