use crate::{board::Board, color::Color, pieces::Piece, square::Square};

impl Board {
    pub fn generate_legal_moves(&self) -> Self {
        todo!();
        // First loop through each Bitboard, determine each piece attacking squares,
        // from there take those and put inside a lookup table for O(1) lookup for input
        // what determines to be false is king in check, and either ally is occupying space or piece
        // in check
    }
    pub fn is_king_in_check(&self, color: Color) -> bool {
        let king_square = Square::new(self.get_king_position(color));
        let (kx, ky) = (
            king_square.get_rank().index(),
            king_square.get_file().index(),
        );
        let direction_vectors = Piece::get_vectors(Piece::King, color);
        let oppo = color.flip();

        for (dx, dy) in direction_vectors {
            let diagonal = *dx != 0 && *dy != 0;
            for scalar in 1..8i8 {
                let nx = kx as i8 + dx * scalar;
                let ny = ky as i8 + dy * scalar;
                if !(0..8).contains(&nx) || !(0..8).contains(&ny) {
                    break;
                }

                let square = Square::new((nx * 8 + ny) as u8);
                let Some((piece_color, piece)) = self.piece_at(square) else {
                    continue;
                };
                if piece_color == oppo {
                    let attacks = match piece {
                        Piece::Queen => true,
                        Piece::Rook => !diagonal,
                        Piece::Bishop => diagonal,
                        Piece::Pawn => {
                            scalar == 1
                                && diagonal
                                && *dx == if color == Color::White { 1 } else { -1 }
                        }
                        Piece::King => scalar == 1,
                        Piece::Knight => false,
                    };

                    if attacks {
                        return true;
                    }
                }
                break;
            }
        }
        for (dx, dy) in &Piece::KNIGHT_VECTORS {
            let (x, y) = (dx + kx as i8, dy + ky as i8);
            if !(0..8).contains(&x) || !(0..8).contains(&y) {
                continue;
            }
            let square = (x * 8 + y) as u8;
            if self.piece_at(Square::new(square)) == Some((oppo, Piece::Knight)) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_if_king_in_check() {
        let mut test_board = Board::new();
        test_board.change_king_position(4, Color::White);
        assert!(!test_board.is_king_in_check(Color::White));

        test_board.change_king_position(49, Color::White);
        assert!(test_board.is_king_in_check(Color::White));
    }
    #[test]
    fn debug_pieces() {
        let b = Board::new();
        eprintln!("White.flip() = {:?}", Color::White.flip());
        eprintln!("d8 = {:?}", b.piece_at(Square::D8));
        eprintln!("e8 = {:?}", b.piece_at(Square::E8));
        eprintln!("e1 = {:?}", b.piece_at(Square::E1));
        eprintln!(
            "bit 59 set in black queen bb = {}",
            b.pieces[1][Piece::Queen.index() as usize].check_if_bit_set(59)
        );
    }
}
