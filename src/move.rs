use crate::{pieces::Piece, square::Square};
#[derive(Copy, Clone, PartialEq, PartialOrd)]
pub struct Move {
    from: Square,
    to: Square,
    kind: MoveKind,
}
#[derive(Copy, Clone, PartialEq, PartialOrd)]
pub enum MoveKind {
    Quiet,
    Capture,
    QueenCastle,
    KingCastle,
    DoublePawnPush,
    EnPassant,
    Promotion(Piece),
    PromotionCapture(Piece),
}

impl Move {
    pub fn new(from: Square, to: Square, kind: MoveKind) -> Self {
        Self { from, to, kind }
    }
    pub fn get_from(self) -> Square {
        self.from
    }
    pub fn get_to(self) -> Square {
        self.to
    }
    pub fn get_kind(self) -> MoveKind {
        self.kind
    }
    pub fn is_capture(&self) -> bool {
        matches!(self.kind, MoveKind::Capture | MoveKind::PromotionCapture(_))
    }

    pub fn promotion(&self) -> Option<Piece> {
        match self.kind {
            MoveKind::Promotion(p) | MoveKind::PromotionCapture(p) => Some(p),
            _ => None,
        }
    }
    pub fn to_uci(self) -> String {
        let from_move: String = self.from.format_to_uci();
        let to_move: String = self.to.format_to_uci();
        let mut uci_string = format!("{}{}", from_move, to_move);

        if let Some(p) = self.promotion() {
            uci_string.push({
                match p {
                    Piece::Queen => 'q',
                    Piece::Rook => 'r',
                    Piece::Knight => 'n',
                    Piece::Bishop => 'b',
                    _ => unreachable!(),
                }
            });
        }
        uci_string
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn if_uci_format_good() {
        let from_square = Square::new(12);
        let to_square = Square::new(28);

        let test_move = Move::new(from_square, to_square, MoveKind::DoublePawnPush);

        assert_eq!(test_move.to_uci(), "e2e4");
        let from_square = Square::new(52);
        let to_square = Square::new(60);
        let test_move = Move::new(from_square, to_square, MoveKind::Promotion(Piece::Knight));

        assert_eq!(test_move.to_uci(), "e7e8n");
    }
}
