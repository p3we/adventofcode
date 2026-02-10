// AOC 2024 Day 24

use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use std::collections::{HashMap};
use itertools::Itertools;

#[derive(Debug, Ord, PartialOrd, Eq, PartialEq, Clone)]
enum Expr {
    Wire(u8),
    AND(String, String),
    OR(String, String),
    XOR(String, String),
}

impl Expr {
    fn is_similar(left: &Self, right: &Self) -> bool {
        match (left, right) {
            (Self::Wire(l0), Self::Wire(r0)) => l0 == r0,
            (Self::AND(l0, l1), Self::AND(r0, r1)) => l0 == r0 || l0 == r1 || l1 == r0 || l1 == r1,
            (Self::OR(l0, l1), Self::OR(r0, r1)) => l0 == r0 || l0 == r1 || l1 == r0 || l1 == r1,
            (Self::XOR(l0, l1), Self::XOR(r0, r1)) => l0 == r0 || l0 == r1 || l1 == r0 || l1 == r1,
            _ => false,
        }
    }
}

fn parse(stream: impl Read) -> HashMap<String, Expr>  {
    let file = BufReader::new(stream);
    let mut lines = file.lines().map(|data| data.unwrap());

    let wires: Vec<(String, Expr)> = lines.by_ref()
        .take_while(|line| !line.is_empty()).map(|line| {
            let [wire, value]: [&str; 2] = line.split(":").map(|e| e.trim()).collect_array().unwrap();
            return (wire.to_string(), Expr::Wire(value.parse::<u8>().unwrap()))
        })
        .collect();

    let gates: Vec<(String, Expr)> = lines.by_ref()
        .skip_while(|line| line.is_empty()).map(|line| {
            let [gate, wire]: [&str; 2] = line.split("->").map(|e| e.trim()).collect_array().unwrap();
            let [lvalue, op, rvalue]: [&str; 3] = gate.split_whitespace().collect_array().unwrap();
            let expr = match op {
                "AND" => Expr::AND(lvalue.to_string(), rvalue.to_string()),
                "XOR" => Expr::XOR(lvalue.to_string(), rvalue.to_string()),
                "OR" => Expr::OR(lvalue.to_string(), rvalue.to_string()),
                _ => panic!("invalid gate"),
            };
            return (wire.to_string(), expr)
        })
        .collect();

    return HashMap::from_iter(wires.into_iter().chain(gates.into_iter()))
}

fn eval(wire: String, ns: &HashMap<String, Expr>) -> u8 {
    let Some(expr) = ns.get(&wire).cloned() else {
        panic!("wire not found");
    };
    let value = match expr {
        Expr::Wire(val) => val,
        Expr::AND(left, right) => eval(left.clone(), ns) & eval(right.clone(), ns),
        Expr::XOR(left, right) => eval(left.clone(), ns) ^ eval(right.clone(), ns),
        Expr::OR(left, right) => eval(left.clone(), ns) | eval(right.clone(), ns),
    };

    return value;
}

fn solve1(expr: &HashMap<String, Expr>) -> usize {
    let bits = expr.keys().filter(|e| e.starts_with('z')).sorted().cloned();
    let mut result: usize = 0;

    for bit in bits {
        let Ok(i) = bit[1..].parse::<usize>() else {
            continue;
        };
        let value = eval(bit, &expr);

        result += value as usize * 2_usize.pow(i as u32);
    }

    return result;
}

fn find_expr(registry: &HashMap<String, Expr>, expr: &Expr) -> Option<String> {
    return registry.iter()
        .find_map(|(wire, gate)| {
            if Expr::is_similar(gate, expr) {
                return Some(wire.clone());
            }
            return None;
        });
}

fn swap_wire(registry: &mut HashMap<String, Expr>, left: &String, right: &String) {
    let temp = registry[left].clone();
    registry.insert(left.clone(), registry[right].clone());
    registry.insert(right.clone(), temp);
}

fn half_adder(bit: usize, registry: &mut HashMap<String, Expr>) ->  String {
    let z = format!("z{bit:#02}");
    let x = format!("x{bit:#02}");
    let y = format!("y{bit:#02}");

    let wire0 = find_expr(registry, &Expr::XOR(x.clone(), y.clone())).unwrap();
    if wire0 != z {
        swap_wire(registry, &wire0, &z);
    }

    return find_expr(registry, &Expr::AND(x.clone(), y.clone())).unwrap();
}

fn full_adder(bit: usize, carry_in: String, registry: &mut HashMap<String, Expr>) -> String {
    let z = format!("z{bit:#02}");
    let x = format!("x{bit:#02}");
    let y = format!("y{bit:#02}");
    let mut carry_in = carry_in;

    let Some(wire1) = find_expr(registry, &Expr::XOR(x.clone(), y.clone())) else {
        return String::new();
    };
    let Some(wire0) = find_expr(registry, &Expr::XOR(wire1.clone(), carry_in.clone())) else {
        return String::new();
    };

    if wire0 != z {
        swap_wire(registry, &wire0, &z);
    }

    match registry.get(&z).unwrap().clone() {
        Expr::XOR(left, right) if left == wire1 && right == carry_in || left == carry_in && right == wire1 => (),
        Expr::XOR(wire, other) | Expr::XOR(other, wire) if other == wire1 => {
            swap_wire(registry, &carry_in, &wire);
            carry_in = wire;
        },
        Expr::XOR(wire, other) | Expr::XOR(other, wire) if other == carry_in => {
            swap_wire(registry, &wire1, &wire);
        },
        _ => panic!("unreachable")
    }

    let wire2 = find_expr(registry, &Expr::AND(wire1.clone(), carry_in.clone())).unwrap();
    let wire3 = find_expr(registry, &Expr::AND(x.clone(), y.clone())).unwrap();
    let carry_out = find_expr(registry, &Expr::OR(wire2.clone(), wire3.clone())).unwrap();

    match registry.get(&carry_out).unwrap().clone() {
        Expr::OR(left, right) if left == wire2 && right == wire3 || left == wire3 && right == wire2 => (),
        Expr::OR(wire, other) | Expr::OR(other, wire) if other == wire2 => {
            swap_wire(registry, &wire3, &wire);
        },
        Expr::OR(wire, other) | Expr::OR(other, wire) if other == wire3 => {
            swap_wire(registry, &wire2, &wire);
        },
        _ => panic!("unreachable")
    }

    return carry_out;
}

fn solve2(registry: &HashMap<String, Expr>) -> String {
    // z[0] = (x[0] XOR y[0])
    // c[0] = (x[0] AND y[0])
    // z[i] = (x[i] XOR y[i]) XOR c[i-1]
    // c[i] = (x[i] AND y[i]) OR ((x[i] XOR y[i]) AND c[i-1])

    let total_bits = registry.keys().filter(|e| e.starts_with('z')).count();
    let mut result = registry.clone();

    let mut carry = half_adder(0, &mut result);
    for i in 1 .. total_bits {
        carry = full_adder(i, carry, &mut result);
    }

    return registry.into_iter()
        .map(|e| (e.1.clone(), e.0.clone()))
        .sorted()
        .map(|e| e.1)
        .zip(result.into_iter().map(|e| (e.1.clone(), e.0.clone())).sorted().map(|e| e.1))
        .filter(|(a, b)| a != b)
        .map(|(a, _)| a)
        .sorted()
        .join(",");
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let expr = parse(&file);
    println!("[1]: {}", solve1(&expr));
    println!("[2]: {}", solve2(&expr));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE1: &str = concat!(
        "x00: 1\n",
        "x01: 0\n",
        "x02: 1\n",
        "x03: 1\n",
        "x04: 0\n",
        "y00: 1\n",
        "y01: 1\n",
        "y02: 1\n",
        "y03: 1\n",
        "y04: 1\n",
        "\n",
        "ntg XOR fgs -> mjb\n",
        "y02 OR x01 -> tnw\n",
        "kwq OR kpj -> z05\n",
        "x00 OR x03 -> fst\n",
        "tgd XOR rvg -> z01\n",
        "vdt OR tnw -> bfw\n",
        "bfw AND frj -> z10\n",
        "ffh OR nrd -> bqk\n",
        "y00 AND y03 -> djm\n",
        "y03 OR y00 -> psh\n",
        "bqk OR frj -> z08\n",
        "tnw OR fst -> frj\n",
        "gnj AND tgd -> z11\n",
        "bfw XOR mjb -> z00\n",
        "x03 OR x00 -> vdt\n",
        "gnj AND wpb -> z02\n",
        "x04 AND y00 -> kjc\n",
        "djm OR pbm -> qhw\n",
        "nrd AND vdt -> hwm\n",
        "kjc AND fst -> rvg\n",
        "y04 OR y02 -> fgs\n",
        "y01 AND x02 -> pbm\n",
        "ntg OR kjc -> kwq\n",
        "psh XOR fgs -> tgd\n",
        "qhw XOR tgd -> z09\n",
        "pbm OR djm -> kpj\n",
        "x03 XOR y03 -> ffh\n",
        "x00 XOR y04 -> ntg\n",
        "bfw OR bqk -> z06\n",
        "nrd XOR fgs -> wpb\n",
        "frj XOR qhw -> z04\n",
        "bqk OR frj -> z07\n",
        "y03 OR x01 -> nrd\n",
        "hwm AND bqk -> z03\n",
        "tgd XOR rvg -> z12\n",
        "tnw OR pbm -> gnj\n",
    );

    static EXAMPLE2: &str = concat!(
        "x00: 0\n",
        "x01: 1\n",
        "x02: 0\n",
        "y00: 0\n",
        "y01: 0\n",
        "y02: 1\n",
        "\n",
        "y00 AND x00 -> bwd\n",
        "x00 XOR y00 -> z01\n",
        "x02 AND y02 -> z02\n",
        "y01 AND x01 -> z02\n",
        "cdh XOR bwd -> z00\n",
        "x01 XOR y01 -> cdh\n",
        "knd OR hsv -> pdq\n",
        "cdh AND bwd -> hsv\n",
        "ctr XOR pdq -> knd\n",
    );

    #[test]
    fn solve1_example() {
        let expr = parse(EXAMPLE1.as_bytes());
        let result = solve1(&expr);
        assert_eq!(result, 2024);
    }

    #[test]
    fn solve2_example() {
        let expr = parse(EXAMPLE2.as_bytes());
        let result = solve2(&expr);
        assert_eq!(result, "knd,z00,z01,z02");
    }
}