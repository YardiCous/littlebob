#![allow(dead_code)]
use std::io::{self};
mod attack;
mod bitboard;
mod board;
mod color;
mod genmove;
mod r#move;
mod movefeedback;
mod pieces;
mod square;
fn main() -> io::Result<()> {
    loop {
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                println!("{input}");
            }
            Err(error) => println!("error: {error}"),
        }
    }
}
