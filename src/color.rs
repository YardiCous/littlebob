#[derive(Copy, Clone)]
pub enum Color {
    Black = 1,
    White = 0,
}

impl Color {
    pub fn index(self) -> u8 {
        self as u8
    }
    pub fn flip(self) -> Self {
        match self {
            Color::Black => Color::White,
            Color::White => Color::Black,
        }
    }
}
