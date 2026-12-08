use crate::{
    bitboard::Bitboard,
    board::Board,
    castling::CastlingSide,
    color::Color,
    pieces::Piece,
    square::{File, Rank},
};

impl Board {
    pub fn empty() -> Self {
        Board {
            pieces: [[Bitboard::default(); 6]; 2], // all zeros
            current_color: Color::White,
            castling_rights: 0,
            enpassant_square: None,
            king_position: [0; 2], // or however you store it; from_fen sets the real squares
            move_counter: 1,
        }
    }
    pub fn from_fen(fen: &str) -> Option<Board> {
        let mut parts = fen.split_whitespace();
        let mut board = Board::empty(); // all bitboards zero, no rights, etc.

        // 1. pieces: ranks 8 → 1, files a → h, '/' between ranks
        let placement = parts.next()?;
        for (i, row) in placement.split('/').enumerate() {
            let rank = 7 - i as u8;
            let mut file = 0u8;
            for c in row.chars() {
                if let Some(n) = c.to_digit(10) {
                    file += n as u8; // skip empty squares
                } else {
                    let color = if c.is_uppercase() {
                        Color::White
                    } else {
                        Color::Black
                    };
                    let piece = match c.to_ascii_lowercase() {
                        'p' => Piece::Pawn,
                        'n' => Piece::Knight,
                        'b' => Piece::Bishop,
                        'r' => Piece::Rook,
                        'q' => Piece::Queen,
                        'k' => Piece::King,
                        _ => return None,
                    };
                    let sq = rank * 8 + file;
                    board.pieces[color.index() as usize][piece.index() as usize].set_bit(sq);
                    if piece == Piece::King {
                        board.change_king_position(sq, color);
                    }
                    file += 1;
                }
            }
        }

        // 2. side to move
        board.current_color = match parts.next()? {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return None,
        };

        // 3. castling: "KQkq", any subset, or "-"
        let mut rights = 0u8;
        for c in parts.next()?.chars() {
            rights |= match c {
                'K' => 1 << CastlingSide::WhiteKing.index(),
                'Q' => 1 << CastlingSide::WhiteQueen.index(),
                'k' => 1 << CastlingSide::BlackKing.index(),
                'q' => 1 << CastlingSide::BlackQueen.index(),
                '-' => 0,
                _ => return None,
            };
        }
        board.set_castling_rights(rights);

        // 4. en passant: "e3" or "-"
        let ep = parts.next()?;
        if ep != "-" {
            let mut ch = ep.chars();
            let f = File::from_char(ch.next()?)?;
            let r = Rank::from_char(ch.next()?)?;
            board.set_enpassant_sqaure(r.index() * 8 + f.index());
        }

        // 5–6. halfmove clock and fullmove number (optional in many test FENs)
        // board.halfmove = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        // board.fullmove = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);

        Some(board)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn check(fen: &str, expected: &[u64]) {
        let board = Board::from_fen(fen).expect("invalid FEN");
        for (i, &want) in expected.iter().enumerate() {
            let depth = i as u32 + 1;
            let got = board.clone().perft(depth);
            assert_eq!(got, want, "depth {depth} for {fen}");
        }
    }

    #[test]
    fn perft_startpos_fen() {
        check(
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            &[20, 400, 8_902, 197_281],
        );
    }

    #[test]
    fn perft_kiwipete() {
        check(
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            &[48, 2_039, 97_862, 4_085_603],
        );
    }

    #[test]
    fn perft_position3() {
        check(
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            &[14, 191, 2_812, 43_238, 674_624],
        );
    }
}
