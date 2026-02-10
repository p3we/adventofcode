// AOC 2024 Day 6

use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, BufRead, BufReader};

#[derive(Debug, PartialEq, Copy, Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right
}

impl Direction {
    fn rotated(&self) -> Self {
        match self {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Position {x: isize, y: isize}

impl Position {
    fn incremented(&self, dir: Direction) -> Self {
        match dir {
            Direction::Up => Self { x: self.x, y: self.y - 1 },
            Direction::Down => Self { x: self.x, y: self.y + 1 },
            Direction::Left => Self { x: self.x - 1, y: self.y },
            Direction::Right => Self { x: self.x + 1, y: self.y },
        }
    }
}


#[derive(Debug, PartialEq, Copy, Clone)]
enum Tile {
    Empty,
    Visited,
    Guard(Direction),
    Obstacle(Option<Direction>),
}

trait Board {
    fn tile(&self, at: Position) -> Tile;
    fn get_tile(&self, at: Position) -> Option<&Tile>;
    fn set_tile(&mut self, at: Position, tile: Tile);
}

impl Board for Vec<Vec<Tile>> {
    fn tile(&self, at: Position) -> Tile {
        self[at.y as usize][at.x as usize]
    }

    fn get_tile(&self, at: Position) -> Option<&Tile> {
        self.get(at.y as usize).and_then(|row| row.get(at.x as usize))
    }

    fn set_tile(&mut self, at: Position, tile: Tile) {
        self[at.y as usize][at.x as usize] = tile;
    }
}

fn parse(stream: impl Read) -> Vec<Vec<Tile>>  {
    let file = BufReader::new(stream);

    file.lines()
        .map(|data| {
            let line = data.unwrap();
            line.chars()
                .map(|e| {
                    match e {
                        '#' => Tile::Obstacle(None),
                        '^' => Tile::Guard(Direction::Up),
                        'V' => Tile::Guard(Direction::Down),
                        '<' => Tile::Guard(Direction::Left),
                        '>' => Tile::Guard(Direction::Right),
                        _ => Tile::Empty
                    }
                })
                .collect()
        })
        .collect()
}

fn find_guard(board: &Vec<Vec<Tile>>) -> Option<Position> {
    board.iter().enumerate()
        .filter_map(|(y, row)| {
            row.iter().enumerate()
                .find(|(_, tile)| {
                    if let Tile::Guard(_) = tile {
                        true
                    } else {
                        false
                    }
                })
                .and_then(|(x, _)| Some(Position {x: x as isize, y: y as isize }))
        })
        .nth(0)
}

fn move_guard(board: &mut Vec<Vec<Tile>>, pos: Position) -> bool {
    let guard = board.tile(pos);

    match guard {
        Tile::Guard(dir) => {
            let mut current = pos;

            loop {
                let next = current.incremented(dir);

                match board.get_tile(next) {
                    Some(Tile::Obstacle(Some(tile_dir))) if tile_dir == &dir => {
                        break false;
                    }
                    Some(Tile::Obstacle(_)) => {
                        board.set_tile(next, Tile::Obstacle(Some(dir)));
                        board.set_tile(current, Tile::Guard(dir.rotated()));
                        return move_guard(board, current);
                    }
                    Some(_) => {
                        board.set_tile(current, Tile::Visited);
                        current = next;
                    }
                    None => {
                        board.set_tile(current, Tile::Visited);
                        break true;
                    }
                }
            }
        }
        _ => {
            panic!("guard not found at ({pos:?})");
        }
    }
}

fn solve1(board: &Vec<Vec<Tile>>) -> i32 {
    let Some(initial) = find_guard(&board) else {
        panic!("missing guard");
    };
    let mut tiles = board.clone();

    if !move_guard(&mut tiles, initial) {
        panic!("cycle found");
    }

    tiles.iter()
        .flatten()
        .map(|tile| {
            match tile {
                Tile::Visited => 1,
                _ => 0,
            }
        })
        .sum()
}

fn solve2(board: &Vec<Vec<Tile>>) -> usize {
    let mut total: HashSet<Position> = HashSet::new();

    let Some(initial) = find_guard(&board) else {
        panic!("missing guard");
    };
    let Tile::Guard(initial_dir) = board.tile(initial) else {
        panic!("missing guard dir");
    };

    let mut current = initial;
    let mut current_dir = initial_dir;

    loop {
        match board.tile(current) {
            Tile::Obstacle(_) => {
                panic!("attempt to place obstacle in non empty position: {:?}", current);
            }
            Tile::Guard(_) => {
                current = current.incremented(current_dir);
            }
            Tile::Empty | Tile::Visited => {
                // place one extra obstacle and move guard throug board
                let mut tiles = board.clone();
                tiles.set_tile(current, Tile::Obstacle(None));

                if !move_guard(&mut tiles, initial) {
                    total.insert(current);
                }

                let next = current.incremented(current_dir);

                match tiles.get_tile(next) {
                    Some(Tile::Obstacle(_)) => {
                        current_dir = current_dir.rotated();
                        current = current.incremented(current_dir);
                    },
                    Some(_) => {
                        current = next;
                    },
                    None => break
                }
            }
        }
    }

    return total.len();
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let board = parse(&file);
    println!("[1]: {}", solve1(&board));
    println!("[2]: {}", solve2(&board));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "....#.....\n",
        ".........#\n",
        "..........\n",
        "..#.......\n",
        ".......#..\n",
        "..........\n",
        ".#..^.....\n",
        "........#.\n",
        "#.........\n",
        "......#...\n",
    );

    #[test]
    fn solve1_example() {
        let board = parse(EXAMPLE.as_bytes());
        let result = solve1(&board);
        assert_eq!(result, 41);
    }

    #[test]
    fn solve2_example() {
        let board = parse(EXAMPLE.as_bytes());
        let result = solve2(&board);
        assert_eq!(result, 6);
    }
}