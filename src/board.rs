pub struct Board {
    white_pawns: u64,
    white_rooks: u64,
    white_knights: u64,
    white_bishops: u64,
    white_queen: u64,
    white_king: u64,

    black_pawns: u64,
    black_rooks: u64,
    black_knights:u64,
    black_bishops: u64,
    black_queen: u64,
    black_king: u64,

    move_counter: u64,
    white_short_castle_rights: bool,
    white_long_castle_rights: bool,

    black_short_castle_rights: bool,
    black_long_castle_rights: bool,
}
pub enum PieceColor {
    White,
    Black
}
pub enum BoardPieces {
    Rook,
    Knight,
    Bishop,
    Queen,
    King,
    Pawn
}
impl Board {
    #[rustfmt::skip]
    pub fn new() -> Self {
        Self { 
            white_pawns : 0x000000000000FF00,
            white_rooks : 0x0000000000000081,
            white_knights:0x0000000000000042,
            white_bishops:0x0000000000000024,
            white_queen : 0x0000000000000010,
            white_king  : 0x0000000000000008,

            black_pawns : 0x00FF000000000000,
            black_rooks : 0x8100000000000000,
            black_knights:0x4200000000000000,
            black_bishops:0x2400000000000000,
            black_queen : 0x1000000000000000,
            black_king :  0x0800000000000000,

            move_counter: 0,
            white_short_castle_rights: true,
            white_long_castle_rights: true,
            black_short_castle_rights: true,
            black_long_castle_rights: true,
        }
    }
    pub fn increment_move_counter(&mut self) {
        self.move_counter += 1;
    }
    pub fn piece_move(&mut self,piece:BoardPieces,piece_color:PieceColor,square_bits:u64,bits_to_move_by:u64) {
        match (piece_color,piece){

            (PieceColor::White,BoardPieces::Pawn) => {
                todo!()
            }
            (PieceColor::White,BoardPieces::Rook) => {

            }
            (PieceColor::White,BoardPieces::Knight) => {

            }
            (PieceColor::White,BoardPieces::Bishop) => {

            }
            (PieceColor::White,BoardPieces::Queen) => {

            }
            (PieceColor::White,BoardPieces::King) => {

            }

            (PieceColor::Black,BoardPieces::Pawn) => {
                todo!()
            }
            (PieceColor::Black,BoardPieces::Rook) => {

            }
            (PieceColor::Black,BoardPieces::Knight) => {

            }
            (PieceColor::Black,BoardPieces::Bishop) => {

            }
            (PieceColor::Black,BoardPieces::Queen) => {

            }
            (PieceColor::Black,BoardPieces::King) => {

            }
        }
    }
    pub fn move_piece(&mut self,piece: u64,piece_color: PieceColor) {
        match piece_color {
            PieceColor::White => {


            }
            PieceColor::Black => {

            }
        }
    }





}
