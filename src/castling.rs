use crate::{board::Board, color::Color, pieces::Piece};

#[derive(Debug, Clone, Copy)]
pub enum CastlingSide {
    WhiteKing = 0,
    WhiteQueen,
    BlackKing,
    BlackQueen,
}
impl CastlingSide {
    pub const ALL: [Self; 4] = [
        CastlingSide::WhiteKing,
        CastlingSide::WhiteQueen,
        CastlingSide::BlackKing,
        CastlingSide::BlackQueen,
    ];
    pub fn index(self) -> u8 {
        self as u8
    }
    pub fn get_castlingside(index: u8) -> Self {
        Self::ALL[index as usize]
    }
    pub fn get_castlingside_based_on_color(color: Color) -> (Self, Self) {
        match color {
            Color::White => (Self::WhiteKing, Self::WhiteQueen),
            Color::Black => (Self::BlackKing, Self::BlackQueen),
        }
    }
}
impl Board {
    pub const CASTLE_POSITION_ALL: [(u8, u8); 4] = [(4, 6), (4, 2), (60, 62), (60, 58)];
    pub const ROOK_POSTION_ALL: [(u8, u8); 4] = [(7, 5), (0, 3), (63, 61), (56, 59)];
    pub fn castling_rights_check(&self, side: CastlingSide) -> bool {
        let mask = self.get_castling_rights();
        let bit = side.index();
        mask & 1 << bit != 0
    }
    pub fn castling_rights_clear_bit(&mut self, side: CastlingSide) {
        let bit = side.index();
        let mut mask = self.get_castling_rights();
        mask &= !(1 << bit);
        self.set_castling_rights(mask);
    }

    pub fn castling_move_valid(&mut self, side: CastlingSide) -> bool {
        if !self.castling_rights_check(side) {
            return false;
        }
        let castle_index = side.index() as usize;
        let king_from = Self::CASTLE_POSITION_ALL[castle_index].0;
        let rook_from = Self::ROOK_POSTION_ALL[castle_index].0;
        let (lo, hi) = (king_from.min(rook_from), king_from.max(rook_from));
        for square in lo + 1..hi {
            if self.check_if_square_occupied(square) {
                return false;
            }
        }
        let (mut x, mut y) = Self::CASTLE_POSITION_ALL[castle_index];
        if x > y {
            std::mem::swap(&mut x, &mut y);
        }
        for square in x..=y {
            if self.is_square_attacked(self.get_current_color(), square) {
                return false;
            }
        }

        true
    }
    pub fn move_king_and_rook_for_castling(&mut self, side: CastlingSide) {
        let color = self.get_current_color();
        let color_index = color.index() as usize;
        let castling_index = side.index() as usize;
        let (king_x, king_y) = Self::CASTLE_POSITION_ALL[castling_index];
        let king_index = Piece::King.index() as usize;
        self.pieces[color_index][king_index].clear_bit(king_x);
        self.pieces[color_index][king_index].set_bit(king_y);

        let rook_index = Piece::Rook.index() as usize;
        let (rook_x, rook_y) = Self::ROOK_POSTION_ALL[castling_index];
        self.pieces[color_index][rook_index].clear_bit(rook_x);
        self.pieces[color_index][rook_index].set_bit(rook_y);

        let (index1, index2) = CastlingSide::get_castlingside_based_on_color(color);
        self.castling_rights_clear_bit(index1);
        self.castling_rights_clear_bit(index2);

        self.change_king_position(king_y, color);
    }
}
