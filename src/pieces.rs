use crate::color::Color;

#[derive(Debug, PartialEq, PartialOrd, Clone, Copy)]
pub enum Piece {
    Pawn = 0,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}
impl Piece {
    pub const ALL: [Piece; 6] = [
        Piece::Pawn,
        Piece::Knight,
        Piece::Bishop,
        Piece::Rook,
        Piece::Queen,
        Piece::King,
    ];
    pub const DIAGONAL_VECTORS: [(i8, i8); 4] = [(1, -1), (1, 1), (-1, 1), (-1, -1)];
    pub const SLIDING_VECTORS: [(i8, i8); 4] = [(-1, 0), (1, 0), (0, 1), (0, -1)];
    pub const ALL_DIRECTIONS: [(i8, i8); 8] = [
        (1, -1),
        (1, 1),
        (-1, 1),
        (-1, -1),
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
    ];
    pub const WHITE_PAWN_VECTORS: [(i8, i8); 2] = [(1, 1), (1, -1)];
    pub const BLACK_PAWN_VECTORS: [(i8, i8); 2] = [(-1, 1), (-1, -1)];
    pub const KNIGHT_VECTORS: [(i8, i8); 8] = [
        (2, -1),
        (2, 1),
        (1, 2),
        (-1, 2),
        (1, -2),
        (-1, -2),
        (-2, 1),
        (-2, -1),
    ];
    pub fn index(self) -> u8 {
        self as u8
    }
    pub fn get_piece(index: u8) -> Self {
        Piece::ALL[index as usize]
    }
    pub fn get_vectors(self, color: Color) -> &'static [(i8, i8)] {
        match self {
            Piece::Pawn => match color {
                Color::White => &Self::WHITE_PAWN_VECTORS,
                Color::Black => &Self::BLACK_PAWN_VECTORS,
            },
            Piece::Queen | Piece::King => &Self::ALL_DIRECTIONS,
            Piece::Knight => &Self::KNIGHT_VECTORS,
            Piece::Rook => &Self::SLIDING_VECTORS,
            Piece::Bishop => &Self::DIAGONAL_VECTORS,
        }
    }
}
