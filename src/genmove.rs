use crate::{board::Board, pieces::Piece};

impl Board {
    pub fn generate_legal_moves(&self) -> Self {
        todo!();
        // First loop through each Bitboard, determine each piece attacking squares,
        // from there take those and put inside a lookup table for O(1) lookup for input
        // what determines to be false is king in check, and either ally is occupying space or piece
        // in check
    }
    pub fn is_king_in_check(&self) -> bool {
        let king_position = self.get_king_position();
        let current_color = self.get_current_color();
        let direction_vectors = Piece::get_vectors(Piece::King, current_color);
        let current_color_index = current_color.index();

        for scalar in 1..8i8 {
            for (dx, dy) in direction_vectors {
                let x = scalar * 8 * dx + scalar * dy;
                let square: i8 = king_position as i8 + x;
                if !(0..=63).contains(&square) {
                    break;
                }
                for piece_index in 0..6 {
                    if self.pieces[(1 - current_color_index) as usize][piece_index as usize]
                        .check_if_bit_set(square as u8)
                    {
                        let opponent_piece: Piece = Piece::get_piece(piece_index);
                        let opponent_direction_vectors =
                            opponent_piece.get_vectors(current_color.flip());

                        if opponent_piece == Piece::King
                            || opponent_piece == Piece::Pawn && scalar >= 2
                        {
                            continue;
                        }
                        for (ox, oy) in opponent_direction_vectors {
                            if -ox == *dx && -oy == *dy {
                                return true;
                            }
                        }
                    }
                }
                for piece_index in 0..6 {
                    if self.pieces[current_color_index as usize][piece_index as usize]
                        .check_if_bit_set(square as u8)
                    {
                        break;
                    }
                }
            }
        }
        for (dx, dy) in &Piece::KNIGHT_VECTORS {
            todo!()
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
        test_board.change_king_position(36);
        assert!(!test_board.is_king_in_check());

        test_board.change_king_position(4);
        assert!(test_board.is_king_in_check());
    }
}
