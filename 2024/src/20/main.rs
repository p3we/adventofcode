// AOC 2024 Day 20

use std::collections::{BinaryHeap, HashMap};
use std::fs::File;
use std::hash::Hash;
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
    Empty,
    Start,
    Finish,
    Obstacle,
}

#[derive(Debug, Clone)]
struct Node {
    score: usize,
    link: Option<Point>,
}

impl Default for Node {
    fn default() -> Self {
        Self { score: usize::MAX, link: None }
    }
}

#[derive(Debug, Eq,  PartialEq, Copy, Clone)]
struct QueueItem {
    f_score: usize,
    g_score: usize,
    index: Point,
}

impl std::cmp::Ord for QueueItem {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.f_score.cmp(&self.f_score).then(other.g_score.cmp(&self.g_score))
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
    fn new(data: Vec<Vec<Tile>>) -> Self {
        let Some(start) = Self::find(&data, Tile::Start) else {
            panic!("missing start point")
        };
        let Some(end) = Self::find(&data, Tile::Finish) else {
            panic!("missing end point")
        };
        Self { data, start, end }
    }

    fn find(data: &Vec<Vec<Tile>>, value: Tile) -> Option<Point> {
        data.iter().enumerate().find_map(|(j, row)| {
            row.iter().enumerate().find_map(|(i, &tile)| {
                if tile == value { Some(Point::new(i, j)) } else { None }
            })
        })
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

    fn cheats<'a>(&'a self, index: Point, size: usize) -> Cheats<'a> {
        return Cheats::new(self, index, size);
    }

    fn trace(&self, start: Point, finish: Point) -> (Vec<Point>, usize) {
        let mut distances: HashMap<Point, Node> = HashMap::new();
        let mut queue: BinaryHeap<QueueItem> = BinaryHeap::new();

        // initialize queue and distance with start node
        queue.push(QueueItem {
            f_score: ((finish.x - start.x).abs() + (finish.y - start.y).abs()) as usize,
            g_score: 0,
            index: start
        });
        distances.insert(start, Node { score: 0, link: None });

        while let Some(QueueItem {f_score: _, g_score, index}) = queue.pop() {
            // break when reached end node
            if index == finish {
                break;
            }

            // find all neighboards and update their distances
            for next_index in self.neighboards(index) {
                if let Some(Tile::Obstacle) | None = self.get(&next_index) {
                    continue;
                }

                let next_h_score = ((finish.x - next_index.x).abs() + (finish.y - next_index.y).abs()) as usize;
                let next_g_score = g_score + 1;
                let next_f_score = next_g_score + next_h_score;

                let current_f_score = distances.get(&next_index).map(|e| e.score).unwrap_or(usize::MAX);

                if next_f_score < current_f_score {
                    distances.insert(next_index, Node { score: next_f_score, link: Some(index) });
                    queue.push(QueueItem { f_score: next_f_score, g_score: next_g_score, index: next_index });
                }
            }
        }

        let distance: usize = distances.get(&finish).map(|e| e.score).unwrap_or(usize::MAX);

        let mut path: Vec<Point> = Vec::new();
        let mut next: Option<Point> = Some(finish);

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

struct Cheats<'a> {
    board: &'a Board,
    position: Point,
    size: usize,
    iteration: usize,
}

impl<'a> Cheats<'a> {
    fn new(board: &Board, position: Point, size: usize) -> Cheats<'_> {
        Cheats { board, position, size, iteration: 0 }
    }
}

impl<'a> Iterator for Cheats<'a> {
    type Item = (usize, Point);

    fn next(&mut self) -> Option<(usize, Point)> {
        let side = 2 * self.size + 1;

        loop {
            if self.iteration > side * side {
                break None;
            }

            let x = (self.position.x - self.size as isize) + (self.iteration % side) as isize;
            let y = (self.position.y - self.size as isize) + (self.iteration / side) as isize;
            let length = ((x - self.position.x).abs() + (y - self.position.y).abs()) as usize;

            self.iteration += 1;

            let next_position = Point { x, y };

            if let Some(tile) = self.board.get(&next_position) && tile != Tile::Obstacle {
                if next_position != self.position && length <= self.size {
                    break Some((length, next_position));
                }
            }
        }
    }
}

fn parse(stream: impl Read) -> Vec<Vec<Tile>>  {
    let file = BufReader::new(stream);

    file.lines()
        .map(|data| data.unwrap())
        .map(|line| {
            line.chars()
                .map(|symbol| {
                    match symbol {
                        'S' => Tile::Start,
                        'E' => Tile::Finish,
                        '#' => Tile::Obstacle,
                        '.' => Tile::Empty,
                        _ => panic!("invalid tile"),
                    }
                })
                .collect()
        })
        .collect()
}

fn cheats(board: &Board, cheat_size: usize, limit: usize) -> usize {
    let (path_points, _) = board.trace(board.start, board.end);
    let distances: HashMap<Point, usize> = HashMap::from_iter(path_points.iter().enumerate().map(|(i, &e)| (e, i)));

    let mut total: usize = 0;

    // got through shortest path and try cheats that skips closer to end
    for (i, start_point) in path_points.into_iter().enumerate().rev() {
        for (length, end_point) in board.cheats(start_point, cheat_size) {
            if let Some(&offset) = distances.get(&end_point) && offset < i {
                // calculate cheat start and end distance using path indexes
                let distance: usize = i - offset;
                if distance >= length && (distance - length) >= limit {
                    total += 1;
                }
            }
        }
    }

    return total;
}


fn solve1(board: &Board, limit: usize) -> usize {
    cheats(board, 2, limit)
}

fn solve2(board: &Board, limit: usize) -> usize {
    cheats(board, 20, limit)
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let board = Board::new(parse(&file));
    println!("[1]: {}", solve1(&board, 100));
    println!("[2]: {}", solve2(&board, 100));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "###############\n",
        "#...#...#.....#\n",
        "#.#.#.#.#.###.#\n",
        "#S#...#.#.#...#\n",
        "#######.#.#.###\n",
        "#######.#.#...#\n",
        "#######.#.###.#\n",
        "###..E#...#...#\n",
        "###.#######.###\n",
        "#...###...#...#\n",
        "#.#####.#.###.#\n",
        "#.#...#.#.#...#\n",
        "#.#.#.#.#.#.###\n",
        "#...#...#...###\n",
        "###############\n",
    );

    #[test]
    fn solve1_example1() {
        let board = Board::new(parse(EXAMPLE.as_bytes()));
        let result = solve1(&board, 2);
        assert_eq!(result, 44);
    }

    #[test]
    fn solve2_example1() {
        let board = Board::new(parse(EXAMPLE.as_bytes()));
        let result = solve2(&board, 50);
        assert_eq!(result, 285);
    }
}