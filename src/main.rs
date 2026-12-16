use std::collections::HashMap;
use std::{env, fs::read_to_string};

struct State {
    instruction_idx: usize,
    instructions: Vec<u8>,
    memory: Vec<u8>,
    // bracket at usize matches bracket at usize
    bracket_map: HashMap<usize, usize>,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: app <file path>");
    }
    let text = read_to_string(&args[1]).unwrap();
    println!("{text}");
}

