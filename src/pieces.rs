#[derive(Debug, Clone, Copy)]
pub enum Piece {
    Pawn = 0,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}
impl Piece {
    pub fn index(self) -> u8 {
        self as u8
    }
}
