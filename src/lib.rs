

pub mod eval;
pub mod tabels;
pub mod negamax;

use std::time::{Duration, Instant};

pub fn measure<T>(f: impl FnOnce() -> T) -> (T, Duration)
{
    let start = Instant::now();
    let result = f();
    (result, start.elapsed())
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::str::FromStr;
    use std::time::Duration;
    use chess::{BitBoard, Board, ChessMove, Color, Piece, Square, EMPTY};
    use crate::eval::*;
    use crate::measure;
    use crate::negamax::{negamax, CacheEntry, Frame};

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";

    fn run(board: Board, depth: usize, cache: &mut HashMap<u64, CacheEntry>) -> (Option<ChessMove>, i32, Duration)
    {
        run_history(board, depth, cache, &mut vec![board.get_hash()])
    }

    fn run_history(board: Board, depth: usize, cache: &mut HashMap<u64, CacheEntry>, history: &mut Vec<u64>) -> (Option<ChessMove>, i32, Duration)
    {
        let mut frame = Frame::new(board, Score::default(), None, None, 0, -1_000_000, -1_000_000, 1_000_000);
        let mut killer_moves = vec![(EMPTY, EMPTY); depth];
        let (_, time) = measure(|| negamax(&mut frame, depth, cache, history, &mut killer_moves));
        (frame.best_move, frame.best_score, time)
    }

    fn run_killers(fen: &str, depth: usize, killer_moves: &mut [(BitBoard, BitBoard)]) -> (Option<ChessMove>, i32)
    {
        let board = Board::from_str(fen).unwrap();
        let mut frame = Frame::new(board, Score::default(), None, None, 0, -1_000_000, -1_000_000, 1_000_000);
        negamax(&mut frame, depth, &mut HashMap::new(), &mut vec![board.get_hash()], killer_moves);
        (frame.best_move, frame.best_score)
    }

    fn search(fen: &str, depth: usize) -> (Option<ChessMove>, i32)
    {
        let (mv, score, _) = run(Board::from_str(fen).unwrap(), depth, &mut HashMap::new());
        (mv, score)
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
    fn eval_en_passant_capture() {
        let board = Board::from_str("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap();
        let s = eval_mv(ChessMove::new(Square::E5, Square::D6, None), &board);
        assert_eq!((s.mg, s.eg), (102, 156));
    }

    #[test]
    fn eval_mobility_both_sides() {
        let s = eval_mobility(&Board::default());
        assert_eq!((s.mg, s.eg), (0, 0));
        let s = eval_mobility(&Board::from_str("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (17, 20));
        let s = eval_mobility(&Board::from_str("4k3/8/8/8/8/8/8/R3K3 b - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-17, -20));
    }

    #[test]
    fn eval_mobility_pawn_threats() {
        let s = eval_mobility(&Board::from_str("4k3/8/8/2p1p3/8/3N4/8/4K3 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-1, 11));
        let s = eval_mobility(&Board::from_str("4k3/8/3n4/8/2P1P3/8/8/4K3 b - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-1, 11));
        let s = eval_mobility(&Board::from_str("4k3/8/8/8/p5N1/8/8/4K3 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (1, 12));
    }

    #[test]
    fn eval_double_pawns_both_sides() {
        let s = eval_double_pawns(&Board::default());
        assert_eq!((s.mg, s.eg), (0, 0));
        let s = eval_double_pawns(&Board::from_str("4k3/8/8/8/8/P7/P7/4K3 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-19, -34));
        let s = eval_double_pawns(&Board::from_str("4k3/8/8/8/8/P7/P7/4K3 b - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (19, 34));
        let s = eval_double_pawns(&Board::from_str("4k3/8/8/8/3P4/3P4/3P4/4K3 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-32, -18));
        let s = eval_double_pawns(&Board::from_str("4k3/1p6/1p6/8/8/P7/P7/4K3 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-9, -7));
    }

    #[test]
    fn eval_king_shelter_both_sides() {
        let s = eval_king_shelter(&Board::default());
        assert_eq!((s.mg, s.eg), (0, 0));
        let s = eval_king_shelter(&Board::from_str("4k3/8/8/8/8/8/5PPP/6K1 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (107, -43));
        let s = eval_king_shelter(&Board::from_str("4k3/8/8/8/8/8/5PPP/6K1 b - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-107, 43));
        let s = eval_king_shelter(&Board::from_str("6k1/5ppp/8/8/8/8/8/4K3 b - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (107, -43));
    }

    #[test]
    fn eval_king_shelter_pawn_ranks() {
        let s = eval_king_shelter(&Board::from_str("4k3/8/8/8/8/6P1/5P2/6K1 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (55, -6));
        let s = eval_king_shelter(&Board::from_str("4k3/8/8/8/7P/6K1/6P1/8 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (29, 1));
        let s = eval_king_shelter(&Board::from_str("4k3/8/8/8/8/8/PP6/K7 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (73, -34));
        let s = eval_king_shelter(&Board::from_str("4k3/8/8/8/8/5N2/6PP/6K1 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (73, -34));
    }

    #[test]
    fn eval_pawn_storm_both_sides() {
        let s = eval_pawn_storm(&Board::default());
        assert_eq!((s.mg, s.eg), (0, 0));
        let s = eval_pawn_storm(&Board::from_str("4k3/8/8/8/6p1/7p/5PPP/6K1 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-46, 13));
        let s = eval_pawn_storm(&Board::from_str("4k3/8/8/8/6p1/7p/5PPP/6K1 b - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (46, -13));
        let s = eval_pawn_storm(&Board::from_str("6k1/5ppp/7P/6P1/8/8/8/4K3 b - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-46, 13));
    }

    #[test]
    fn eval_pawn_storm_pawn_ranks() {
        let s = eval_pawn_storm(&Board::from_str("4k3/8/8/8/8/6K1/6p1/8 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-39, -14));
        let s = eval_pawn_storm(&Board::from_str("4k3/8/8/8/5p2/8/6PP/6K1 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-72, 23));
        let s = eval_pawn_storm(&Board::from_str("4k3/8/8/8/8/p7/PP6/K7 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-26, -23));
        let s = eval_pawn_storm(&Board::from_str("r1bq1rk1/pp2bppp/2n1pn2/3p4/2PP4/2N1PN2/PP1B1PPP/R2QKB1R w KQ - 0 8").unwrap());
        assert_eq!((s.mg, s.eg), (51, -11));
    }

    #[test]
    fn eval_king_safety_both_sides() {
        let s = eval_king_safety(&Board::default());
        assert_eq!((s.mg, s.eg), (0, 0));
        let s = eval_king_safety(&Board::from_str("6k1/8/8/8/6bn/8/5PPP/6K1 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-14, -9));
        let s = eval_king_safety(&Board::from_str("6k1/8/8/8/6bn/8/5PPP/6K1 b - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (14, 9));
        let s = eval_king_safety(&Board::from_str("6k1/5ppp/8/6BN/8/8/8/6K1 b - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-14, -9));
    }

    #[test]
    fn eval_king_safety_attack_units() {
        let s = eval_king_safety(&Board::from_str("6k1/8/8/8/7n/8/5PPP/6K1 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (0, 0));
        let s = eval_king_safety(&Board::from_str("6k1/8/8/2q5/7n/8/5PPP/6K1 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-14, -13));
        let s = eval_king_safety(&Board::from_str("4k3/8/8/8/q7/2q5/3PPP2/4K3 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-96, -24));
        let s = eval_king_safety(&Board::from_str("4k3/8/5q2/2q5/4K3/8/3PPP2/8 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-264, -173));
        let s = eval_king_safety(&Board::from_str("r1b2rk1/ppp2ppp/2n5/3q4/3P4/2PB1N2/PP3PPP/R2Q1RK1 w - - 0 1").unwrap());
        assert_eq!((s.mg, s.eg), (-14, -9));
    }

    #[test]
    fn negamax_mate_in_one_white() {
        let (mv, score) = search("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1", 2);
        assert_eq!(mv, Some(ChessMove::new(Square::A1, Square::A8, None)));
        assert_eq!(score, 100_000 - 1);
    }

    #[test]
    fn negamax_mate_in_one_black() {
        let (mv, score) = search("r5k1/8/8/8/8/8/5PPP/6K1 b - - 0 1", 2);
        assert_eq!(mv, Some(ChessMove::new(Square::A8, Square::A1, None)));
        assert_eq!(score, 100_000 - 1);
    }

    #[test]
    fn negamax_takes_hanging_queen() {
        let (mv, _) = search("4k3/8/8/3q4/4P3/8/8/4K3 w - - 0 1", 2);
        assert_eq!(mv, Some(ChessMove::new(Square::E4, Square::D5, None)));
    }

    #[test]
    fn repetition_is_a_draw() {
        // the only move is Kg8 and then Ra8 is mate, unless Kg8 repeats a position
        let board = Board::from_str("7k/R7/6K1/8/8/8/8/8 b - - 0 1").unwrap();
        let repeated = board.make_move_new(ChessMove::new(Square::H8, Square::G8, None)).get_hash();

        let (_, score, _) = run(board, 2, &mut HashMap::new());
        assert_eq!(score, -100_000 + 2);

        let mut history = vec![repeated, board.get_hash()];
        let (_, score, _) = run_history(board, 2, &mut HashMap::new(), &mut history);
        assert_eq!(score, 0);
        assert_eq!(history, vec![repeated, board.get_hash()]);
    }

    #[test]
    fn repetition_is_avoided_when_winning() {
        // two rooks, both Ra7 and Rb7 mate in 2
        let board = Board::from_str("7k/8/8/8/8/8/R7/1R4K1 w - - 0 1").unwrap();
        let (first, score, _) = run(board, 3, &mut HashMap::new());
        assert_eq!(score, 100_000 - 3);

        let repeated = board.make_move_new(first.unwrap()).get_hash();
        let (second, score, _) = run_history(board, 3, &mut HashMap::new(), &mut vec![repeated, board.get_hash()]);
        assert_ne!(second, first);
        assert_eq!(score, 100_000 - 3);
    }

    #[test]
    fn repetition_is_a_draw_when_cached() {
        let board = Board::from_str("7k/R7/6K1/8/8/8/8/8 b - - 0 1").unwrap();
        let repeated = board.make_move_new(ChessMove::new(Square::H8, Square::G8, None)).get_hash();
        let mut cache = HashMap::new();
        run(board, 2, &mut cache);
        assert!(cache.contains_key(&repeated));

        let (_, score, _) = run_history(board, 2, &mut cache, &mut vec![repeated, board.get_hash()]);
        assert_eq!(score, 0);
    }

    #[test]
    fn killer_moves_are_saved() {
        let mut killer_moves = vec![(EMPTY, EMPTY); 4];
        run_killers(START, 4, &mut killer_moves);
        // the root has a full window so it never cuts
        assert_eq!(killer_moves[0], (EMPTY, EMPTY));
        for (first, second) in &killer_moves[1..] {
            assert_eq!(first.popcnt(), 1);
            assert!(second.popcnt() <= 1);
            assert_ne!(first, second);
        }
        // a second killer moves the first one to the second slot
        assert_ne!(killer_moves[3].1, EMPTY);
    }

    #[test]
    fn killer_moves_are_searched_first() {
        // both Ra7 and Rb7 mate in 2, so the one searched first is picked
        let fen = "7k/8/8/8/8/8/R7/1R4K1 w - - 0 1";
        let (a7, b7) = (BitBoard::from_square(Square::A7), BitBoard::from_square(Square::B7));
        for (killer, dest) in [((a7, EMPTY), Square::A7), ((b7, EMPTY), Square::B7), ((EMPTY, a7), Square::A7), ((EMPTY, b7), Square::B7), ((b7, a7), Square::B7)] {
            let mut killer_moves = vec![(EMPTY, EMPTY); 3];
            killer_moves[0] = killer;
            let (mv, score) = run_killers(fen, 3, &mut killer_moves);
            assert_eq!(mv.unwrap().get_dest(), dest);
            assert_eq!(score, 100_000 - 3);
        }
    }

    #[test]
    fn killer_moves_keep_the_score() {
        for fen in [START, KIWIPETE] {
            let mut killer_moves = vec![(EMPTY, EMPTY); 4];
            let (_, cold) = run_killers(fen, 4, &mut killer_moves);
            let (_, warm) = run_killers(fen, 4, &mut killer_moves);
            assert_eq!(cold, warm);
        }
    }

    #[test]
    fn cache_fills_during_search() {
        let mut cache = HashMap::new();
        let (mv, _, time) = run(Board::default(), 4, &mut cache);
        println!("depth 4: {:?}, {} cache entries", time, cache.len());
        assert!(mv.is_some());
        assert!(!cache.is_empty());
    }

    #[test]
    fn cache_entries_are_sane() {
        let depth = 4;
        let mut cache = HashMap::new();
        run(Board::default(), depth, &mut cache);
        let bad: Vec<i32> = cache.values().map(|e| e.score).filter(|s| s.abs() > 100_000).collect();
        println!("{} entries, {} with an out of range score", cache.len(), bad.len());
        assert!(cache.values().all(|e| e.depth <= depth));
        assert!(bad.is_empty(), "cached scores outside +-100_000: {:?}", &bad[..bad.len().min(10)]);
    }

    #[test]
    fn warm_cache_gives_same_result() {
        let board = Board::from_str(KIWIPETE).unwrap();
        let mut cache = HashMap::new();
        let (cold_mv, cold_score, cold_time) = run(board, 4, &mut cache);
        let cold_entries = cache.len();
        let (warm_mv, warm_score, warm_time) = run(board, 4, &mut cache);
        println!("cold: {:?} {} entries | warm: {:?} {} entries", cold_time, cold_entries, warm_time, cache.len());
        assert_eq!((cold_mv, cold_score), (warm_mv, warm_score));
    }

    #[test]
    fn search_time_by_depth() {
        for fen in [START, KIWIPETE] {
            println!("{fen}");
            for depth in 1..=4 {
                let mut cache = HashMap::new();
                let (mv, score, time) = run(Board::from_str(fen).unwrap(), depth, &mut cache);
                println!("  depth {depth}: {:>10.2?}  score {score:>7}  move {}  entries {}", time, mv.unwrap(), cache.len());
            }
        }
    }
}
