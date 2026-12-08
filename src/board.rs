use crate::bitboard::Bitboard;
use crate::color::Color;
use crate::pieces::Piece;
use crate::square::Square;
pub struct Board {
    pub pieces: [[Bitboard; 6]; 2], // pieces[color][piece_type]
    move_counter: u64,
    castling_rights: u8,
    king_position: [u8; 2], // [0] - White, [1] - Black
    current_color: Color,
    enpassant_square: Option<u8>,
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
