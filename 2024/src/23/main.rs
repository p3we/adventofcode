// AOC 2024 Day 23

use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use std::collections::HashSet;
use itertools::Itertools;

fn parse(stream: impl Read) -> Vec<[String; 2]>  {
    let file = BufReader::new(stream);
    file.lines()
        .map(|data| data.unwrap())
        .map(|line| {
            line.split('-').map(|e| String::from(e)).collect_array().unwrap()
        })
        .collect()
}

fn clique3(r: HashSet<String>, mut p: HashSet<String>, edges: &Vec<[String; 2]>, acc: &mut HashSet<Vec<String>>) {
    if r.len() == 3 {
        acc.insert(r.iter().cloned().sorted().collect());
        return;
    }

    for v in p.clone() {
        let nbrs = HashSet::from_iter(edges.iter().filter(|edge| edge.contains(&v)).flatten().cloned().filter(|e| e != &v));

        let r0 = HashSet::from_iter(r.iter().chain(std::iter::once(&v)).cloned());
        let p0 = p.intersection(&nbrs).cloned().collect();

        clique3(r0, p0, edges, acc);

        p.remove(&v);
    }
}

fn solve1(edges: &Vec<[String; 2]>) -> usize {
    let vertexes: HashSet<String> = edges.clone().into_iter().flatten().collect();
    let mut acc: HashSet<Vec<String>> = HashSet::new();

    let p: HashSet<String> = HashSet::from(vertexes);
    let r: HashSet<String> = HashSet::new();

    clique3(r, p, edges, &mut acc);

    return acc.into_iter().filter(|clique| clique.into_iter().any(|vertex| vertex.starts_with('t'))).count();
}

fn bron_kerbosh(r: HashSet<String>, mut p: HashSet<String>, mut x: HashSet<String>, edges: &Vec<[String; 2]>, acc: &mut HashSet<Vec<String>>) {
    if p.is_empty() && x.is_empty() {
        acc.insert(r.iter().cloned().sorted().collect());
    }

    let tmp: HashSet<String> = HashSet::from_iter(p.union(&x).cloned());
    let default = String::from("$$");
    let counts = edges.iter().flatten().cloned().counts();
    let (u, _) = counts.iter().filter(|(k, _)| tmp.contains(*k)).sorted().last().unwrap_or((&default, &0));
    let u_nbrs: HashSet<String> = HashSet::from_iter(edges.iter().filter(|edge| edge.contains(u)).flatten().cloned().filter(|e| e != u));
    let vertexes = p.clone().into_iter().filter(|e| !u_nbrs.contains(e));

    for v in vertexes {
        let nbrs = HashSet::from_iter(edges.iter().filter(|edge| edge.contains(&v)).flatten().cloned().filter(|e| e != &v));

        let r0 = HashSet::from_iter(r.iter().chain(std::iter::once(&v)).cloned());
        let p0 = p.intersection(&nbrs).cloned().collect();
        let x0 = x.intersection(&nbrs).cloned().collect();

        bron_kerbosh(r0, p0, x0, edges, acc);

        p.remove(&v);
        x.insert(v);
    }
}

fn solve2(edges: &Vec<[String; 2]>) -> String {
    let vertexes: HashSet<String> = edges.clone().into_iter().flatten().collect();
    let mut acc: HashSet<Vec<String>> = HashSet::new();

    let p: HashSet<String> = HashSet::from(vertexes);
    let r: HashSet<String> = HashSet::new();
    let x: HashSet<String> = HashSet::new();

    bron_kerbosh(r, p, x, edges, &mut acc);

    let n = acc.iter().map(|e| e.len()).max().unwrap();
    let max = acc.iter().find(|e| e.len() == n).unwrap();

    return max.join(",");
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let edges = parse(&file);
    println!("[1]: {}", solve1(&edges));
    println!("[2]: {}", solve2(&edges));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE: &str = concat!(
        "kh-tc\n",
        "qp-kh\n",
        "de-cg\n",
        "ka-co\n",
        "yn-aq\n",
        "qp-ub\n",
        "cg-tb\n",
        "vc-aq\n",
        "tb-ka\n",
        "wh-tc\n",
        "yn-cg\n",
        "kh-ub\n",
        "ta-co\n",
        "de-co\n",
        "tc-td\n",
        "tb-wq\n",
        "wh-td\n",
        "ta-ka\n",
        "td-qp\n",
        "aq-cg\n",
        "wq-ub\n",
        "ub-vc\n",
        "de-ta\n",
        "wq-aq\n",
        "wq-vc\n",
        "wh-yn\n",
        "ka-de\n",
        "kh-ta\n",
        "co-tc\n",
        "wh-qp\n",
        "tb-vc\n",
        "td-yn\n",
    );

    #[test]
    fn solve1_example() {
        let edges = parse(EXAMPLE.as_bytes());
        let result = solve1(&edges);
        assert_eq!(result, 7);
    }

    #[test]
    fn solve2_example() {
        let edges = parse(EXAMPLE.as_bytes());
        let result = solve2(&edges);
        assert_eq!(result, "co,de,ka,ta");
    }
}