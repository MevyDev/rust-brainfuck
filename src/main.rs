use std::{env, fs::read_to_string};

fn find_matching_brackets(instructions: &mut [Instruction]) -> Result<(), ()> {
    use Instruction::*;
    let mut stack: Vec<usize> = Vec::new();
    for i in 0..instructions.len() {
        let b = instructions[i];
        match b {
            Open(_) => stack.push(i),
            Close(_) => {
                if let Some(j) = stack.pop() {
                    instructions[i] = Close(j as u32);
                    instructions[j] = Open(i as u32);
                } else {
                    return Err(());
                }
            }
            _ => continue,
        }
    }
    if !stack.is_empty() { Err(()) } else { Ok(()) }
}

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Open(u32),
    Close(u32),
    Add(u8),
    Shift(i32),
    Print,
    Input,
}

impl Instruction {
    fn from_byte(b: u8) -> Option<Self> {
        use Instruction::*;
        match b {
            b'[' => Some(Open(0xffff_ffff)),
            b']' => Some(Close(0xffff_ffff)),
            b'>' => Some(Shift(1)),
            b'<' => Some(Shift(-1)),
            b'+' => Some(Add(1)),
            b'-' => Some(Add(255)),
            b'.' => Some(Print),
            b',' => Some(Input),
            _ => None,
        }
    }
}

fn instruction_optimize(instructions: &[Instruction]) -> Vec<Instruction> {
    use Instruction::*;
    if instructions.is_empty() {
        return Vec::new();
    }
    let instructions: Vec<Instruction> = instructions.to_vec();

    let mut res: Vec<Instruction> = Vec::new();
    res.push(instructions[0]);
    for ins in instructions[1..].iter() {
        match (res.last().unwrap(), *ins) {
            (Add(x), Add(y)) => *res.last_mut().unwrap() = Add(x.wrapping_add(y)),
            (Shift(x), Shift(y)) => *res.last_mut().unwrap() = Shift(x.wrapping_add(y)),
            _ => res.push(*ins),
        }
    }

    let res: Vec<Instruction> = res
        .iter()
        .copied()
        .filter(|x| !matches!(x, Add(0) | Shift(0)))
        .collect();

    res
}

#[derive(Debug)]
struct State {
    instruction_idx: u32,
    instructions: Vec<Instruction>,
    memory: Vec<u8>,
    memory_idx: i32,
}

impl State {
    fn new(instructions: &str) -> Result<Self, ()> {
        let instructions: Vec<Instruction> = instructions
            .bytes()
            .map(Instruction::from_byte)
            .filter(|x| x.is_some())
            .map(|x| x.unwrap())
            .collect();
        let mut instructions = instruction_optimize(&instructions);
        find_matching_brackets(&mut instructions)?;
        Ok(State {
            instruction_idx: 0,
            instructions,
            memory: vec![0; 1],
            memory_idx: 0,
        })
    }
    fn execute_next(&mut self) -> bool {
        if self.instruction_idx as usize >= self.instructions.len() {
            return false;
        }
        use Instruction::*;

        match self.instructions[self.instruction_idx as usize] {
            Open(p) => {
                if self.memory[self.memory_idx as usize] == 0 {
                    self.instruction_idx = p;
                }
            }
            Close(p) => {
                if self.memory[self.memory_idx as usize] != 0 {
                    self.instruction_idx = p;
                }
            }
            Add(x) => {
                self.memory[self.memory_idx as usize] =
                    self.memory[self.memory_idx as usize].wrapping_add(x)
            }
            Shift(x) => {
                self.memory_idx += x;
                if self.memory_idx >= self.memory.len() as i32 {
                    self.memory.resize(self.memory_idx as usize + 1, 0);
                }
            }
            Print => {
                print!("{}", self.memory[self.memory_idx as usize] as char)
            }
            Input => todo!(),
        }

        self.instruction_idx += 1;

        true
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: app <file path>");
    }
    let text = read_to_string(&args[1]).unwrap();

    let mut state = State::new(&text).unwrap();
    while state.execute_next() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn bracket_matching_no_depth() {
    //     let s: Vec<u8> = "jsflkjsdln[2342344sdfsf]32423[sdfjslkdfj sdflsj   \nj ] []"
    //         .bytes()
    //         .collect();
    //     let r = find_matching_brackets(&s).unwrap();
    //
    //     assert_eq!(r[&10], 23);
    //     assert_eq!(r[&23], 10);
    //
    //     assert_eq!(r[&29], 53);
    //     assert_eq!(r[&53], 29);
    //
    //     assert_eq!(r[&55], 56);
    //     assert_eq!(r[&56], 55);
    // }
    //
    // #[test]
    // fn bracket_matching_depth() {
    //     let s: Vec<u8> = "[[[[[][]][]]]]".bytes().collect();
    //     let r = find_matching_brackets(&s).unwrap();
    //
    //     assert_eq!(r[&0], 13);
    //     assert_eq!(r[&13], 0);
    //     assert_eq!(r[&1], 12);
    //     assert_eq!(r[&12], 1);
    //     assert_eq!(r[&2], 11);
    //     assert_eq!(r[&11], 2);
    //     assert_eq!(r[&3], 8);
    //     assert_eq!(r[&8], 3);
    //     assert_eq!(r[&4], 5);
    //     assert_eq!(r[&5], 4);
    // }
}
