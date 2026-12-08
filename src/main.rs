use std::io::{self, BufRead, Write};

use crate::{board::Board, color::Color};
use std::time::Duration;
mod bitboard;
mod board;
mod castling;
mod color;
mod fen;
mod genmove;
mod r#move;
mod perft;
mod pieces;
mod search;
mod square;
fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("play") {
        play_terminal()
    } else {
        uci_loop()
    }
}
fn uci_loop() -> io::Result<()> {
    let mut board = Board::new();
    let stdin = io::stdin();
    let mut out = io::stdout();

    for line in stdin.lock().lines() {
        let line = line?;
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let Some(&cmd) = tokens.first() else { continue };

        match cmd {
            "uci" => {
                writeln!(out, "id name littlebob")?;
                writeln!(out, "id author yardicous")?;
                writeln!(out, "uciok")?;
            }
            "isready" => writeln!(out, "readyok")?,
            "ucinewgame" => board = Board::new(),
            "position" => {
                if let Some(b) = parse_position(&tokens[1..]) {
                    board = b;
                }
            }
            "go" => {
                let color = board.get_current_color();
                let (budget, max_depth) = parse_go(&tokens, color);
                match board.search(budget, max_depth) {
                    Some(m) => writeln!(out, "bestmove {}", m.to_uci())?,
                    None => writeln!(out, "bestmove 0000")?,
                }
            }
            "quit" => break,
            _ => {}
        }
        out.flush()?;
    }
    Ok(())
}

fn parse_position(tokens: &[&str]) -> Option<Board> {
    let mut board;
    let rest;

    match *tokens.first()? {
        "startpos" => {
            board = Board::new();
            rest = &tokens[1..];
        }
        "fen" => {
            let end = tokens
                .iter()
                .position(|&t| t == "moves")
                .unwrap_or(tokens.len());
            board = Board::from_fen(&tokens[1..end].join(" "))?;
            rest = &tokens[end..];
        }
        _ => return None,
    }

    if rest.first() == Some(&"moves") {
        for uci in &rest[1..] {
            let color = board.get_current_color();
            let m = board
                .generate_legal_moves(color)
                .into_iter()
                .find(|m| m.to_uci() == *uci)?;
            board.play_move(m);
        }
    }
    Some(board)
}
fn parse_go(tokens: &[&str], color: Color) -> (Duration, u32) {
    let get = |name: &str| -> Option<u64> {
        tokens
            .iter()
            .position(|&t| t == name)
            .and_then(|i| tokens.get(i + 1))
            .and_then(|v| v.parse().ok())
    };

    let max_depth = get("depth").map(|d| d as u32).unwrap_or(64);

    if let Some(ms) = get("movetime") {
        return (Duration::from_millis(ms.saturating_sub(20)), max_depth);
    }

    let (time, inc) = match color {
        Color::White => (get("wtime"), get("winc").unwrap_or(0)),
        Color::Black => (get("btime"), get("binc").unwrap_or(0)),
    };

    match time {
        Some(remaining) => {
            let budget = (remaining / 30 + inc * 3 / 4)
                .min(remaining / 2)
                .saturating_sub(50)
                .max(10);
            (Duration::from_millis(budget), max_depth)
        }
        None => (Duration::from_secs(3600), max_depth),
    }
}
fn play_terminal() -> io::Result<()> {
    let mut board = Board::new();
    let human = Color::White;
    let stdin = io::stdin();

    loop {
        println!("{board}");
        let color = board.get_current_color();
        let legal = board.generate_legal_moves(color);

        if legal.is_empty() {
            if board.is_king_in_check(color) {
                println!("Checkmate. {:?} wins.", color.flip());
            } else {
                println!("Stalemate.");
            }
            break;
        }

        if color == human {
            print!("Your move: ");
            io::stdout().flush()?;
            let mut input = String::new();
            if stdin.read_line(&mut input)? == 0 {
                break;
            }
            let input = input.trim();
            match legal.iter().find(|m| m.to_uci() == input) {
                Some(&m) => board.play_move(m),
                None => println!("Not a legal move: {input}"),
            }
        } else {
            let m = board.search(Duration::from_secs(2), 64).unwrap(); // safe: legal isn't empty
            println!("Engine plays: {}", m.to_uci());
            board.play_move(m);
        }
    }
    Ok(())
}
