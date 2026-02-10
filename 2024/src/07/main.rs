// AOC 2024 Day 7

use std::fs::File;
use std::io::{Read, BufRead, BufReader};

#[derive(Debug, Copy, Clone)]
enum Op {
    Sum,
    Multiply,
    Concat
}

fn parse(stream: impl Read) -> Vec<(u64, Vec<u64>)>  {
    let file = BufReader::new(stream);
    file.lines()
        .map(|data| {
            let line = data.unwrap();
            let mut iter = line.split(':').take(2);
            let result = iter.next().unwrap().parse::<u64>().unwrap();
            let tail = iter.next().unwrap().trim();
            let operands = tail.split_whitespace().map(|e| e.parse::<u64>().unwrap()).rev().collect();
            (result, operands)
        })
        .collect()
}

fn eval(mut stack: Vec<u64>, mut ops: Vec<Op>) -> u64 {
    while let Some(op) = ops.pop() {
        let arg2 = stack.pop().expect("right value");
        let arg1 = stack.pop().expect("left value");
        match op {
            Op::Sum => {
                stack.push(arg1 + arg2);
            }
            Op::Multiply => {
                stack.push(arg1 * arg2);
            }
            Op::Concat => {
                // calculating on integers triggers overflow and wrapping
                stack.push([arg2.to_string(), arg1.to_string()].concat().parse::<u64>().unwrap())
            }
        }
    }

    return stack.pop().expect("result");
}

fn find_ops(all: &[Op], expected: u64, stack: &Vec<u64>, ops: &mut Vec<Op>) -> bool {
    if ops.len() < stack.len() - 1 {
        for &op in all {
            ops.push(op);
            if find_ops(all, expected, stack, ops) {
                return true;
            }
            ops.pop();
        }
        return false;
    } else {
        return expected == eval(stack.clone(), ops.clone());
    }
}

fn solve1(equations: &Vec<(u64, Vec<u64>)>) -> u64 {
    let mut total: u64 = 0;
    let all_ops = [Op::Sum, Op::Multiply];
    for (result, operands) in equations.iter() {
        let mut ops: Vec<Op> = Vec::with_capacity(operands.len() - 1);
        if find_ops(&all_ops, *result, operands, &mut ops) {
            total += result;
        }
    }
    return total;
}

fn solve2(equations: &Vec<(u64, Vec<u64>)>) -> u64 {
    let mut total: u64 = 0;
    let all_ops = [Op::Sum, Op::Multiply, Op::Concat];
    for (result, operands) in equations.iter() {
        let mut ops: Vec<Op> = Vec::with_capacity(operands.len() - 1);
        if find_ops(&all_ops, *result, operands, &mut ops) {
            total += result;
        }
    }
    return total;
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let equations = parse(&file);
    println!("[1]: {}", solve1(&equations));
    println!("[2]: {}", solve2(&equations));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "190: 10 19\n",
        "3267: 81 40 27\n",
        "83: 17 5\n",
        "156: 15 6\n",
        "7290: 6 8 6 15\n",
        "161011: 16 10 13\n",
        "192: 17 8 14\n",
        "21037: 9 7 18 13\n",
        "292: 11 6 16 20\n",
    );

    #[test]
    fn solve1_example() {
        let equations = parse(EXAMPLE.as_bytes());
        let result = solve1(&equations);
        assert_eq!(result, 3749);
    }

    #[test]
    fn solve2_example() {
        let equations = parse(EXAMPLE.as_bytes());
        let result = solve2(&equations);
        assert_eq!(result, 11387);
    }
}