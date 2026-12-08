use std::time::{Duration, Instant};

use crate::{
    board::Board,
    r#move::{Move, MoveKind},
    pieces::Piece,
};

const INF: i32 = 1_000_000;
const MATE: i32 = 100_000;

pub struct Search {
    deadline: Instant,
    pub nodes: u64,
    stopped: bool,
}

impl Search {
    fn tick(&mut self) {
        self.nodes += 1;
        if self.nodes & 2047 == 0 && Instant::now() >= self.deadline {
            self.stopped = true;
        }
    }
}

impl Board {
    pub fn evaluate(&self) -> i32 {
        const VALUES: [i32; 6] = [100, 300, 300, 500, 900, 0];
        let us = self.get_current_color().index() as usize;
        let them = 1 - us;
        let mut score = 0;
        for p in 0..6 {
            score += VALUES[p] * self.pieces[us][p].count() as i32;
            score -= VALUES[p] * self.pieces[them][p].count() as i32;
        }
        score
    }

    fn move_score(&self, m: &Move) -> i32 {
        const VALUES: [i32; 6] = [100, 300, 300, 500, 900, 10_000];

        let attacker = self
            .piece_at(m.get_from())
            .map(|(_, p)| VALUES[p.index() as usize])
            .unwrap_or(0);

        let victim = match m.get_kind() {
            MoveKind::EnPassant => Some(VALUES[Piece::Pawn.index() as usize]),
            MoveKind::Capture | MoveKind::PromotionCapture(_) => self
                .piece_at(m.get_to())
                .map(|(_, p)| VALUES[p.index() as usize]),
            _ => None,
        };

        let mut score = 0;
        if let Some(v) = victim {
            score += 10_000 + 10 * v - attacker;
        }
        if let MoveKind::Promotion(p) | MoveKind::PromotionCapture(p) = m.get_kind() {
            score += 9_000 + VALUES[p.index() as usize];
        }
        score
    }

    fn order_moves(&self, moves: &mut [Move]) {
        moves.sort_by_cached_key(|m| -self.move_score(m));
    }

    fn quiescence(&mut self, s: &mut Search, mut alpha: i32, beta: i32) -> i32 {
        s.tick();
        if s.stopped {
            return 0;
        }

        let stand_pat = self.evaluate();
        if stand_pat >= beta {
            return beta;
        }
        if stand_pat > alpha {
            alpha = stand_pat;
        }

        let color = self.get_current_color();
        let mut captures: Vec<Move> = self
            .generate_legal_moves(color)
            .into_iter()
            .filter(|m| {
                matches!(
                    m.get_kind(),
                    MoveKind::Capture
                        | MoveKind::EnPassant
                        | MoveKind::PromotionCapture(_)
                        | MoveKind::Promotion(_)
                )
            })
            .collect();
        self.order_moves(&mut captures);

        for m in captures {
            let mut next = self.clone();
            next.play_move(m);
            let score = -next.quiescence(s, -beta, -alpha);
            if s.stopped {
                return 0;
            }
            if score >= beta {
                return beta;
            }
            if score > alpha {
                alpha = score;
            }
        }
        alpha
    }

    fn alpha_beta(&mut self, s: &mut Search, depth: u32, mut alpha: i32, beta: i32) -> i32 {
        s.tick();
        if s.stopped {
            return 0;
        }

        let color = self.get_current_color();
        let mut moves = self.generate_legal_moves(color);

        if moves.is_empty() {
            return if self.is_king_in_check(color) {
                -MATE - depth as i32
            } else {
                0
            };
        }
        if depth == 0 {
            return self.quiescence(s, alpha, beta);
        }

        self.order_moves(&mut moves);

        for m in moves {
            let mut next = self.clone();
            next.play_move(m);
            let score = -next.alpha_beta(s, depth - 1, -beta, -alpha);
            if s.stopped {
                return 0;
            }
            if score >= beta {
                return beta;
            }
            if score > alpha {
                alpha = score;
            }
        }
        alpha
    }

    pub fn search(&mut self, time_budget: Duration, max_depth: u32) -> Option<Move> {
        let mut s = Search {
            deadline: Instant::now() + time_budget,
            nodes: 0,
            stopped: false,
        };

        let color = self.get_current_color();
        let mut root_moves = self.generate_legal_moves(color);
        if root_moves.is_empty() {
            return None;
        }
        self.order_moves(&mut root_moves);

        let mut best = root_moves[0];
        let start = Instant::now();

        for depth in 1..=max_depth {
            if let Some(pos) = root_moves.iter().position(|m| *m == best) {
                root_moves[..=pos].rotate_right(1);
            }

            let mut alpha = -INF;
            let mut iter_best: Option<Move> = None;

            for &m in &root_moves {
                let mut next = self.clone();
                next.play_move(m);
                let score = -next.alpha_beta(&mut s, depth - 1, -INF, -alpha);
                if s.stopped {
                    break;
                }
                if iter_best.is_none() || score > alpha {
                    alpha = score;
                    iter_best = Some(m);
                }
            }

            if s.stopped {
                break;
            }
            if let Some(m) = iter_best {
                best = m;
            }

            println!(
                "info depth {} score cp {} nodes {} time {} pv {}",
                depth,
                alpha,
                s.nodes,
                start.elapsed().as_millis(),
                best.to_uci()
            );

            if alpha.abs() > MATE / 2 {
                break;
            }
            if Instant::now() >= s.deadline {
                break;
            }
        }

        Some(best)
    }
}
