// AOC 2024 Day 12

use std::fs::File;
use std::io::{Read, BufRead, BufReader};

#[derive(Debug, Copy, Clone)]
struct Garden {
    area: usize,
    perimeter: usize,
    sides: usize,
}

impl std::ops::AddAssign for Garden {
    fn add_assign(&mut self, rhs: Self) {
        self.area += rhs.area;
        self.perimeter += rhs.perimeter;
        self.sides += rhs.sides;
    }
}

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum Label {
    Light(char),
    Dark(char),
}

trait Board {
    fn get_label(&self, x: isize, y: isize) -> Option<Label>;
    fn set_label(&mut self, x: isize, y: isize, value: Label) -> Option<Label>;
}

impl Board for Vec<Vec<Label>> {
    fn get_label(&self, x: isize, y: isize) -> Option<Label> {
        self.get(y as usize).and_then(|row| row.get(x as usize).copied())
    }

    fn set_label(&mut self, x: isize, y: isize, value: Label) -> Option<Label> {
        if let Some(&previous) = self.get(y as usize).and_then(|row| row.get(x as usize)) {
            self[y as usize][x as usize] = value;
            Some(previous.clone())
        } else {
            None
        }
    }
}

fn parse(stream: impl Read) -> Vec<Vec<Label>>  {
    let file = BufReader::new(stream);
    file.lines()
        .map(|data| data.unwrap().chars().into_iter().map(|plant| Label::Light(plant)).collect())
        .collect()
}

fn garden(chart: &mut Vec<Vec<Label>>, x: isize, y: isize, name: char) -> Garden {
    let mut result: Garden = Garden { area: 0, perimeter: 0, sides: 0 };

    if chart.get_label(x, y) != Some(Label::Light(name)) {
        return result;
    }

    chart.set_label(x, y, Label::Dark(name));

    for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
        match chart.get_label(x + dx, y + dy) {
            Some(Label::Dark(label)) if label == name => (),
            Some(Label::Light(label)) if label == name => {
                result += garden(chart, x + dx, y + dy, name);
            },
            Some(_) | None => {
                let side = chart.get_label(x - dy, y + dx);
                if side == Some(Label::Light(name)) || side == Some(Label::Dark(name)) {
                    let corner = chart.get_label(x + (dx - dy), y + (dx + dy));
                    if corner == Some(Label::Light(name)) || corner ==Some(Label::Dark(name)) {
                        result.sides += 1;
                    }
                } else {
                    result.sides += 1;
                }
                result.perimeter += 1;
            },
        }
    }

    result.area += 1;

    return result;
}

fn solve1(chart: &Vec<Vec<Label>>) -> usize {
    let mut chart = chart.clone();
    let mut total: usize = 0;

    for j in 0 .. chart.len() {
        for i in 0 .. chart[j].len() {
            if let Label::Light(name) = chart[j][i] {
                let region = garden(&mut chart, i as isize, j as isize, name);
                total += region.area * region.perimeter;
            }
        }
    }

    return total;
}

fn solve2(chart: &Vec<Vec<Label>>) -> usize {
    let mut chart = chart.clone();
    let mut total: usize = 0;

    for j in 0 .. chart.len() {
        for i in 0 .. chart[j].len() {
            if let Label::Light(name) = chart[j][i] {
                let region = garden(&mut chart, i as isize, j as isize, name);
                total += region.area * region.sides;
            }
        }
    }

    return total;
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let chart = parse(&file);
    println!("[1]: {}", solve1(&chart));
    println!("[2]: {}", solve2(&chart));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "RRRRIICCFF\n",
        "RRRRIICCCF\n",
        "VVRRRCCFFF\n",
        "VVRCCCJFFF\n",
        "VVVVCJJCFE\n",
        "VVIVCCJJEE\n",
        "VVIIICJJEE\n",
        "MIIIIIJJEE\n",
        "MIIISIJEEE\n",
        "MMMISSJEEE\n",
    );

    #[test]
    fn solve1_example() {
        let chart = parse(EXAMPLE.as_bytes());
        let result = solve1(&chart);
        assert_eq!(result, 1930);
    }

    #[test]
    fn solve2_example() {
        let chart = parse(EXAMPLE.as_bytes());
        let result = solve2(&chart);
        assert_eq!(result, 1206);
    }
}