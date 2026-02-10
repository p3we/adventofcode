// AOC 2024 Day 17

use std::fs::File;
use std::io::{Read, BufRead, BufReader};
use std::iter::Iterator;

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Copy, Clone)]
enum OpCode {
    ADV,
    BXL,
    BST,
    JNZ,
    BXC,
    OUT,
    BDV,
    CDV,
    NOP(u8)
}

impl From<u8> for OpCode {
    fn from(value: u8) -> Self {
        match value {
            0 => OpCode::ADV,
            1 => OpCode::BXL,
            2 => OpCode::BST,
            3 => OpCode::JNZ,
            4 => OpCode::BXC,
            5 => OpCode::OUT,
            6 => OpCode::BDV,
            7 => OpCode::CDV,
            _ => OpCode::NOP(value),
        }
    }
}

#[derive(Debug, Default, Clone)]
struct Machine {
    registers: [usize; 3],
    pc: usize,
    memory: Vec<u8>,
}

impl Machine {
    fn literal_operand(&self, address: usize) -> usize {
        self.memory[address] as usize
    }

    fn combo_operand(&self, address: usize) -> usize {
        match self.memory[address] {
            value @ 0 .. 4 => value as usize,
            4 => self.registers[0],
            5 => self.registers[1],
            6 => self.registers[2],
            _ => panic!("invalid operand"),
        }
    }

    fn step(&mut self) -> Option<u8> {
        let Some(&op) = self.memory.get(self.pc) else {
            return None;
        };

        match op.into() {
            OpCode::ADV => {
                let denominator = 2_isize.pow(self.combo_operand(self.pc + 1) as u32);
                self.registers[0] = self.registers[0] / denominator as usize;
                self.pc += 2;
                None
            },
            OpCode::BXL => {
                self.registers[1] = self.registers[1] ^ self.literal_operand(self.pc + 1);
                self.pc += 2;
                None
            },
            OpCode::BST => {
                self.registers[1] = self.combo_operand(self.pc + 1).rem_euclid(8);
                self.pc += 2;
                None
            },
            OpCode::JNZ => {
                let address = self.literal_operand(self.pc + 1);
                if self.registers[0] > 0 {
                    self.pc = address as usize;
                } else {
                    self.pc += 2;
                }
                None
            },
            OpCode::BXC => {
                self.registers[1] = self.registers[1] ^ self.registers[2];
                self.pc += 2; // ignores operand
                None
            },
            OpCode::OUT => {
                let result = self.combo_operand(self.pc + 1).rem_euclid(8) as u8;
                self.pc += 2;
                Some(result)
            },
            OpCode::BDV => {
                let denominator = 2_isize.pow(self.combo_operand(self.pc + 1) as u32);
                self.registers[1] = self.registers[0] / denominator as usize;
                self.pc += 2;
                None
            },
            OpCode::CDV => {
                let denominator = 2_isize.pow(self.combo_operand(self.pc + 1) as u32);
                self.registers[2] = self.registers[0] / denominator as usize;
                self.pc += 2;
                None
            },
            OpCode::NOP(_) => {
                panic!("invalid opcode: {op}")
            }
        }
    }
}

impl Iterator for Machine {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.pc >= self.memory.len() {
                break None;
            }

            if let Some(output) = self.step() {
                break Some(output)
            }
        }
    }
}

fn parse(stream: impl Read) -> Machine {
    let file = BufReader::new(stream);

    let mut machine = Machine::default();
    let mut lines = file.lines().into_iter().map(|data| data.unwrap());

    for line in lines.by_ref().take_while(|line| !line.is_empty()) {
        let parts: Vec<&str> = line.split(':').map(|part| part.trim()).collect();
        match parts.as_slice() {
            ["Register A", value] => machine.registers[0] = value.parse().unwrap(),
            ["Register B", value] => machine.registers[1] = value.parse().unwrap(),
            ["Register C", value] => machine.registers[2] = value.parse().unwrap(),
            _ => panic!("invalid register"),
        }
    }

    for line in lines.by_ref().skip_while(|line| line.is_empty()) {
        let parts: Vec<&str> = line.split(':').map(|part| part.trim()).collect();
        match parts.as_slice() {
            ["Program", value] => {
                machine.memory = value.split(',').map(|part| part.parse().unwrap()).collect()
            },
            _ => panic!("invalid attribute"),
        }
    }

    return machine;
}

fn solve1(machine: &Machine) -> String {
    let machine = machine.clone();
    let result: Vec<String> = machine.into_iter().map(|e| e.to_string()).collect();
    return result.join(",")
}

fn reverse(machine: &mut Machine, program: &Vec<u8>, i: usize, initial: usize) -> usize {
    if i == 0 {
        return initial;
    }

    for a in 0 .. 8 {
        let reg_a = (initial << 3) | a;

        machine.registers[0] = reg_a;
        machine.pc = 0;

        if let Some(out) = machine.next() && out == program[i -1] {
            let result = reverse(machine, program, i - 1, reg_a);

            if result < usize::MAX {
                return result;
            }
        }
    }

    return usize::MAX;
}

fn solve2(machine: &Machine) -> usize {
    let program = machine.memory.clone();
    let mut machine = machine.clone();

    return reverse(&mut machine, &program, program.len(), 0);
}

fn main() {
    let filename = std::env::args().nth(1).expect("filename");
    let file = File::open(filename).expect("filename is accessible");

    let machine = parse(&file);
    println!("[1]: {}", solve1(&machine));
    println!("[2]: {}", solve2(&machine));
}

#[cfg(test)]
mod test {
    use super::*;

    static EXAMPLE1: &str = concat!(
        "Register A: 729\n",
        "Register B: 0\n",
        "Register C: 0\n",
        "\n",
        "Program: 0,1,5,4,3,0\n",
    );

    static EXAMPLE2: &str = concat!(
        "Register A: 2024\n",
        "Register B: 0\n",
        "Register C: 0\n",
        "\n",
        "Program: 0,3,5,4,3,0\n",
    );

    #[test]
    fn solve1_example() {
        let machine = parse(EXAMPLE1.as_bytes());
        let result = solve1(&machine);
        assert_eq!(result, "4,6,3,5,6,3,5,2,1,0")
    }

    #[test]
    fn solve2_example() {
        let machine = parse(EXAMPLE2.as_bytes());
        let result = solve2(&machine);
        assert_eq!(result, 117440)
    }
}