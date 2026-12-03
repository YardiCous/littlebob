#![allow(unused)]
/// Each Chessboard square has a (File,Rank) A1 .. H8
#[derive(Debug, Clone)]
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
        Self::ALL[index as usize].clone()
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
            'H' => File::H,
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
#[derive(Clone)]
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
    pub const ALL: [Rank; 8] = [
        Rank::First,
        Rank::Second,
        Rank::Third,
        Rank::Forth,
        Rank::Fifth,
        Rank::Sixth,
        Rank::Seven,
        Rank::Eighth,
    ];
    /// index for ranks always have to be in the range of 0..=7 (0 indexed)
    /// Etc index = 1 -> Second
    ///     index = 8 -> False
    /// Caller is expected to ensure this is always true
    pub fn new(index: u8) -> Self {
        assert!(index < 8);
        Self::ALL[index as usize].clone()
    }
    pub fn from_char(ch: char) -> Option<Rank> {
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
#[derive(Debug,Clone)]
pub enum Square {
    A1 = 0, A2, A3, A4, A5, A6, A7, A8,
    B1, B2, B3, B4, B5, B6, B7, B8,
    C1, C2, C3, C4, C5, C6, C7, C8,
    D1, D2, D3, D4, D5, D6, D7, D8,
    E1, E2, E3, E4, E5, E6, E7, E8,
    F1, F2, F3, F4, F5, F6, F7, F8,
    G1, G2, G3, G4, G5, G6, G7, G8,
    H1, H2, H3, H4, H5, H6, H7, H8,

}

impl Square {
    #[rustfmt::skip]
    pub const ALL:[Square;64] = [
        Square::A1, Square::A2, Square::A3, Square::A4, Square::A5, Square::A6, Square::A7, Square::A8,
        Square::B1, Square::B2, Square::B3, Square::B4, Square::B5, Square::B6, Square::B7, Square::B8,
        Square::C1, Square::C2, Square::C3, Square::C4, Square::C5, Square::C6, Square::C7, Square::C8,
        Square::D1, Square::D2, Square::D3, Square::D4, Square::D5, Square::D6, Square::D7, Square::D8,
        Square::E1, Square::E2, Square::E3, Square::E4, Square::E5, Square::E6, Square::E7, Square::E8,
        Square::F1, Square::F2, Square::F3, Square::F4, Square::F5, Square::F6, Square::F7, Square::F8,
        Square::G1, Square::G2, Square::G3, Square::G4, Square::G5, Square::G6, Square::G7, Square::G8,
        Square::H1, Square::H2, Square::H3, Square::H4, Square::H5, Square::H6, Square::H7, Square::H8,
    ];
    pub fn new(index: u8) -> Self {
        assert!(index < 64);
        Self::ALL[index as usize].clone()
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
}
