use std::{env, fs::read_to_string};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: app <file path>");
    }
    let text = read_to_string(&args[1]).unwrap();
    println!("{text}");
}
