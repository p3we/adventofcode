// AOC 2024 Day 15

use std::fs::File;
use std::io::{Read, BufRead, BufReader};

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
struct Point {
    x: isize,
    y: isize,
}

impl Point {
    fn next(self, direction: Direction) -> Point {
        match direction {
            Direction::Up => Point {x: self.x, y: self.y - 1 },
            Direction::Down => Point {x: self.x, y: self.y + 1 },
            Direction::Left => Point {x: self.x - 1, y: self.y },
            Direction::Right => Point {x: self.x + 1, y: self.y },
        }
    }
}

#[derive(Debug, PartialEq, Copy, Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, PartialEq, Copy, Clone)]
enum Side {
    Left,
    Right,
}

#[derive(Debug, PartialEq, Copy, Clone)]
enum Tile {
    Empty,
    Wall,
    Box,
    Twin(Side),
    Robot,
}

trait Board {
    fn get_tile(&self, position: Point) -> Option<&Tile>;
    fn set_tile(&mut self, position: Point, value: Tile) -> Option<Tile>;
    fn find_tile(&self, tile: Tile) -> Option<Point>;
    fn all_tiles(&self, tile: Tile) -> Vec<Point>;
    fn check_tile(&self, position: Point, direction: Direction) -> bool;
    fn move_tile(&mut self, position: Point, direction: Direction) -> bool;
}

impl Board for Vec<Vec<Tile>> {
    fn get_tile(&self, position: Point) -> Option<&Tile> {
        self.get(position.y as usize).and_then(|row| row.get(position.x as usize))
    }

    fn set_tile(&mut self, position: Point, value: Tile) -> Option<Tile> {
        if let Some(&previous) = self.get_tile(position) {
            self[position.y as usize][position.x as usize] = value;
            return Some(previous);
        }
        return None;
    }

    fn find_tile(&self, tile: Tile) -> Option<Point> {
        self.iter()
            .enumerate()
            .filter_map(|(j, row)| {
                row.iter()
                    .enumerate()
                    .filter_map(|(i, &e)| {
                        if e == tile {
                            Some(Point {x: i as isize, y: j as isize})
                        } else {
                            None
                        }
                    })
                    .next()
            })
            .next()
    }

    fn all_tiles(&self, tile: Tile) -> Vec<Point> {
        self.iter().enumerate()
            .map(|(j, row)|{
                row.iter().enumerate()
                    .filter_map(|(i, &e)| {
                        if e == tile {
                            Some(Point {x: i as isize, y: j as isize})
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<Point>>()
            })
            .flatten()
            .collect()
    }

    fn check_tile(&self, position: Point, direction: Direction) -> bool {
        match self.get_tile(position) {
            Some(Tile::Empty) => true,
            Some(Tile::Twin(side)) if direction == Direction::Up || direction == Direction::Down => {
                let other = match side {
                    Side::Left => position.next(Direction::Right),
                    Side::Right => position.next(Direction::Left),
                };
                self.check_tile(position.next(direction), direction) && self.check_tile(other.next(direction), direction)
            },
            Some(Tile::Robot) | Some(Tile::Box) | Some(Tile::Twin(_)) => {
                self.check_tile(position.next(direction), direction)
            },
            _ => false
        }
    }

    fn move_tile(&mut self, position: Point, direction: Direction) -> bool {
        let Some(&tile) = self.get_tile(position) else {
            return false;
        };
        let next = position.next(direction);

        match tile {
            Tile::Twin(side) if (direction == Direction::Up || direction == Direction::Down) => {
                let other_position = match side {
                    Side::Left => position.next(Direction::Right),
                    Side::Right => position.next(Direction::Left),
                };
                let other_tile = self.get_tile(other_position).unwrap().clone();
                let other_next = other_position.next(direction);
                if self.check_tile(next, direction) {
                    if self.move_tile(other_next, direction) && self.move_tile(next, direction) {
                        self.set_tile(next, tile);
                        self.set_tile(other_next, other_tile);
                        self.set_tile(position, Tile::Empty);
                        self.set_tile(other_position, Tile::Empty);
                        return true;
                    }
                }
                return false;
            },
            Tile::Robot | Tile::Box | Tile::Twin(_) => {
                if self.move_tile(next, direction) {
                    self.set_tile(next, tile);
                    self.set_tile(position, Tile::Empty);
                    return true;
                }
                return false;
            },
            Tile::Empty => true,
            _ => false
        }
    }
}

fn parse(stream: impl Read) -> (Vec<Vec<Tile>>, Vec<Direction>)  {
    let file = BufReader::new(stream);
    let mut lines = file.lines().map(|data| data.unwrap());

    let board = lines.by_ref()
        .take_while(|line| !line.is_empty())
        .map(|line| {
            line.chars()
                .map(|symbol| {
                    match symbol {
                        '@' => Tile::Robot,
                        'O' => Tile::Box,
                        '#' => Tile::Wall,
                        '.' => Tile::Empty,
                        _ => panic!("invalid tile"),
                    }
                })
                .collect()
        })
        .collect();

    let moves = lines.by_ref()
        .skip_while(|line| line.is_empty())
        .map(|line| {
            line.chars()
                .map(|symbol| {
                    match symbol {
                        '^' => Direction::Up,
                        'v' => Direction::Down,
                        '<' => Direction::Left,
                        '>' => Direction::Right,
                        _ => panic!("invalid move"),
                    }
                })
                .collect::<Vec<Direction>>()
        })
        .flatten()
        .collect();

    return (board, moves);
}

fn upgrade(board: &Vec<Vec<Tile>>) -> Vec<Vec<Tile>> {
    board.iter()
        .map(|row| {
            row.iter()
                .map(|tile| {
                    match tile {
                        Tile::Empty => [Tile::Empty, Tile::Empty],
                        Tile::Box => [Tile::Twin(Side::Left), Tile::Twin(Side::Right)],
                        Tile::Robot => [Tile::Robot, Tile::Empty],
                        Tile::Wall => [Tile::Wall, Tile::Wall],
                        Tile::Twin(_) => panic!("attempt to upgrade already upgraded board"),
                    }
                })
                .flatten()
                .collect()
        })
        .collect()
}

fn solve1(board: &Vec<Vec<Tile>>, moves: &Vec<Direction>) -> isize {
    let mut board = board.clone();
    let Some(robot) = board.find_tile(Tile::Robot) else {
        panic!("robot not found");
    };
    let mut current = robot;

    for &direction in moves.iter() {
        if board.move_tile(current, direction) {
            current = current.next(direction);
        }
    }

    return board.all_tiles(Tile::Box).iter().map(|tile| 100 * tile.y + tile.x).sum();
}

fn solve2(board: &Vec<Vec<Tile>>, moves: &Vec<Direction>) -> isize {
    let mut board = upgrade(board);
    let Some(robot) = board.find_tile(Tile::Robot) else {
        panic!("robot not found");
    };
    let mut current = robot;

    for &direction in moves.iter() {
        if board.move_tile(current, direction) {
            current = current.next(direction);
        }
    }

    return board.all_tiles(Tile::Twin(Side::Left)).iter().map(|tile| 100 * tile.y + tile.x).sum();
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let (board, moves) = parse(&file);
    println!("[1]: {}", solve1(&board, &moves));
    println!("[2]: {}", solve2(&board, &moves));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "##########\n",
        "#..O..O.O#\n",
        "#......O.#\n",
        "#.OO..O.O#\n",
        "#..O@..O.#\n",
        "#O#..O...#\n",
        "#O..O..O.#\n",
        "#.OO.O.OO#\n",
        "#....O...#\n",
        "##########\n",
        "\n",
        "<vv>^<v^>v>^vv^v>v<>v^v<v<^vv<<<^><<><>>v<vvv<>^v^>^<<<><<v<<<v^vv^v>^\n",
        "vvv<<^>^v^^><<>>><>^<<><^vv^^<>vvv<>><^^v>^>vv<>v<<<<v<^v>^<^^>>>^<v<v\n",
        "><>vv>v^v^<>><>>>><^^>vv>v<^^^>>v^v^<^^>v^^>v^<^v>v<>>v^v^<v>v^^<^^vv<\n",
        "<<v<^>>^^^^>>>v^<>vvv^><v<<<>^^^vv^<vvv>^>v<^^^^v<>^>vvvv><>>v^<<^^^^^\n",
        "^><^><>>><>^^<<^^v>>><^<v>^<vv>>v>>>^v><>^v><<<<v>>v<v<v>vvv>^<><<>^><\n",
        "^>><>^v<><^vvv<^^<><v<<<<<><^v<<<><<<^^<v<^^^><^>>^<v^><<<^>>^v<v^v<v^\n",
        ">^>>^v>vv>^<<^v<>><<><<v<<v><>v<^vv<<<>^^v^>^^>>><<^v>>v^v><^^>>^<>vv^\n",
        "<><^^>^^^<><vvvvv^v<v<<>^v<v>v<<^><<><<><<<^^<<<^<<>><<><^^^>^^<>^>v<>\n",
        "^^>vv<^v^v<vv>^<><v<^v>^^^>>>^^vvv^>vvv<>>>^<^>>>>>^<<^v>^vvv<>^<><<v>\n",
        "v^^>>><<^^<>>^v^<v^vv<>v^<<>^<^v^v><^<<<><<^<v><v<>vv>>v><v^<vv<>v^<<^\n",
    );

    #[test]
    fn solve1_example() {
        let (board, moves) = parse(EXAMPLE.as_bytes());
        let result = solve1(&board, &moves);
        assert_eq!(result, 10092);
    }

    #[test]
    fn solve2_example() {
        let (board, moves)  = parse(EXAMPLE.as_bytes());
        let result = solve2(&board, &moves);
        assert_eq!(result, 9021);
    }
}