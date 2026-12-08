#![allow(unused)]
/// Each Chessboard square has a (File,Rank) A1 .. H8
#[derive(Debug, Clone, Copy)]
pub enum File {
    A = 0,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
}
impl File {
    pub const ALL: [File; 8] = [
        File::A,
        File::B,
        File::C,
        File::D,
        File::E,
        File::F,
        File::G,
        File::H,
    ];
    /// index for files always have to be in the range of 0..=7 (0 indexed)
    /// Etc index = 1 -> B
    ///     index = 8 -> False
    /// Caller is expected to ensure this is always true
    pub fn new(index: u8) -> Self {
        assert!(index < 8);
        Self::ALL[index as usize]
    }
    pub fn from_char(ch: char) -> Option<File> {
        Some(match ch {
            'a' => File::A,
            'b' => File::B,
            'c' => File::C,
            'd' => File::D,
            'e' => File::E,
            'f' => File::F,
            'g' => File::G,
            'h' => File::H,
            _ => return None,
        })
    }
    pub fn file_lower(&self) -> char {
        match self {
            File::A => 'a',
            File::B => 'b',
            File::C => 'c',
            File::D => 'd',
            File::E => 'e',
            File::F => 'f',
            File::G => 'g',
            File::H => 'h',
        }
    }
    pub fn file_upper(&self) -> char {
        match self {
            File::A => 'A',
            File::B => 'B',
            File::C => 'C',
            File::D => 'D',
            File::E => 'E',
            File::F => 'F',
            File::G => 'G',
            File::H => 'H',
        }
    }
    pub fn index(self) -> u8 {
        self as u8
    }
}
#[derive(Debug, PartialEq, PartialOrd, Clone, Copy)]
pub enum Rank {
    First = 0,
    Second,
    Third,
    Forth,
    Fifth,
    Sixth,
    Seven,
    Eighth,
}
impl Rank {
    pub const ALL: [Self; 8] = [
        Rank::First,
        Rank::Second,
        Rank::Third,
        Rank::Forth,
        Rank::Fifth,
        Rank::Sixth,
        Rank::Seven,
        Rank::Eighth,
    ];
    pub const PROMOTION_RANK_WHITE: Self = Self::Eighth;
    pub const PROMOTION_RANK_BLACK: Self = Self::First;
    pub const TWO_PUSH_RANK_WHITE: Self = Self::Second;
    pub const TWO_PUSH_RANK_BLACK: Self = Self::Seven;

    /// index for ranks always have to be in the range of 0..=7 (0 indexed)
    /// Etc index = 1 -> Second
    ///     index = 8 -> False
    /// Caller is expected to ensure this is always true
    pub fn new(index: u8) -> Self {
        assert!(index < 8);
        Self::ALL[index as usize]
    }
    pub fn from_char(ch: char) -> Option<Self> {
        Some(match ch {
            '1' => Rank::First,
            '2' => Rank::Second,
            '3' => Rank::Third,
            '4' => Rank::Forth,
            '5' => Rank::Fifth,
            '6' => Rank::Sixth,
            '7' => Rank::Seven,
            '8' => Rank::Eighth,
            _ => return None,
        })
    }
    pub fn rank_as_char(self) -> char {
        match self {
            Rank::First => '1',
            Rank::Second => '2',
            Rank::Third => '3',
            Rank::Forth => '4',
            Rank::Fifth => '5',
            Rank::Sixth => '6',
            Rank::Seven => '7',
            Rank::Eighth => '8',
        }
    }
    pub fn index(self) -> u8 {
        self as u8
    }
}
#[rustfmt::skip]
#[repr(u8)]
#[derive(Debug,Clone,Copy,PartialEq, PartialOrd)]
pub enum Square {
    A1 = 0, B1, C1, D1, E1, F1, G1, H1,
    A2, B2, C2, D2, E2, F2, G2, H2,
    A3, B3, C3, D3, E3, F3, G3, H3,
    A4, B4, C4, D4, E4, F4, G4, H4,
    A5, B5, C5, D5, E5, F5, G5, H5,
    A6, B6, C6, D6, E6, F6, G6, H6,
    A7, B7, C7, D7, E7, F7, G7, H7,
    A8, B8, C8, D8, E8, F8, G8, H8,
}

impl Square {
    #[rustfmt::skip]
    pub const ALL: [Square; 64] = [
        Square::A1, Square::B1, Square::C1, Square::D1, Square::E1, Square::F1, Square::G1, Square::H1,
        Square::A2, Square::B2, Square::C2, Square::D2, Square::E2, Square::F2, Square::G2, Square::H2,
        Square::A3, Square::B3, Square::C3, Square::D3, Square::E3, Square::F3, Square::G3, Square::H3,
        Square::A4, Square::B4, Square::C4, Square::D4, Square::E4, Square::F4, Square::G4, Square::H4,
        Square::A5, Square::B5, Square::C5, Square::D5, Square::E5, Square::F5, Square::G5, Square::H5,
        Square::A6, Square::B6, Square::C6, Square::D6, Square::E6, Square::F6, Square::G6, Square::H6,
        Square::A7, Square::B7, Square::C7, Square::D7, Square::E7, Square::F7, Square::G7, Square::H7,
        Square::A8, Square::B8, Square::C8, Square::D8, Square::E8, Square::F8, Square::G8, Square::H8,
    ];
    pub fn new(index: u8) -> Self {
        assert!(index < 64);
        Self::ALL[index as usize]
    }
    pub fn get_file(self) -> File {
        File::new(self.index() % 8)
    }
    pub fn get_rank(self) -> Rank {
        Rank::new(self.index() / 8)
    }
    pub fn index(self) -> u8 {
        self as u8
    }
    pub fn format_to_uci(self) -> String {
        let file = self.get_file();
        let rank = self.get_rank();
        let file_char: char = file.file_lower();
        let rank_char: char = rank.rank_as_char();
        String::from_iter([file_char, rank_char])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_squares_match_enums() {
        let mut good: bool = true;
        for (i, sq) in Square::ALL.iter().enumerate() {
            if sq.index() != i as u8 {
                good = false;
            }
        }
        assert!(good);
    }
}
