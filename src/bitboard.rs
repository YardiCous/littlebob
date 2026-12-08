#[derive(Debug, Clone, Copy, Default)]
pub struct Bitboard(pub u64);
impl Bitboard {
    pub fn check_if_bit_set(&self, square: u8) -> bool {
        self.0 & (1 << square) != 0
    }
    pub fn set_bit(&mut self, square: u8) {
        self.0 |= 1 << square
    }
    pub fn clear_bit(&mut self, square: u8) {
        self.0 &= !(1 << square)
    }
    pub fn count(&self) -> u32 {
        self.0.count_ones()
    }
}
