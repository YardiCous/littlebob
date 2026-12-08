use crate::{
    bitboard::Bitboard,
    board::Board,
    castling::CastlingSide,
    color::Color,
    r#move::{Move, MoveKind},
    pieces::Piece,
    square::{Rank, Square},
};

impl Board {
    pub fn generate_legal_moves(&mut self, color: Color) -> Vec<Move> {
        let mut all_moves: Vec<Move> = Vec::new();
        let color_index: usize = color.index() as usize;
        let enemy_color_index: usize = color.flip().index() as usize;
        for piece_index in 0..6usize {
            let current_piece_board: Bitboard = self.pieces[color_index][piece_index];
            let current_piece: Piece = Piece::get_piece(piece_index as u8);
            let piece_vectors = Piece::get_vectors(current_piece, color);
            for square in 0..=63 {
                if current_piece_board.check_if_bit_set(square) {
                    let current_square = Square::new(square);
                    let (x, y) = (
                        current_square.get_rank().index(),
                        current_square.get_file().index(),
                    );
                    match current_piece {
                        Piece::Pawn => {
                            // Pawns can have multiple captures, EnPassant, Sideways along with
                            // Twosquare moves and Onesquare moves
                            let move_vectors: [(i8, i8); 1] = if color == Color::White {
                                [(1, 0)]
                            } else {
                                [(-1, 0)]
                            };
                            for (dx, dy) in piece_vectors {
                                let (nx, ny) = (x as i8 + dx, y as i8 + dy);
                                if !Self::bound_check(nx, ny) {
                                    continue;
                                }
                                let new_square = (nx * 8 + ny) as u8;
                                for enemy_index in 0..6usize {
                                    if self.pieces[enemy_color_index][enemy_index]
                                        .check_if_bit_set(new_square)
                                    {
                                        self.piece_move(current_piece, color, square, new_square);
                                        self.pieces[enemy_color_index][enemy_index]
                                            .clear_bit(new_square);
                                        let legal = !self.is_king_in_check(color);
                                        self.piece_move(current_piece, color, new_square, square);
                                        self.pieces[enemy_color_index][enemy_index]
                                            .set_bit(new_square);
                                        if legal {
                                            let promotion_rank = if color == Color::White {
                                                Rank::PROMOTION_RANK_WHITE
                                            } else {
                                                Rank::PROMOTION_RANK_BLACK
                                            };
                                            let new_square_rank =
                                                Square::new(new_square).get_rank();
                                            if promotion_rank == new_square_rank {
                                                for p in [
                                                    Piece::Queen,
                                                    Piece::Rook,
                                                    Piece::Bishop,
                                                    Piece::Knight,
                                                ] {
                                                    Self::add_to_all_moves(
                                                        &mut all_moves,
                                                        square,
                                                        new_square,
                                                        MoveKind::Promotion(p),
                                                    );
                                                }
                                            } else {
                                                Self::add_to_all_moves(
                                                    &mut all_moves,
                                                    square,
                                                    new_square,
                                                    MoveKind::Capture,
                                                );
                                            }
                                        }
                                        break;
                                    }
                                }
                                if let Some(enpassant_square) = self.get_enpassant_square()
                                    && enpassant_square == new_square
                                {
                                    self.piece_move(current_piece, color, square, new_square);
                                    let enemy_square = if color == Color::White {
                                        new_square - 8
                                    } else {
                                        new_square + 8
                                    };
                                    let pawn_index: usize = Piece::Pawn.index() as usize;
                                    self.pieces[enemy_color_index][pawn_index]
                                        .clear_bit(enemy_square);
                                    let legal = !self.is_king_in_check(color);

                                    self.piece_move(current_piece, color, new_square, square);
                                    self.pieces[enemy_color_index][pawn_index]
                                        .set_bit(enemy_square);
                                    if legal {
                                        Self::add_to_all_moves(
                                            &mut all_moves,
                                            square,
                                            new_square,
                                            MoveKind::EnPassant,
                                        );
                                    }
                                }
                            }
                            for (dx, dy) in &move_vectors {
                                let (nx, ny) = (x as i8 + dx, y as i8 + dy);
                                if !Self::bound_check(nx, ny) {
                                    continue;
                                }
                                let new_square = (nx * 8 + ny) as u8;
                                let mut good = true;
                                for i in 0..2 {
                                    for j in 0..6 {
                                        if self.pieces[i][j].check_if_bit_set(new_square) {
                                            good = false;
                                        }
                                    }
                                }
                                if good && self.legal_move(current_piece, square, new_square, color)
                                {
                                    let promotion_rank = if color == Color::White {
                                        Rank::PROMOTION_RANK_WHITE
                                    } else {
                                        Rank::PROMOTION_RANK_BLACK
                                    };
                                    let to_rank = Square::new(new_square).get_rank();
                                    if promotion_rank == to_rank {
                                        for p in [
                                            Piece::Queen,
                                            Piece::Rook,
                                            Piece::Bishop,
                                            Piece::Knight,
                                        ] {
                                            Self::add_to_all_moves(
                                                &mut all_moves,
                                                square,
                                                new_square,
                                                MoveKind::Promotion(p),
                                            );
                                        }
                                    } else {
                                        Self::add_to_all_moves(
                                            &mut all_moves,
                                            square,
                                            new_square,
                                            MoveKind::Quiet,
                                        );
                                    }
                                }
                            }

                            let allowed_two_push_rank: Rank = if Color::White == color {
                                Rank::TWO_PUSH_RANK_WHITE
                            } else {
                                Rank::TWO_PUSH_RANK_BLACK
                            };
                            if current_square.get_rank() == allowed_two_push_rank {
                                for (dx, dy) in &move_vectors {
                                    let mut good = true;
                                    for scalar in 1..=2 {
                                        let (nx, ny) = (x as i8 + dx * scalar, y as i8 + dy);
                                        if !Self::bound_check(nx, ny) {
                                            continue;
                                        }
                                        let new_square = (nx * 8 + ny) as u8;
                                        for i in 0..2 {
                                            for j in 0..6 {
                                                if self.pieces[i][j].check_if_bit_set(new_square) {
                                                    good = false;
                                                }
                                            }
                                        }
                                    }
                                    if good {
                                        let new_square = (square as i8 + dx * 16) as u8;
                                        // this should never run, if it does then bad things will
                                        // happen
                                        assert!((0..64).contains(&new_square));

                                        if self.legal_move(current_piece, square, new_square, color)
                                        {
                                            Self::add_to_all_moves(
                                                &mut all_moves,
                                                square,
                                                new_square,
                                                MoveKind::DoublePawnPush,
                                            );
                                            // let enpassant_square = (square as i8 + dx * 8) as u8;
                                            // self.set_enpassant_sqaure(enpassant_square);
                                        }
                                    }
                                }
                            }
                        }
                        // Since Knight and King moves are not bound by a scale
                        // Can be grouped together
                        Piece::Knight | Piece::King => {
                            for (dx, dy) in piece_vectors {
                                let nx = x as i8 + dx;
                                let ny = y as i8 + dy;
                                if !Self::bound_check(nx, ny) {
                                    continue;
                                }
                                let attack_square = (nx * 8 + ny) as u8;
                                let mut move_flag = true;
                                for second_piece_index in 0..6usize {
                                    if self.pieces[color_index][second_piece_index]
                                        .check_if_bit_set(attack_square)
                                    {
                                        move_flag = false;
                                    }
                                }
                                if move_flag {
                                    self.piece_move(current_piece, color, square, attack_square);
                                    let mut attacked_piece: Option<usize> = None;
                                    for enemy_piece_index in 0..6usize {
                                        if self.pieces[enemy_color_index][enemy_piece_index]
                                            .check_if_bit_set(attack_square)
                                        {
                                            self.pieces[enemy_color_index][enemy_piece_index]
                                                .clear_bit(attack_square);
                                            attacked_piece = Some(enemy_piece_index);
                                            break;
                                        }
                                    }
                                    if current_piece == Piece::King {
                                        self.change_king_position(attack_square, color);
                                    }
                                    let legal = !self.is_king_in_check(color);
                                    if let Some(p) = attacked_piece {
                                        self.pieces[enemy_color_index][p].set_bit(attack_square);
                                    }
                                    self.piece_move(current_piece, color, attack_square, square);
                                    if current_piece == Piece::King {
                                        self.change_king_position(square, color);
                                    }
                                    if legal {
                                        let move_kind = match attacked_piece {
                                            Some(_) => MoveKind::Capture,
                                            None => MoveKind::Quiet,
                                        };
                                        Self::add_to_all_moves(
                                            &mut all_moves,
                                            square,
                                            attack_square,
                                            move_kind,
                                        );
                                    }
                                }
                            }
                        }
                        _ => {
                            for (dx, dy) in piece_vectors {
                                for scalar in 1..8 {
                                    let nx = x as i8 + dx * scalar;
                                    let ny = y as i8 + dy * scalar;
                                    if !Self::bound_check(nx, ny) {
                                        break;
                                    }
                                    let attack_square = (nx * 8 + ny) as u8;
                                    if (0..6).any(|p| {
                                        self.pieces[color_index][p].check_if_bit_set(attack_square)
                                    }) {
                                        break;
                                    }

                                    self.piece_move(current_piece, color, square, attack_square);
                                    let mut attacked_piece: Option<usize> = None;
                                    for enemy_piece_index in 0..6usize {
                                        if self.pieces[enemy_color_index][enemy_piece_index]
                                            .check_if_bit_set(attack_square)
                                        {
                                            self.pieces[enemy_color_index][enemy_piece_index]
                                                .clear_bit(attack_square);
                                            attacked_piece = Some(enemy_piece_index);
                                            break;
                                        }
                                    }
                                    let legal = !self.is_king_in_check(color);
                                    if let Some(p) = attacked_piece {
                                        self.pieces[enemy_color_index][p].set_bit(attack_square);
                                    }
                                    self.piece_move(current_piece, color, attack_square, square);
                                    if legal {
                                        let move_kind = match attacked_piece {
                                            Some(_) => MoveKind::Capture,
                                            None => MoveKind::Quiet,
                                        };
                                        Self::add_to_all_moves(
                                            &mut all_moves,
                                            square,
                                            attack_square,
                                            move_kind,
                                        );
                                    }
                                    if attacked_piece.is_some() {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let (king_side, queen_side) = CastlingSide::get_castlingside_based_on_color(color);
        for side in [king_side, queen_side] {
            if self.castling_move_valid(side) {
                let (x, y) = Self::CASTLE_POSITION_ALL[side.index() as usize];
                let move_kind = match side {
                    CastlingSide::WhiteQueen | CastlingSide::BlackQueen => MoveKind::QueenCastle,
                    CastlingSide::WhiteKing | CastlingSide::BlackKing => MoveKind::KingCastle,
                };
                Self::add_to_all_moves(&mut all_moves, x, y, move_kind);
            }
        }

        all_moves
    }
    pub fn legal_move(
        &mut self,
        piece: Piece,
        square: u8,
        target_square: u8,
        color: Color,
    ) -> bool {
        self.piece_move(piece, color, square, target_square);
        let legal = !self.is_king_in_check(color);
        self.piece_move(piece, color, target_square, square);
        legal
    }
    pub fn add_to_all_moves(
        all_moves: &mut Vec<Move>,
        current_square: u8,
        new_square: u8,
        move_kind: MoveKind,
    ) {
        all_moves.push(Move::new(
            Square::new(current_square),
            Square::new(new_square),
            move_kind,
        ));
    }
    // pub fn capture_check(&mut self, current_square: Square, new_square: Square) -> bool {
    //     todo!()
    // }
    pub fn is_king_in_check(&self, color: Color) -> bool {
        let king_square = self.get_king_position(color);
        self.is_square_attacked(color, king_square)
    }
    fn bound_check(x: i8, y: i8) -> bool {
        (0..8).contains(&x) && (0..8).contains(&y)
    }
    pub fn is_square_attacked(&self, color: Color, sq: u8) -> bool {
        let square = Square::new(sq);
        let (kx, ky) = (square.get_rank().index(), square.get_file().index());
        let direction_vectors = Piece::get_vectors(Piece::King, color);
        let oppo = color.flip();

        for (dx, dy) in direction_vectors {
            let diagonal = *dx != 0 && *dy != 0;
            for scalar in 1..8i8 {
                let nx = kx as i8 + dx * scalar;
                let ny = ky as i8 + dy * scalar;
                if !Self::bound_check(nx, ny) {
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

                        // this checks if pawn is white or black and if the pawn can attack the king
                        // based on its diagonal vectors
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
            if !Self::bound_check(x, y) {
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
}
