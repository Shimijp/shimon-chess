use chess::{Board, ChessMove, MoveGen};
use crate::eval::Score;

pub struct Frame{
    board: Board,
    moves : MoveGen,
    score: Score,
    depth : usize,
    best_score : i32,
    best_move : Option<ChessMove>,
    prev_move : Option<ChessMove>

}

impl Frame {
    pub fn new(board: Board)-> Self{
        let moves = MoveGen::new_legal(&board);
        let score = Score{mg: 0, eg : 0};
        Frame{
            board,
            moves,
            score,
            depth : 0,
            best_score : 0,
            best_move: None,
            prev_move : None,


        }

    }

}