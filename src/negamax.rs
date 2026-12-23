use std::cmp::max;
use std::collections::HashMap;
use chess::{ Board, ChessMove, MoveGen, Piece,  EMPTY};
use crate::eval::{calc_sum_phase,  eval_mv,  eval_pos, Score};

pub struct CacheEntry{
    pub best_move : Option<ChessMove>,
    pub depth :usize,
    pub score : i32,


}
impl CacheEntry{
    pub fn new(best_move: Option<ChessMove>, depth : usize , score: i32)->Self
    {
        CacheEntry{
            best_move,
            depth,
            score

        }

    }
}

pub const QS_MAX_DEPTH : usize = 4;
pub struct Frame{
    pub board: Board,
    pub moves : MoveGen,
    pub score: Score,
    pub depth : usize,
    pub best_score : i32,
    pub best_move : Option<ChessMove>,
    pub prev_move : Option<ChessMove>,
    pub alpha : i32,
    pub beta : i32,

}

impl Frame {
    pub fn new(board: Board,
               score: Score,
               best_move: Option<ChessMove>,
               prev_move : Option<ChessMove>,
               depth: usize,
               best_score: i32,
               alpha : i32,
               beta : i32,
    )-> Self{
        let moves = MoveGen::new_legal(&board);

        Frame{
            board,
            moves,
            score,
            depth ,
            best_score ,
            best_move,
            prev_move ,
            alpha,
            beta,



        }

    }



}


fn q_search(frame: &mut Frame, rdepth :usize)
{

    if frame.moves.len() == 0{
        frame.best_score = match frame.board.status() {
            chess::BoardStatus::Checkmate => -100_000 + frame.depth as i32,
            _ => 0
        };
        return

    }

    let phase = calc_sum_phase(frame.board);
    let evaluation = frame.score.interpolate(phase);

    frame.best_score = match frame.board.side_to_move() {
        chess::Color::White => evaluation,
        chess::Color::Black => -evaluation
    };
    let peval = eval_pos(&frame.board);
    let pscore = peval.interpolate(phase);
    frame.best_score += pscore;

    frame.alpha = max(frame.alpha, frame.best_score);

    if frame.alpha >= frame.beta
    {
        return
    }
    if rdepth == 0{
        return
    }
    let targets = frame.board.color_combined(!frame.board.side_to_move());

    for mask in
    [*targets & *frame.board.pieces(Piece::Queen),
    *targets & *frame.board.pieces(Piece::Rook),
    *targets & *frame.board.pieces(Piece::Bishop),
    *targets & *frame.board.pieces(Piece::Knight),
    *targets & *frame.board.pieces(Piece::Pawn),
   ]{
        frame.moves.set_iterator_mask(mask);
        for mv in &mut frame.moves{

            let score = eval_mv(mv, &frame.board);
            let new_board = frame.board.make_move_new(mv);

            let new_score = match frame.board.side_to_move() {
                chess::Color::White => frame.score + score,
                chess::Color::Black => frame.score - score
            };

            let mut new_frame = Frame::new(
                new_board,
                new_score,
                None,
                Some(mv),
                frame.depth + 1,
                -1_000_000,
                -frame.beta,
                -frame.alpha
            );
            q_search(&mut new_frame, rdepth -1);
            if -new_frame.best_score > frame.best_score
            {
                frame.best_score = -new_frame.best_score;
                frame.best_move = Some(mv);
            }

            frame.alpha = max(frame.alpha, frame.best_score);

            if frame.alpha >= frame.beta
            {
                return
            }
        }

    }






}



pub fn negamax(frame: &mut Frame, max_depth: usize, cache : &mut HashMap<u64, CacheEntry>) -> Option<ChessMove>
{
    if frame.moves.len() == 0{
        frame.best_score = match frame.board.status() {
            chess::BoardStatus::Checkmate => -100_000 + frame.depth as i32,
            _ => 0
        };
        return None

    }

    if frame.depth == max_depth
    {


        q_search(frame, QS_MAX_DEPTH);


        return None;


    }
    frame.best_score = -1_000_000;
    frame.best_move = None;
    let targets = frame.board.color_combined(!frame.board.side_to_move());


    for mask in [
        *targets & *frame.board.pieces(Piece::Queen),
        *targets & *frame.board.pieces(Piece::Rook),
        *targets & *frame.board.pieces(Piece::Bishop),
        *targets & *frame.board.pieces(Piece::Knight),
        *targets & *frame.board.pieces(Piece::Pawn),
        !EMPTY
    ]
    {

        frame.moves.set_iterator_mask(mask);

        for mv in &mut frame.moves
        {


            let new_board = frame.board.make_move_new(mv);
            let hash = new_board.get_hash();
            if let Some(entry) = cache.get(&hash){
                let remaining_depth = max_depth - frame.depth;
                if entry.depth >= remaining_depth{



                    if -entry.score > frame.best_score
                    {
                        frame.best_score = -entry.score;
                        frame.best_move = Some(mv);
                    }

                    frame.alpha = max(frame.alpha, frame.best_score);

                    if frame.alpha >= frame.beta
                    {
                        return frame.best_move
                    }

                    continue;
                }
            }
            let score = eval_mv(mv, &frame.board);

            let new_score = match frame.board.side_to_move() {
                chess::Color::White => frame.score + score,
                chess::Color::Black => frame.score - score
            };

            let mut new_frame = Frame::new(
                new_board,
                new_score,
                frame.best_move,
                Some(mv),
                frame.depth + 1,
                -1_000_000,
                -frame.beta,
                -frame.alpha
            );


            negamax(&mut new_frame, max_depth, cache);

            if -frame.beta < new_frame.best_score && new_frame.best_score < -frame.alpha{
                let cache_entry = CacheEntry::new(new_frame.best_move, max_depth-frame.depth, new_frame.best_score);
                cache.insert(new_board.get_hash(), cache_entry);
            }

            if -new_frame.best_score > frame.best_score
            {
                frame.best_score = -new_frame.best_score;
                frame.best_move = Some(mv);
            }

            frame.alpha = max(frame.alpha, frame.best_score);

            if frame.alpha >= frame.beta
            {
                return frame.best_move
            }


        }
    }

    frame.best_move
}

