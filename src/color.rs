#[derive(Copy, Clone, PartialEq, PartialOrd, Debug)]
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
            Self::Black => Self::White,
            Self::White => Self::Black,
        }
    }
    pub fn get_color(index: u8) -> Self {
        match index {
            1 => Self::Black,
            0 => Self::White,
            _ => unreachable!(),
        }
    }
}
