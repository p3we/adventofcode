// AOC 2024 Day 4

use std::io::{Read, BufRead, BufReader};
use std::fs::File;

fn parse(stream: impl Read) -> Vec<Vec<char>> {
    let file = BufReader::new(stream);
    let data = file.lines().map(|result| {
        result.unwrap().chars().collect::<Vec<char>>()
    });
    return data.collect();
}

fn solve1(letters: &Vec<Vec<char>>) -> i32 {
    let mut count: i32 = 0;
    let word = ['X', 'M', 'A', 'S'];
    let dirs: [(isize, isize); 8] = [(0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (-1, 1)];

    for j in 0..letters.len() {
        for i in 0..letters[j].len() {
            for (a, b) in dirs.iter() {
                let mut x: isize = i as isize;
                let mut y: isize = j as isize;
                let mut n = 0;
                let mut result = true;

                loop {
                    result = result && (letters[y as usize][x as usize] == word[n]);

                    x += a;
                    y += b;
                    n += 1;

                    if n >= word.len() {
                        break;
                    }
                    if y < 0 || y >= letters.len() as isize || x < 0 || x >= letters[0].len() as isize {
                        result = false;
                        break;
                    }
                }

                if result {
                    count += 1;
                }
            }
        }
    }

    return count;
}

fn solve2(letters: &Vec<Vec<char>>) -> i32 {
    let mut count: i32 = 0;
    let word = ['M', 'A', 'S'];
    let dirs: [(isize, isize); 12] = [
        (-1, -1), (0, 0), (1, 1),
        (1, 1), (0, 0), (-1, -1),
        (-1, 1), (0, 0), (1, -1),
        (1, -1), (0, 0), (-1, 1),
    ];

    for j in 0..letters.len() {
        for i in 0..letters[j].len() {
            let mut result: [bool; 4] = [true; 4];
            let mut n = 0;

            for (a, b) in dirs.iter() {
                let x: isize = i as isize + a;
                let y: isize = j as isize + b;
                let k = n / 3;

                if y >= 0 && y < letters.len() as isize && x >= 0 && x < letters[0].len() as isize {
                    result[k] = result[k] && letters[y as usize][x as usize] == word[n % word.len()];
                } else {
                    result[k] = false;
                }

                n += 1;
            }

            if result.iter().filter(|e| **e).count() == 2 {
                count += 1;
            }
        }
    }

    return count;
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
        "MMMSXXMASM\n",
        "MSAMXMSMSA\n",
        "AMXSXMAAMM\n",
        "MSAMASMSMX\n",
        "XMASAMXAMM\n",
        "XXAMMXXAMA\n",
        "SMSMSASXSS\n",
        "SAXAMASAAA\n",
        "MAMMMXMMMM\n",
        "MXMXAXMASX\n",
    );

    #[test]
    fn solve1_example() {
        let data = parse(EXAMPLE.as_bytes());
        let result = solve1(&data);

        assert_eq!(result, 18);
    }

    #[test]
    fn solve2_example() {
        let data = parse(EXAMPLE.as_bytes());
        let result = solve2(&data);

        assert_eq!(result, 9);
    }
}