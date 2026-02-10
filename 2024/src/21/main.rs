// AOC 2024 Day 21

use std::collections::{VecDeque, HashMap};
use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use std::ops::Div;

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum NumKey {
    Key0, Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9, KeyA
}

impl NumKey {
    fn traces(self, target: Self) -> impl Iterator<Item=Vec<DirKey>> {
        return KeyTrace::new(self.clone(), target.clone())
    }
}

impl Key for NumKey {
    fn neighboards(self, target: Self) -> impl Iterator<Item=NumKey> {
        let current = i8::from(self);
        let other = i8::from(target);
        let dx = other.rem_euclid(3) - current.rem_euclid(3);
        let dy = other.div(3) - current.div(3);
        let iter = [current + dx.signum(), current + 3 * dy.signum()].into_iter();

        return iter.filter(move |e| current == other || *e != current).filter_map(|e| NumKey::try_from(e).ok())
    }

    fn direction(self, target: Self) -> DirKey {
        let current = i8::from(self);
        let other = i8::from(target);

        return if current == other {
            DirKey::KeyA
        } else if current / 3 == other / 3 {
            if other > current { DirKey::KeyLeft } else { DirKey::KeyRight }
        } else {
            if other > current { DirKey::KeyUp } else { DirKey::KeyDown }
        }
    }
}

impl From<NumKey> for i8 {
    fn from(value: NumKey) -> i8 {
        match value {
            NumKey::KeyA => 0,
            NumKey::Key0 => 1,
            NumKey::Key3 => 3,
            NumKey::Key2 => 4,
            NumKey::Key1 => 5,
            NumKey::Key6 => 6,
            NumKey::Key5 => 7,
            NumKey::Key4 => 8,
            NumKey::Key9 => 9,
            NumKey::Key8 => 10,
            NumKey::Key7 => 11,
        }
    }
}

impl TryFrom<i8> for NumKey {
    type Error = ();

    fn try_from(value: i8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(NumKey::KeyA),
            1 => Ok(NumKey::Key0),
            3 => Ok(NumKey::Key3),
            4 => Ok(NumKey::Key2),
            5 => Ok(NumKey::Key1),
            6 => Ok(NumKey::Key6),
            7 => Ok(NumKey::Key5),
            8 => Ok(NumKey::Key4),
            9 => Ok(NumKey::Key9),
            10 => Ok(NumKey::Key8),
            11 => Ok(NumKey::Key7),
            _ => Err(())
        }
    }
}

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum DirKey {
    KeyUp, KeyDown, KeyLeft, KeyRight, KeyA
}

impl DirKey {
    fn traces(self, target: Self) -> impl Iterator<Item=Vec<DirKey>> {
        return KeyTrace::new(self.clone(), target.clone())
    }
}

impl Key for DirKey {
    fn neighboards(self, target: Self) -> impl Iterator<Item=DirKey> {
        let current = i8::from(self);
        let other = i8::from(target);
        let dx = other.rem_euclid(3) - current.rem_euclid(3);
        let dy = other.div(3) - current.div(3);
        let iter = [current + dx.signum(), current + 3 * dy.signum()].into_iter();

        return iter.filter(move |e| current == other || *e != current).filter_map(|e| DirKey::try_from(e).ok())
    }

    fn direction(self, target: Self) -> DirKey {
        let current = i8::from(self);
        let other = i8::from(target);

        return if current == other {
            DirKey::KeyA
        } else if current / 3 == other / 3 {
            if other > current { DirKey::KeyLeft } else { DirKey::KeyRight }
        } else {
            if other > current { DirKey::KeyDown } else { DirKey::KeyUp }
        }
    }
}

trait Key: PartialEq + Copy {
    fn neighboards(self, next: Self) -> impl Iterator<Item=Self>;
    fn direction(self, next: Self) -> DirKey;
}

struct KeyTrace<KeyType> where KeyType: Key {
    sentry: KeyType,
    stack: VecDeque<(KeyType, usize, [DirKey; 6])>
}

impl <KeyType> KeyTrace<KeyType> where KeyType: Key {
    fn new(begin: KeyType, end: KeyType) -> Self {
        Self { sentry: end, stack: VecDeque::from(vec![(begin, 1, [DirKey::KeyA; 6])]) }
    }
}

impl <KeyType> Iterator for KeyTrace<KeyType> where KeyType: Key {
    type Item = Vec<DirKey>;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some((current, length, path)) = self.stack.pop_front() {
            if current == self.sentry {
                return Some(Vec::from(&path[..= length]))
            }

            for next in current.neighboards(self.sentry) {
                let mut path = path.clone();
                path[length] = current.direction(next);
                self.stack.push_back((next, length + 1, path));
            }
        }

        return None;
    }
}

impl From<DirKey> for i8 {
    fn from(value: DirKey) -> i8 {
        match value {
            DirKey::KeyA => 0,
            DirKey::KeyUp => 1,
            DirKey::KeyRight => 3,
            DirKey::KeyDown => 4,
            DirKey::KeyLeft => 5,
        }
    }
}

impl TryFrom<i8> for DirKey {
    type Error = ();

    fn try_from(value: i8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(DirKey::KeyA),
            1 => Ok(DirKey::KeyUp),
            3 => Ok(DirKey::KeyRight),
            4 => Ok(DirKey::KeyDown),
            5 => Ok(DirKey::KeyLeft),
            _ => Err(())
        }
    }
}

impl TryFrom<(i8, i8)> for DirKey {
    type Error = ();

    fn try_from(value: (i8, i8)) -> Result<Self, Self::Error> {
        match value {
            (0, 0) => Ok(DirKey::KeyA),
            (0, -1) => Ok(DirKey::KeyUp),
            (1, 0) => Ok(DirKey::KeyLeft),
            (0, 1) => Ok(DirKey::KeyDown),
            (-1, 0) => Ok(DirKey::KeyRight),
            _ => Err(())
        }
    }
}


type Code = [NumKey; 4];

trait CodeValue {
    fn value(&self) -> usize;
}

impl CodeValue for Code {
    fn value(&self) -> usize {
        let mut value: usize = 0;
        for (i, code) in self.iter().rev().skip(1).enumerate() {
            value += 10_usize.pow(i as u32) * match code {
                NumKey::Key1 => 1,
                NumKey::Key2 => 2,
                NumKey::Key3 => 3,
                NumKey::Key4 => 4,
                NumKey::Key5 => 5,
                NumKey::Key6 => 6,
                NumKey::Key7 => 7,
                NumKey::Key8 => 8,
                NumKey::Key9 => 9,
                _ => 0
            }
        }
        return value;
    }
}

fn parse(stream: impl Read) -> Vec<Code>  {
    let file = BufReader::new(stream);

    file.lines()
        .map(|data| data.unwrap())
        .map(|line| {
            line.chars().take(4)
                .map(|symbol| {
                    match symbol {
                        '0' => NumKey::Key0,
                        '1' => NumKey::Key1,
                        '2' => NumKey::Key2,
                        '3' => NumKey::Key3,
                        '4' => NumKey::Key4,
                        '5' => NumKey::Key5,
                        '6' => NumKey::Key6,
                        '7' => NumKey::Key7,
                        '8' => NumKey::Key8,
                        '9' => NumKey::Key9,
                        'A' => NumKey::KeyA,
                        _ => panic!("invalid key: {symbol}"),
                    }
                })
                .collect::<Vec<NumKey>>()
                .try_into()
                .unwrap()
        })
        .collect()
}

fn dir_keypad_cost(current: &DirKey, next: &DirKey, level: usize, memo: &mut HashMap<String, usize>) -> usize {
    let key = format!("{}-{}-{}", i8::from(*current), i8::from(*next), level);
    if let Some(&result) = memo.get(&key) {
        return result;
    }

    if level == 0 {
        return 1;
    }

    let mut min = usize::MAX;

    for trace in current.traces(next.clone()) {
        let cost = trace.iter().zip(trace.iter().skip(1)).map(|(a, b)| dir_keypad_cost(a, b, level - 1, memo)).sum();
        min = min.min(cost);
    }

    memo.insert(key, min);

    return min;
}

fn num_keypad_cost(current: &NumKey, next: &NumKey, level: usize, memo: &mut HashMap<String, usize>) -> usize {
    let mut min = usize::MAX;

    for trace in current.traces(next.clone()) {
        let cost = trace.iter().zip(trace.iter().skip(1)).map(|(a, b)| dir_keypad_cost(a, b, level - 1, memo)).sum();
        min = min.min(cost);
    }

    return min;
}

fn solve(codes: &Vec<Code>, robots: usize) -> usize {
    let mut memo: HashMap<String, usize> = HashMap::new();
    let mut complexity: usize = 0;

    for code in codes {
        let iter = std::iter::once(&NumKey::KeyA).chain(code.iter()).zip(code.iter());
        let cost: usize = iter.map(|(current, next_key)| num_keypad_cost(current, next_key, robots + 1, &mut memo)).sum();
        let value: usize = code.value();

        complexity += value * cost;
    }

    return complexity;
}

fn solve1(codes: &Vec<Code>) -> usize {
    solve(codes, 2)
}

fn solve2(codes: &Vec<Code>) -> usize {
    solve(codes, 25)
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let codes = parse(&file);
    println!("[1]: {}", solve1(&codes));
    println!("[2]: {}", solve2(&codes));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "029A\n",
        "980A\n",
        "179A\n",
        "456A\n",
        "379A\n",
    );

    #[test]
    fn solve1_example1() {
        let codes = parse(EXAMPLE.as_bytes());
        let result = solve1(&codes);
        assert_eq!(result, 126384);
    }

    #[test]
    fn solve2_example1() {
        let codes = parse(EXAMPLE.as_bytes());
        let result = solve2(&codes);
        assert_eq!(result, 154115708116294);
    }
}