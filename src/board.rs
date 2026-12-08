use core::fmt;

use crate::bitboard::Bitboard;
use crate::castling::CastlingSide;
use crate::color::Color;
use crate::r#move::{Move, MoveKind};
use crate::pieces::Piece;
use crate::square::Square;
#[derive(Debug, Clone)]
pub struct Board {
    pub pieces: [[Bitboard; 6]; 2], // pieces[color][piece_type]
    pub(crate) move_counter: u32,
    pub(crate) castling_rights: u8,
    pub(crate) king_position: [u8; 2], // [0] - White, [1] - Black
    pub(crate) current_color: Color,
    pub(crate) enpassant_square: Option<u8>,
}

impl Board {
    pub fn new() -> Self {
        Self {
            pieces: [
                [
                    Bitboard(0x0000_0000_0000_FF00),
                    Bitboard(0x0000_0000_0000_0042),
                    Bitboard(0x0000_0000_0000_0024),
                    Bitboard(0x0000_0000_0000_0081),
                    Bitboard(0x0000_0000_0000_0008),
                    Bitboard(0x0000_0000_0000_0010),
                ],
                [
                    Bitboard(0x00FF_0000_0000_0000),
                    Bitboard(0x4200_0000_0000_0000),
                    Bitboard(0x2400_0000_0000_0000),
                    Bitboard(0x8100_0000_0000_0000),
                    Bitboard(0x0800_0000_0000_0000),
                    Bitboard(0x1000_0000_0000_0000),
                ],
            ],

            castling_rights: 0b1111,
            move_counter: 1,
            king_position: [4, 60],
            current_color: Color::White,
            enpassant_square: None,
        }
    }
    pub fn increment_move_counter(&mut self) {
        self.move_counter += 1;
    }
    pub fn get_king_position(&self, color: Color) -> u8 {
        self.king_position[color.index() as usize]
    }
    pub fn get_current_color(&self) -> Color {
        self.current_color
    }
    pub fn flip_color(&mut self) {
        self.current_color = self.current_color.flip()
    }
    pub fn get_castling_rights(&self) -> u8 {
        self.castling_rights
    }
    pub fn set_castling_rights(&mut self, mask: u8) {
        self.castling_rights = mask;
    }
    fn update_castling_rights(&mut self, from: u8, to: u8) {
        for side in CastlingSide::ALL {
            let i = side.index() as usize;
            let king_from = Self::CASTLE_POSITION_ALL[i].0;
            let rook_from = Self::ROOK_POSTION_ALL[i].0;
            if from == king_from || from == rook_from || to == rook_from {
                self.castling_rights_clear_bit(side);
            }
        }
    }
    pub fn piece_at(&self, square: Square) -> Option<(Color, Piece)> {
        let sq = square.index();
        for index in 0..2u8 {
            for piece_index in 0..6u8 {
                if self.pieces[index as usize][piece_index as usize].check_if_bit_set(sq) {
                    return Some((Color::get_color(index), Piece::get_piece(piece_index)));
                }
            }
        }
        None
    }
    pub fn play_move(&mut self, input_move: Move) {
        let square = input_move.get_from().index();
        let target_square = input_move.get_to().index();
        let color = self.get_current_color();
        let color_index = color.index() as usize;
        let enemy_color_index = color.flip().index() as usize;

        match input_move.get_kind() {
            crate::r#move::MoveKind::Quiet => {
                for index in 0..2usize {
                    for piece_index in 0..6usize {
                        if self.pieces[index][piece_index].check_if_bit_set(square) {
                            self.pieces[index][piece_index].clear_bit(square);
                            self.pieces[index][piece_index].set_bit(target_square);
                            break;
                        }
                    }
                }
                if self.pieces[color_index][Piece::King.index() as usize]
                    .check_if_bit_set(target_square)
                {
                    self.change_king_position(target_square, color);
                }
            }

            crate::r#move::MoveKind::KingCastle => {
                let (king_side, _) = CastlingSide::get_castlingside_based_on_color(color);
                self.move_king_and_rook_for_castling(king_side);
            }
            crate::r#move::MoveKind::QueenCastle => {
                let (_, queen_side) = CastlingSide::get_castlingside_based_on_color(color);
                self.move_king_and_rook_for_castling(queen_side);
            }
            crate::r#move::MoveKind::PromotionCapture(piece) => {
                let pawn_index: usize = Piece::Pawn.index() as usize;
                let piece_index: usize = Piece::index(piece) as usize;
                if let Some((enemy_color, enemy_piece)) = self.piece_at(Square::new(target_square))
                {
                    let enemy_color_index: usize = enemy_color.index() as usize;
                    let enemy_piece_index: usize = enemy_piece.index() as usize;
                    self.pieces[enemy_color_index][enemy_piece_index].clear_bit(target_square);
                }
                if self.pieces[color_index][pawn_index].check_if_bit_set(square) {
                    self.pieces[color_index][pawn_index].clear_bit(square);
                }
                self.pieces[color_index][piece_index].set_bit(target_square);
            }
            crate::r#move::MoveKind::Promotion(piece) => {
                let pawn_index: usize = Piece::Pawn.index() as usize;
                let piece_index: usize = Piece::index(piece) as usize;
                if self.pieces[color_index][pawn_index].check_if_bit_set(square) {
                    self.pieces[color_index][pawn_index].clear_bit(square);
                }
                self.pieces[color_index][piece_index].set_bit(target_square);
            }
            crate::r#move::MoveKind::Capture => {
                for piece_index in 0..6usize {
                    if self.pieces[color_index][piece_index].check_if_bit_set(square) {
                        self.pieces[color_index][piece_index].clear_bit(square);
                        self.pieces[color_index][piece_index].set_bit(target_square);
                    }
                }
                for piece_index in 0..6usize {
                    if self.pieces[enemy_color_index][piece_index].check_if_bit_set(target_square) {
                        self.pieces[enemy_color_index][piece_index].clear_bit(target_square);
                        break;
                    }
                }
                if self.pieces[color_index][Piece::King.index() as usize]
                    .check_if_bit_set(target_square)
                {
                    self.change_king_position(target_square, color);
                }
            }
            crate::r#move::MoveKind::EnPassant => {
                let delta: i8 = if color == Color::White { -8 } else { 8 };
                let pawn_square = (target_square as i8 + delta) as u8;
                let pawn_index = Piece::Pawn.index() as usize;
                if self.pieces[color_index][pawn_index].check_if_bit_set(square) {
                    self.pieces[color_index][pawn_index].clear_bit(square);
                    self.pieces[color_index][pawn_index].set_bit(target_square);
                }
                if self.pieces[enemy_color_index][pawn_index].check_if_bit_set(pawn_square) {
                    self.pieces[enemy_color_index][pawn_index].clear_bit(pawn_square);
                }
                self.clear_enpassant_square();
            }
            crate::r#move::MoveKind::DoublePawnPush => {
                let delta = if color == Color::White { -8 } else { 8 };
                let enpassant_square = (target_square as i8 + delta) as u8;
                self.set_enpassant_sqaure(enpassant_square);
                let pawn_index = Piece::Pawn.index() as usize;
                if self.pieces[color_index][pawn_index].check_if_bit_set(square) {
                    self.pieces[color_index][pawn_index].clear_bit(square);
                    self.pieces[color_index][pawn_index].set_bit(target_square);
                }
            }
        }
        if self.get_enpassant_square().is_some()
            && input_move.get_kind() != MoveKind::DoublePawnPush
        {
            self.clear_enpassant_square();
        }
        self.increment_move_counter();
        self.flip_color();
        self.update_castling_rights(square, target_square);
    }
    pub fn get_enpassant_square(&self) -> Option<u8> {
        self.enpassant_square
    }
    pub fn set_enpassant_sqaure(&mut self, square: u8) {
        self.enpassant_square = Some(square)
    }
    pub fn clear_enpassant_square(&mut self) {
        self.enpassant_square = None
    }
    pub fn change_king_position(&mut self, square: u8, color: Color) {
        self.king_position[color.index() as usize] = square;
    }
    pub fn piece_move(&mut self, piece: Piece, color: Color, old_square: u8, new_square: u8) {
        self.pieces[color.index() as usize][piece.index() as usize].set_bit(new_square);
        self.pieces[color.index() as usize][piece.index() as usize].clear_bit(old_square);
    }
    pub fn check_if_square_occupied(&self, square: u8) -> bool {
        for x in 0..=1 {
            for y in 0..=5 {
                if self.pieces[x as usize][y as usize].check_if_bit_set(square) {
                    return true;
                }
            }
        }
        false
    }
}
impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f)?;
        for rank in (0..8u8).rev() {
            write!(f, "{}  ", rank + 1)?;
            for file in 0..8u8 {
                let sq = Square::new(rank * 8 + file);
                let c = match self.piece_at(sq) {
                    Some((color, piece)) => {
                        let ch = match (color, piece) {
                            (Color::Black, Piece::King) => '♔',
                            (Color::Black, Piece::Queen) => '♕',
                            (Color::Black, Piece::Rook) => '♖',
                            (Color::Black, Piece::Bishop) => '♗',
                            (Color::Black, Piece::Knight) => '♘',
                            (Color::Black, Piece::Pawn) => '♙',
                            (Color::White, Piece::King) => '♚',
                            (Color::White, Piece::Queen) => '♛',
                            (Color::White, Piece::Rook) => '♜',
                            (Color::White, Piece::Bishop) => '♝',
                            (Color::White, Piece::Knight) => '♞',
                            (Color::White, Piece::Pawn) => '♟',
                        };
                        if color == Color::White {
                            ch.to_ascii_uppercase()
                        } else {
                            ch
                        }
                    }
                    None => '.',
                };
                write!(f, "{c} ")?;
            }
            writeln!(f)?;
        }
        writeln!(f, "\n   a b c d e f g h")?;
        write!(f, "\n{:?} to move", self.get_current_color())
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perft_start_position() {
        let mut board = Board::new();
        assert_eq!(board.perft(1), 20);
        assert_eq!(board.perft(2), 400);
        assert_eq!(board.perft(3), 8_902);
        assert_eq!(board.perft(4), 197_281);
    }
}
