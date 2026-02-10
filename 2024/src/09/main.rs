// AOC 2024 Day 9

use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use std::collections::HashMap;
use itertools::Itertools;

#[derive(Debug, Copy, Clone)]
struct FileObject {
    offset: usize,
    length: usize,
}

fn parse(stream: impl Read) -> Vec<FileObject>  {
    let file = BufReader::new(stream);
    file.lines()
        .map(|data| {
            let line = data.unwrap();
            let mut last_offset: usize = 0;
            line.chars().chunks(2).into_iter()
                .map(|mut iter| {
                    let file_blocks: u32 = iter.next().unwrap_or('0').to_digit(10).unwrap();
                    let free_blocks: u32 = iter.next().unwrap_or('0').to_digit(10).unwrap();
                    let length = file_blocks as usize;
                    let offset = last_offset;
                    last_offset = offset + length + free_blocks as usize;
                    return FileObject { offset, length };
                })
                .collect::<Vec<FileObject>>()
        })
        .flatten()
        .collect()
}

fn solve1(diskmap: &Vec<FileObject>) -> usize {
    let size: usize = diskmap.iter()
        .map(|file_obj| file_obj.offset + file_obj.length)
        .max().unwrap_or(0);
    let mut fs: Vec<Option<usize>> = vec![None; size];
    let mut offset: usize = 0;

    for (file_id, file_obj) in diskmap.iter().enumerate() {
        for j in file_obj.offset .. file_obj.offset + file_obj.length {
            fs[j] = Some(file_id);
        }
    };

    for i in (0 .. fs.len()).rev() {
        let Some(id) = fs[i] else {
            continue;
        };

        for j in offset .. i {
            if fs[j] == None {
                fs[j] = Some(id);
                fs[i] = None;
                break;
            }
            offset = j;
        }
    }

    fs.iter().enumerate().map(|(i, val)| match val { Some(id) => i * (*id), None => 0 }).sum()
}

fn solve2(diskmap: &Vec<FileObject>) -> usize {
    let size: usize = diskmap.iter()
        .map(|file_obj| file_obj.offset + file_obj.length)
        .max().unwrap_or(0);
    let mut fs: Vec<Option<usize>> = vec![None; size];
    let mut cache: HashMap<usize, usize> = HashMap::new();

    for (file_id, file_obj) in diskmap.iter().enumerate() {
        for j in file_obj.offset .. file_obj.offset + file_obj.length {
            fs[j] = Some(file_id);
        }
    };

    let mut i: usize = fs.len();
    while i > 0 {
        let Some(id) = fs[i - 1] else {
            i -= 1;
            continue;
        };
        let file_obj = diskmap[id];
        let offset = *cache.get(&file_obj.length).unwrap_or(&0);

        for j in offset .. i {
            cache.insert(file_obj.length, j);

            let free_blocks = (j .. i).take_while(|&n| fs[n] == None).map(|n| n + 1).max().unwrap_or(j) - j;
            if free_blocks >= file_obj.length {
                fs[j .. j + file_obj.length].fill(Some(id));
                fs[i - file_obj.length .. i].fill(None);
                break;
            }
        }

        i -= file_obj.length;
    }

    fs.iter().enumerate().map(|(i, val)| match val { Some(id) => i * (*id), None => 0 }).sum()

}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let map = parse(&file);
    println!("[1]: {}", solve1(&map));
    println!("[2]: {}", solve2(&map));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "2333133121414131402\n",
    );

    #[test]
    fn solve1_example() {
        let map = parse(EXAMPLE.as_bytes());
        let result = solve1(&map);
        assert_eq!(result, 1928);
    }

    #[test]
    fn solve2_example() {
        let map = parse(EXAMPLE.as_bytes());
        let result = solve2(&map);
        assert_eq!(result, 2858);
    }
}