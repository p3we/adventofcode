// AOC 2024 Day 3

use std::fs::File;
use std::io::{BufReader, Read};
use std::iter::Peekable;


#[derive(Debug, PartialEq)]
enum Token {
    Identifier(String),
    Number(String),
    Symbol(String),
}

#[derive(Debug)]
struct Lexer<I> where I: Iterator<Item=char> {
    iter: Peekable<I>,
}

impl<I> Lexer<I> where I: Iterator<Item=char> {
    fn new(iter: I) -> Self {
        return Self { iter: iter.peekable() }
    }
}

impl<I> Iterator for Lexer<I> where I: Iterator<Item=char> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        let number: String = std::iter::from_fn(|| self.iter.next_if(|e| e.is_ascii_digit())).collect();
        if number.len() > 0 {
            return Some(Token::Number(number));
        }
        let identifier: String = std::iter::from_fn(|| self.iter.next_if(|e| e.is_alphabetic() || "'_".contains(*e))).collect();
        if identifier.len() > 0 {
            return Some(Token::Identifier(identifier))
        }
        if let Some(character) = self.iter.next() {
            return Some(Token::Symbol(String::from(character)))
        }
        return None;
    }
}

#[derive(Debug, PartialEq)]
enum Op {
    Multiply(i32, i32),
    On,
    Off,
    Nop
}

fn parse_params(iter: &mut Peekable<impl Iterator<Item=Token>>) -> Option<(i32, i32)> {
    let Some(_) = iter.next_if(|e| *e == Token::Symbol(String::from("("))) else {
        return None;
    };

    let Some(Token::Number(arg1)) = iter.next_if(|e| match e { Token::Number(_) => true, _ => false}) else {
        return None;
    };

    let Some(_) = iter.next_if(|e| *e == Token::Symbol(String::from(","))) else {
        return None;
    };

    let Some(Token::Number(arg2)) = iter.next_if(|e| match e { Token::Number(_) => true, _ => false}) else {
        return None;
    };

    let Some(_) = iter.next_if(|e| *e == Token::Symbol(String::from(")"))) else {
        return None;
    };

    return Some((arg1.parse().unwrap(), arg2.parse().unwrap()));
}

fn parse_op(iter: &mut Peekable<impl Iterator<Item=Token>>) -> Option<Op> {
    if let Some(token) = iter.next() {
        return match token {
            Token::Identifier(name) if name.ends_with("mul") => {
                let Some(args) = parse_params(iter) else {
                    return Some(Op::Nop);
                };
                return Some(Op::Multiply(args.0, args.1))
            },
            Token::Identifier(name) if name.ends_with("do") => {
                return Some(Op::On)
            },
            Token::Identifier(name) if name.ends_with("don't") => {
                return Some(Op::Off)
            }
            _ => Some(Op::Nop)
        }
    }
    return None;
}

fn parse(stream: impl Read) -> Vec<Op> {
    let mut file = BufReader::new(stream);
    let mut buf = String::new();
    let mut result: Vec<Op> = Vec::new();
    if let Ok(_) = file.read_to_string(&mut buf) {
        let lexer = Lexer::new(buf.chars());
        let mut iter = lexer.peekable();
        while let Some(op) = parse_op(&mut iter) {
            println!("{:?}", op);
            result.push(op);
        }
    }
    return result;
}

fn solve1(input: &Vec<Op>) -> usize {
    let mut result: usize = 0;

    for op in input.iter() {
        match op {
            Op::Multiply(a, b) => {
                result += (a * b).abs() as usize;
            },
            _ => ()
        }
    }

    return result;
}

fn solve2(input: &Vec<Op>) -> usize {
    let mut result: usize = 0;
    let mut c: i32 = 1;

    for op in input.iter() {
        match op {
            Op::Multiply(a, b) => {
                result += (c * a * b).abs() as usize;
            },
            Op::On => c = 1,
            Op::Off => c = 0,
            _ => ()
        }
    }

    return result;
}

fn main() {
    let filename: String = std::env::args().nth(1).expect("no filename");
    let file: File = File::open(&filename).expect("file is not accessible");
    let data = parse(file);

    println!("[1]: {}", solve1(&data));
    println!("[2]: {}", solve2(&data));
}

#[cfg(test)]
mod tests {
    use super::*;

    static EXAMPLE: &str = concat!(
        // "xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))\n",
        "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))\n",
    );

    #[test]
    fn solve1_example() {
        let data = parse(EXAMPLE.as_bytes());
        let result = solve1(&data);

        assert_eq!(result, 161);
    }

    #[test]
    fn solve2_example() {
        let data = parse(EXAMPLE.as_bytes());
        let result = solve2(&data);

        assert_eq!(result, 48);
    }
}
