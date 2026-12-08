#![allow(dead_code)]
use std::io::{self};

use crate::{board::Board, r#move::Move};
mod attack;
mod bitboard;
mod board;
mod castling;
mod color;
mod fen;
mod genmove;
mod r#move;
mod movefeedback;
mod perft;
mod pieces;
mod square;
fn main() -> io::Result<()> {
    let mut board = Board::new();
    loop {
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                let color = board.get_current_color();
                let input_move = input.trim();
                let all_legal_moves: Vec<Move> =
                    board.generate_legal_moves(board.get_current_color());
                if all_legal_moves.is_empty() {
                    if board.is_king_in_check(color) {
                        println!("Checkmate,{:?} wins", color.flip());
                    } else {
                        println!("Stalemate, Draw");
                    }
                    break;
                }
                let chosen = all_legal_moves.iter().find(|m| m.to_uci() == input_move);
                match chosen {
                    Some(&m) => board.play_move(m),
                    None => println!("Not a legal move: {input_move}"),
                }
            }
            Err(error) => println!("error: {error}"),
        }
    }
    Ok(())
}
