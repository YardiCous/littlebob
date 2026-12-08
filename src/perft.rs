use crate::board::Board;

impl Board {
    pub fn perft(&mut self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let moves = self.generate_legal_moves(self.get_current_color());
        let mut nodes = 0;
        for m in moves {
            let mut next = self.clone();
            next.play_move(m);
            nodes += next.perft(depth - 1);
        }
        nodes
    }
}
