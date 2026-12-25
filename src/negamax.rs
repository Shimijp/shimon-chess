use std::cmp::max;
use std::collections::HashMap;
use chess::{BitBoard, Board, ChessMove, MoveGen, Piece, EMPTY};
use crate::eval::{calc_sum_phase, eval_mv, eval_pos, Score};

type KillerMoves = [(BitBoard,BitBoard)];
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
               prev_move: Option<ChessMove>,
               depth: usize,
               best_score: i32,
               alpha: i32,
               beta: i32,
    ) -> Self {
        let moves = MoveGen::new_legal(&board);

        Frame {
            board,
            moves,
            score,
            depth,
            best_score,
            best_move,
            prev_move,
            alpha,
            beta,

        }
    }
    #[inline]
    fn update_best_score(&mut self) {
        let phase = calc_sum_phase(self.board);
        let evaluation = self.score.interpolate(phase);

        self.best_score = match self.board.side_to_move() {
            chess::Color::White => evaluation,
            chess::Color::Black => -evaluation
        };
        let peval = eval_pos(&self.board);
        let pscore = peval.interpolate(phase);
        self.best_score += pscore;
    }
    #[inline]
    fn update_alpha(&mut self) {
        self.alpha = max(self.alpha, self.best_score);
    }

    #[inline]
    fn create_child(frame: &Frame, mv: ChessMove, new_board: &Board) -> Self{
        let score = eval_mv(mv, &frame.board);

        let new_score = match frame.board.side_to_move() {
            chess::Color::White => frame.score + score,
            chess::Color::Black => frame.score - score
        };

        Frame::new(
            *new_board,
            new_score,
            frame.best_move,
            Some(mv),
            frame.depth + 1,
            -1_000_000,
            -frame.beta,
            -frame.alpha,
        )

    }

    #[inline]
    fn update_game_status(&mut self) -> bool{
        if self.moves.len() == 0 {
            self.best_score = match self.board.status() {
                chess::BoardStatus::Checkmate => -100_000 + self.depth as i32,
                _ => 0
            };
            return true
        }
        false
    }

    #[inline]
    fn is_pruning(&self) -> bool{
        self.alpha >= self.beta
    }
    #[inline]
    fn update_best_move(&mut self, best_score: i32, mv: ChessMove){
        if -best_score > self.best_score
        {
            self.best_score = -best_score;
            self.best_move = Some(mv);
        }

    }
    #[inline]
    fn q_search_best_move(&mut self,rdepth : usize){
        while let Some(mv) = self.moves.next(){
            let new_board =self.board.make_move_new(mv);
            let mut new_frame = Frame::create_child(&self, mv, &new_board);

            q_search(&mut new_frame, rdepth -1);
            self.update_best_move(new_frame.best_score, mv);

            self.update_alpha();

            if self.is_pruning()
            {
                return
            }
        }
    }
    fn update_killer(&self, killer_moves: &mut KillerMoves){
        let mmv = self.best_move;
        if ! mmv.is_some() {return}
        let mv  = mmv.unwrap();
        let mv_msk = BitBoard::from_square(mv.get_dest());
        if mv_msk == killer_moves[self.depth].0 {return}
        killer_moves[self.depth].1 = killer_moves[self.depth].0;
        killer_moves[self.depth].0 = BitBoard::from_square(mv.get_dest());
    }
}


fn q_search(frame: &mut Frame, rdepth :usize)
{


    if frame.update_game_status(){ return }
    if rdepth == 0{
        frame.update_best_score();
        return
    }
    if *frame.board.checkers() != EMPTY{
        frame.best_score = -1_000_000;
        frame.best_move = None;
        frame.moves.set_iterator_mask(!EMPTY);
        frame.q_search_best_move(rdepth);
        return
    }
    frame.update_best_score();
    frame.update_alpha();
    if frame.is_pruning() { return }

    let targets = frame.board.color_combined(!frame.board.side_to_move());

    for mask in
    [*targets & *frame.board.pieces(Piece::Queen),
    *targets & *frame.board.pieces(Piece::Rook),
    *targets & *frame.board.pieces(Piece::Bishop),
    *targets & *frame.board.pieces(Piece::Knight),
    *targets & *frame.board.pieces(Piece::Pawn),
   ]{
        frame.moves.set_iterator_mask(mask);

        frame.q_search_best_move(rdepth);
        if frame.is_pruning()
        {
            return
        }

    }








}



pub fn negamax(frame: &mut Frame,
               max_depth: usize,
               cache : &mut HashMap<u64, CacheEntry>,
               history : &mut Vec<u64>,
               killer_moves : &mut KillerMoves

) -> Option<ChessMove>
{
    if frame.update_game_status(){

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
    let killer = killer_moves[frame.depth];
    for mask in [
        *targets & *frame.board.pieces(Piece::Queen),
        *targets & *frame.board.pieces(Piece::Rook),
        *targets & *frame.board.pieces(Piece::Bishop),
        *targets & *frame.board.pieces(Piece::Knight),
        *targets & *frame.board.pieces(Piece::Pawn),
        killer.0,
        killer.1,
        !EMPTY
    ]
    {
        frame.moves.set_iterator_mask(mask);
        while let Some(mv) = frame.moves.next(){
            let  new_board = frame.board.make_move_new(mv);
            let hash = new_board.get_hash();

            if history.contains(&hash){
                frame.update_best_move(0, mv);
                frame.update_alpha();
                if frame.is_pruning(){
                    return frame.best_move
                }
                continue;
            }



            if let Some(entry) = cache.get(&hash){
                let remaining_depth = max_depth - frame.depth;
                if entry.depth >= remaining_depth{
                    frame.update_best_move(entry.score,mv);
                    frame.update_alpha();
                    if frame.is_pruning()
                    {
                        if mask == !EMPTY {frame.update_killer(killer_moves)}
                        return frame.best_move
                    }

                    continue;
                }
            }


            let mut new_frame = Frame::create_child(&frame, mv,  &new_board);


            history.push(hash);

            negamax(&mut new_frame, max_depth, cache, history, killer_moves);
            history.pop();
            if -frame.beta < new_frame.best_score && new_frame.best_score < -frame.alpha{
                let cache_entry = CacheEntry::new(new_frame.best_move, max_depth-frame.depth, new_frame.best_score);
                cache.insert(new_board.get_hash(), cache_entry);
            }

            frame.update_best_move(new_frame.best_score,mv);


           frame.update_alpha();

            if frame.is_pruning()
            {
                if mask == !EMPTY {frame.update_killer(killer_moves)}

                return frame.best_move
            }


        }
    }


    frame.best_move
}


