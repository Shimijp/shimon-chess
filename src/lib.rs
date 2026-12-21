

pub mod eval;
pub mod tabels;
pub mod negamax;

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use chess::{Board, ChessMove, Color, Piece, Square};
    use crate::eval::*;
    use crate::negamax::{negamax, Frame};

    fn search(fen: &str, depth: usize) -> (Option<ChessMove>, i32) {
        let board = Board::from_str(fen).unwrap();
        let mut frame = Frame::new(board, Score::default(), None, None, 0, -1_000_000, -1_000_000, 1_000_000);
        let mv = negamax(&mut frame, depth);
        (mv, frame.best_score)
    }

    #[test]
    fn pst_index_flips_for_white() {
        assert_eq!(pst_to_index(Square::A8, Color::White), 0);
        assert_eq!(pst_to_index(Square::H1, Color::White), 63);
        assert_eq!(pst_to_index(Square::E2, Color::White), pst_to_index(Square::E7, Color::Black));
    }

    #[test]
    fn start_position_phase_is_24() {
        assert_eq!(calc_sum_phase(Board::default()), 24);
    }

    #[test]
    fn interpolate() {
        let s = Score { mg: 100, eg: 0 };
        assert_eq!(s.interpolate(24), 100);
        assert_eq!(s.interpolate(12), 50);
        assert_eq!(s.interpolate(0), 0);
        assert_eq!(s.interpolate(30), 100);
    }

    #[test]
    fn eval_pawn_push() {
        let s = eval_mv(ChessMove::new(Square::E2, Square::E4, None), &Board::default());
        assert_eq!((s.mg, s.eg), (32, -20));
    }

    #[test]
    fn eval_capture() {
        let board = Board::from_str("4k3/8/8/3n4/4P3/8/8/4K3 w - - 0 1").unwrap();
        let s = eval_mv(ChessMove::new(Square::E4, Square::D5, None), &board);
        assert_eq!((s.mg, s.eg), (354, 318));
    }

    #[test]
    fn eval_promotion_to_queen() {
        let board = Board::from_str("7k/P7/8/8/8/8/8/K7 w - - 0 1").unwrap();
        let s = eval_mv(ChessMove::new(Square::A7, Square::A8, Some(Piece::Queen)), &board);
        assert_eq!((s.mg, s.eg), (817, 655));
    }

    #[test]
    fn eval_castling_rook() {
        let s = eval_castling(Piece::King, Square::E1, Square::G1, Color::White);
        assert_eq!((s.mg, s.eg), (33, 7));
        let s = eval_castling(Piece::King, Square::E8, Square::G8, Color::Black);
        assert_eq!((s.mg, s.eg), (33, 7));
        let s = eval_castling(Piece::King, Square::E1, Square::C1, Color::White);
        assert_eq!((s.mg, s.eg), (36, 8));
        let s = eval_castling(Piece::King, Square::E1, Square::F1, Color::White);
        assert_eq!((s.mg, s.eg), (0, 0));
    }

    #[test]
    fn negamax_mate_in_one_white() {
        let (mv, score) = search("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1", 2);
        assert_eq!(mv, Some(ChessMove::new(Square::A1, Square::A8, None)));
        assert_eq!(score, 100_000);
    }

    #[test]
    fn negamax_mate_in_one_black() {
        let (mv, score) = search("r5k1/8/8/8/8/8/5PPP/6K1 b - - 0 1", 2);
        assert_eq!(mv, Some(ChessMove::new(Square::A8, Square::A1, None)));
        assert_eq!(score, 100_000);
    }

    #[test]
    fn negamax_takes_hanging_queen() {
        let (mv, _) = search("4k3/8/8/3q4/4P3/8/8/4K3 w - - 0 1", 2);
        assert_eq!(mv, Some(ChessMove::new(Square::E4, Square::D5, None)));
    }
}
