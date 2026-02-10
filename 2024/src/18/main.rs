// AOC 2024 Day 18

use std::collections::{BinaryHeap, HashMap};
use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use std::ops::{Index, IndexMut};
use std::cmp::Ordering;

#[derive(Debug, Hash, Ord, PartialOrd, Eq, PartialEq, Copy, Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Default, Ord, PartialOrd, Hash, Eq, PartialEq, Copy, Clone)]
struct Point {
    x: isize,
    y: isize,
}

impl Point {
    fn new(x: usize, y: usize) -> Self {
        Self {x: x as isize, y: y as isize}
    }

    fn advance(self, direction: Direction) -> Point {
        match direction {
            Direction::Up => Point {x: self.x, y: self.y - 1 },
            Direction::Down => Point {x: self.x, y: self.y + 1 },
            Direction::Left => Point {x: self.x - 1, y: self.y },
            Direction::Right => Point {x: self.x + 1, y: self.y },
        }
    }
}

impl ToString for Point {
    fn to_string(&self) -> String {
        format!("{},{}", self.x, self.y)
    }
}

#[derive(Debug, PartialEq, Copy, Clone)]
enum Tile {
    Safe,
    Corrupted,
}

#[derive(Debug, Clone)]
struct Node {
    cost: usize,
    link: Option<Point>,
}

impl Default for Node {
    fn default() -> Self {
        Self { cost: usize::MAX, link: None }
    }
}

#[derive(Debug, Eq,  PartialEq, Copy, Clone)]
struct QueueItem {
    f_cost: usize,
    g_cost: usize,
    index: Point,
}

impl std::cmp::Ord for QueueItem {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.f_cost.cmp(&self.f_cost).then(other.index.cmp(&self.index))
    }
}

impl PartialOrd for QueueItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone)]
struct Board {
    data: Vec<Vec<Tile>>,
    start: Point,
    end: Point,
}

impl Board {
    fn new(size: usize) -> Self {
        Self {
            data: (0..size)
                .map(|_| {
                    (0..size).map(|_| Tile::Safe).collect()
                })
                .collect(),
            start: Point::new(0, 0),
            end: Point::new(size - 1, size - 1)
        }
    }

    fn get(&self, index: &Point) -> Option<Tile> {
        self.data.get(index.y as usize).and_then(|row| row.get(index.x as usize)).copied()
    }

    fn neighboards(&self, index: Point) -> impl Iterator<Item=Point> {
        let directions = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

        directions.into_iter()
            .filter_map(move |dir| {
                let position = index.advance(dir);
                if let Some(_) = self.get(&position) {
                    return Some(position);
                }
                return None;
            })
    }

    fn trace(&self) -> (Vec<Point>, usize) {
        let mut distances: HashMap<Point, Node> = HashMap::new();
        let mut queue: BinaryHeap<QueueItem> = BinaryHeap::new();

        // initialize queue and distance with start node
        queue.push(QueueItem {f_cost: 0, g_cost: 0, index: self.start});
        distances.insert(self.start, Node { cost: 0, link: None });

        while let Some(QueueItem {f_cost: _, g_cost, index}) = queue.pop() {
            // finish when reached end position
            if index == self.end {
                break;
            }

            // find all neighboards and update their distances
            for next_index in self.neighboards(index) {
                if index == self.end {
                    break
                }
                if let Some(Tile::Corrupted) | None = self.get(&next_index) {
                    continue;
                }

                let next_g_cost = g_cost + 1;
                let next_h_cost = ((self.end.x - next_index.x).abs() + (self.end.y - next_index.y).abs()) as usize;
                let next_f_cost = next_g_cost + next_h_cost;
                let current_cost = distances.get(&next_index).map(|e| e.cost).unwrap_or(usize::MAX);

                if next_f_cost < current_cost {
                    distances.insert(next_index, Node { cost: next_f_cost, link: Some(index) });
                    queue.push(QueueItem { f_cost: next_f_cost, g_cost: next_g_cost, index: next_index });
                }
            }
        }

        let distance = distances.get(&self.end).map(|e| e.cost).unwrap_or(usize::MAX);

        let mut path: Vec<Point> = Vec::new();
        let mut next = Some(self.end);

        while let Some(index) = next {
            path.push(index);
            next = distances.get(&index).and_then(|e| e.link);
        }

        return (path, distance);
    }
}

impl Index<Point> for Board {
    type Output = Tile;

    fn index(&self, index: Point) -> &Self::Output {
        &self.data[index.y as usize][index.x as usize]
    }
}

impl IndexMut<Point> for Board {
    fn index_mut(&mut self, index: Point) -> &mut Self::Output {
        &mut self.data[index.y as usize][index.x as usize]
    }
}

fn parse(stream: impl Read) -> Vec<Point>  {
    let file = BufReader::new(stream);

    file.lines()
        .map(|data| data.unwrap())
        .map(|line| {
            let parts: Vec<usize> = line.split(',').map(|e| e.parse::<usize>().unwrap()).collect();
            Point::new(parts[0], parts[1])
        })
        .collect()
}

fn solve1(size: usize, points: &Vec<Point>, limit: usize) -> usize {
    let mut board = Board::new(size);

    for &point in points[..limit].iter() {
        board[point] = Tile::Corrupted;
    }

    let (_, distance) = board.trace();

    return distance;
}

fn solve2(size: usize, points: &Vec<Point>) -> Point {
    let mut board = Board::new(size);
    let (mut path, mut distance) = board.trace();

    for &point in points.iter() {
        board[point] = Tile::Corrupted;

        if path.contains(&point) {
            (path, distance) = board.trace();
        }

        if distance == usize::MAX {
            return point;
        }
    }

    return *points.last().unwrap();
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let points = parse(&file);
    println!("[1]: {}", solve1(71, &points, 1024));
    println!("[2]: {}", solve2(71, &points).to_string());
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "5,4\n",
        "4,2\n",
        "4,5\n",
        "3,0\n",
        "2,1\n",
        "6,3\n",
        "2,4\n",
        "1,5\n",
        "0,6\n",
        "3,3\n",
        "2,6\n",
        "5,1\n",
        "1,2\n",
        "5,5\n",
        "2,5\n",
        "6,5\n",
        "1,4\n",
        "0,4\n",
        "6,4\n",
        "1,1\n",
        "6,1\n",
        "1,0\n",
        "0,5\n",
        "1,6\n",
        "2,0\n",
    );

    #[test]
    fn solve1_example1() {
        let points = parse(EXAMPLE.as_bytes());
        let result = solve1(7, &points, 12);
        assert_eq!(result, 22);
    }

    #[test]
    fn solve2_example1() {
        let points = parse(EXAMPLE.as_bytes());
        let result = solve2(7, &points);
        assert_eq!(result, Point::new(6, 1));
    }
}