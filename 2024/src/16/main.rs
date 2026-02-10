// AOC 2024 Day 16

use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use std::ops::{Index, IndexMut};
use std::cmp::Ordering;

#[derive(Debug, Hash, Ord, PartialOrd, Eq, PartialEq, Copy, Clone)]
enum Direction {
    North,
    South,
    West,
    East,
}

impl Direction {
    fn rotate_right(&self) -> Self {
        match self {
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
            Direction::North => Direction::East,
        }
    }

    fn rotate_left(&self) -> Self {
        match self {
            Direction::East => Direction::North,
            Direction::North => Direction::West,
            Direction::West => Direction::South,
            Direction::South => Direction::East,
        }
    }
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
            Direction::North => Point {x: self.x, y: self.y - 1 },
            Direction::South => Point {x: self.x, y: self.y + 1 },
            Direction::West => Point {x: self.x - 1, y: self.y },
            Direction::East => Point {x: self.x + 1, y: self.y },
        }
    }
}

#[derive(Debug, PartialEq, Copy, Clone)]
enum Tile {
    Empty,
    Wall,
    Start,
    Finish,
}

#[derive(Debug, Clone)]
struct Board {
    data: Vec<Vec<Tile>>,
    start: Point,
    end: Point,
}

impl Board {
    fn new(data: Vec<Vec<Tile>>) -> Self {
        let mut instance = Self { data: data, start: Point::default(), end: Point::default() };
        let Some(start) = instance.find(Tile::Start) else {
            panic!("missing start point")
        };
        let Some(end) = instance.find(Tile::Finish) else {
            panic!("missing end point")
        };
        instance.start = start;
        instance.end = end;
        instance
    }

    fn find(&self, value: Tile) -> Option<Point> {
        self.data.iter().enumerate().find_map(|(j, row)| {
            row.iter().enumerate().find_map(|(i, &tile)| {
                if tile == value { Some(Point::new(i, j)) } else { None }
            })
        })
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

#[derive(Debug, Hash, Ord, PartialOrd, Eq, PartialEq, Copy, Clone)]
struct NodeIndex {
    position: Point,
    direction: Direction,
}

#[derive(Debug, Clone)]
struct Node {
    cost: usize,
    links: Vec<NodeIndex>,
}

impl Default for Node {
    fn default() -> Self {
        Self { cost: usize::MAX, links: Default::default() }
    }
}

#[derive(Debug, Eq,  PartialEq, Copy, Clone)]
struct QueueItem {
    cost: usize,
    index: NodeIndex,
}

impl std::cmp::Ord for QueueItem {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.cost.cmp(&self.cost).then(other.index.cmp(&self.index))
    }
}

impl PartialOrd for QueueItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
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
                        '#' => Tile::Wall,
                        '.' => Tile::Empty,
                        _ => panic!("invalid tile"),
                    }
                })
                .collect()
        })
        .collect()
}

fn shortest_paths(board: &Board) -> HashMap<NodeIndex, Node> {
    let mut distances: HashMap<NodeIndex, Node> = HashMap::new();
    let mut visited: HashSet<NodeIndex> = HashSet::new();
    let mut queue: BinaryHeap<QueueItem> = BinaryHeap::new();

    // initialize queue and distance with start node
    let start_index = NodeIndex { position: board.start, direction: Direction::East };
    queue.push(QueueItem {cost: 0, index: start_index});
    distances.insert(start_index, Node { cost: 0, links: Vec::new() });

    while let Some(QueueItem {index, cost}) = queue.pop() {
        // evaluate each node only once tim
        if visited.contains(&index) {
            continue;
        }

        // get position and direction for the current node
        let NodeIndex { position, direction } = index;

        // find all neighboards and update their distances
        for next_direction in [direction, direction.rotate_left(), direction.rotate_right()] {
            let next_index = NodeIndex { position: position.advance(next_direction), direction: next_direction };
            let next_cost = if next_direction == direction { 1 } else { 1_001 };

            if board[next_index.position] == Tile::Wall {
                continue;
            }

            let current_cost = cost + next_cost;
            let next_item = QueueItem { cost: current_cost, index: next_index };
            let next_cost = distances.get(&next_index).map(|e| e.cost).unwrap_or(usize::MAX);

            if let Some(next_node) = distances.get(&next_index) && current_cost == next_cost {
                let links = Vec::from_iter(next_node.links.clone().into_iter().chain(std::iter::once(index)));
                distances.insert(next_index, Node { cost: current_cost, links: links });
                queue.push(next_item);
            } else if current_cost < next_cost {
                distances.insert(next_index, Node { cost: current_cost, links: vec![index] });
                queue.push(next_item);
            }
        }

        // mark node as visited
        visited.insert(index);
    }

    return distances;
}

fn shortest_path_cost(position: Point, distances: &HashMap<NodeIndex, Node>) -> usize {
    distances.into_iter()
        .filter_map(|(index, node)| {
            if index.position == position { Some(node.cost) } else { None }
        })
        .min()
        .unwrap_or(usize::MAX)
}

fn solve1(board: &Board) -> usize {
    shortest_path_cost(board.end, &shortest_paths(board))
}

fn solve2(board: &Board) -> usize {
    let distances = shortest_paths(board);
    let minimal_cost = shortest_path_cost(board.end, &distances);

    let mut queue: Vec<NodeIndex> = Vec::new();
    let mut points: HashSet<Point> = HashSet::new();

    for direction in [Direction::North, Direction::East, Direction::South, Direction::West] {
        let index = NodeIndex { position: board.end, direction: direction };
        if let Some(Node { cost, links: _ }) = distances.get(&index) && *cost == minimal_cost {
            queue.push(index);
        }
    }

    while let Some(index) = queue.pop() {
        if let Some(node) = distances.get(&index) {
            for &prev_index in node.links.iter() {
                queue.push(prev_index);
            }
            points.insert(index.position);
        }
    }

    return points.len()
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let board = Board::new(parse(&file));
    println!("[1]: {}", solve1(&board));
    println!("[2]: {}", solve2(&board));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE1: &str = concat!(
        "###############\n",
        "#.......#....E#\n",
        "#.#.###.#.###.#\n",
        "#.....#.#...#.#\n",
        "#.###.#####.#.#\n",
        "#.#.#.......#.#\n",
        "#.#.#####.###.#\n",
        "#...........#.#\n",
        "###.#.#####.#.#\n",
        "#...#.....#.#.#\n",
        "#.#.#.###.#.#.#\n",
        "#.....#...#.#.#\n",
        "#.###.#.#.#.#.#\n",
        "#S..#.....#...#\n",
        "###############\n",
    );

    static EXAMPLE2: &str = concat!(
        "#################\n",
        "#...#...#...#..E#\n",
        "#.#.#.#.#.#.#.#.#\n",
        "#.#.#.#...#...#.#\n",
        "#.#.#.#.###.#.#.#\n",
        "#...#.#.#.....#.#\n",
        "#.#.#.#.#.#####.#\n",
        "#.#...#.#.#.....#\n",
        "#.#.#####.#.###.#\n",
        "#.#.#.......#...#\n",
        "#.#.###.#####.###\n",
        "#.#.#...#.....#.#\n",
        "#.#.#.#####.###.#\n",
        "#.#.#.........#.#\n",
        "#.#.#.#########.#\n",
        "#S#.............#\n",
        "#################\n",
    );

    #[test]
    fn solve1_example1() {
        let board = Board::new(parse(EXAMPLE1.as_bytes()));
        let result = solve1(&board);
        assert_eq!(result, 7036);
    }

    #[test]
    fn solve1_example2() {
        let board = Board::new(parse(EXAMPLE2.as_bytes()));
        let result = solve1(&board);
        assert_eq!(result, 11048);
    }

    #[test]
    fn solve2_example1() {
        let board = Board::new(parse(EXAMPLE1.as_bytes()));
        let result = solve2(&board);
        assert_eq!(result, 45);
    }

    #[test]
    fn solve2_example2() {
        let board = Board::new(parse(EXAMPLE2.as_bytes()));
        let result = solve2(&board);
        assert_eq!(result, 64);
    }
}