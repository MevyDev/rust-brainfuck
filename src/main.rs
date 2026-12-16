use std::collections::HashMap;
use std::{env, fs::read_to_string};

fn find_matching_brackets(instructions: &[u8]) -> Result<HashMap<usize, usize>, ()> {
    let mut stack: Vec<usize> = Vec::new();
    let mut res: HashMap<usize, usize> = HashMap::new();
    for (i, b) in instructions.iter().enumerate() {
        match b {
            b'[' => stack.push(i),
            b']' => {
                if let Some(matching) = stack.pop() {
                    res.insert(matching, i);
                    res.insert(i, matching);
                } else {
                    return Err(());
                }
            }
            _ => continue,
        }
    }
    if !stack.is_empty() { Err(()) } else { Ok(res) }
}

#[derive(Debug)]
struct State {
    instruction_idx: usize,
    instructions: Vec<u8>,
    memory: Vec<u8>,
    memory_idx: usize,
    // bracket at usize matches bracket at usize
    bracket_map: HashMap<usize, usize>,
}

impl State {
    fn new(instructions: &str) -> Result<Self, ()> {
        let instructions: Vec<u8> = instructions.bytes().collect();
        let bracket_map = find_matching_brackets(&instructions)?;
        Ok(State {
            instruction_idx: 0,
            instructions,
            memory: vec![0; 1],
            memory_idx: 0,
            bracket_map,
        })
    }
    // returns true if there's an instruction to execute
    fn skip_whitespace(&mut self) -> bool {
        while !matches!(
            self.instructions[self.instruction_idx],
            b'[' | b']' | b'+' | b'-' | b'>' | b'<' | b'.' | b','
        ) {
            self.instruction_idx += 1;
            if self.instructions.len() <= self.instruction_idx {
                return false;
            }
        }
        true
    }

    fn execute_next(&mut self) -> bool {
        if !self.skip_whitespace() {
            return false;
        }

        match self.instructions[self.instruction_idx] {
            b'[' => {
                if self.memory[self.memory_idx] == 0 {
                    self.instruction_idx = self.bracket_map[&self.instruction_idx];
                }
            }
            b']' => {
                if self.memory[self.memory_idx] != 0 {
                    self.instruction_idx = self.bracket_map[&self.instruction_idx];
                }
            }
            b'+' => self.memory[self.memory_idx] = self.memory[self.memory_idx].wrapping_add(1),
            b'-' => self.memory[self.memory_idx] = self.memory[self.memory_idx].wrapping_sub(1),
            b'>' => {
                self.memory_idx += 1;
                if self.memory_idx == self.memory.len() {
                    self.memory.push(0)
                }
            }
            b'<' => {
                assert_ne!(self.memory_idx, 0);
                self.memory_idx -= 1;
            }
            b'.' => {
                print!("{}", self.memory[self.memory_idx] as char)
            }
            b',' => todo!(),
            _ => unreachable!(),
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

    #[test]
    fn bracket_matching_no_depth() {
        let s: Vec<u8> = "jsflkjsdln[2342344sdfsf]32423[sdfjslkdfj sdflsj   \nj ] []"
            .bytes()
            .collect();
        let r = find_matching_brackets(&s).unwrap();

        assert_eq!(r[&10], 23);
        assert_eq!(r[&23], 10);

        assert_eq!(r[&29], 53);
        assert_eq!(r[&53], 29);

        assert_eq!(r[&55], 56);
        assert_eq!(r[&56], 55);
    }

    #[test]
    fn bracket_matching_depth() {
        let s: Vec<u8> = "[[[[[][]][]]]]".bytes().collect();
        let r = find_matching_brackets(&s).unwrap();

        assert_eq!(r[&0], 13);
        assert_eq!(r[&13], 0);
        assert_eq!(r[&1], 12);
        assert_eq!(r[&12], 1);
        assert_eq!(r[&2], 11);
        assert_eq!(r[&11], 2);
        assert_eq!(r[&3], 8);
        assert_eq!(r[&8], 3);
        assert_eq!(r[&4], 5);
        assert_eq!(r[&5], 4);
    }
}
