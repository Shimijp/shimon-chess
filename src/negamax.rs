use std::cmp::max;
use std::collections::HashMap;
use chess::{get_bishop_moves, get_king_moves, get_knight_moves, get_pawn_attacks, get_rook_moves, BitBoard, Board, ChessMove, MoveGen, Piece, EMPTY};
use chess::Piece::King;
use crate::eval::{calc_sum_phase, eval_mv, eval_pos, Score};
pub(crate) fn lva_mvv_masks_no_empty( board: &Board)->[BitBoard; 36]{
    let mut res = [EMPTY; 36];
    let color = board.side_to_move();
    let opp = !color;
    let mine = board.color_combined(color);
    let theirs = board.color_combined(opp);
    let blockers = *board.combined();
    let maskes = [board.pieces(Piece::Pawn),board.pieces(Piece::Knight), board.pieces(Piece::Bishop), board.pieces(Piece::Rook), board.pieces(Piece::Queen), board.pieces(King)];

    for (attacker, pmask) in maskes.iter().enumerate(){
        for square in **pmask & mine{
            let threats = match attacker{
                0 => get_pawn_attacks(square, color, *theirs),
                1 => get_knight_moves(square),
                2 => get_bishop_moves(square, blockers),
                3 => get_rook_moves(square, blockers),
                4 => get_rook_moves(square, blockers) | get_bishop_moves(square, blockers),
                _ => get_king_moves(square)
            } & theirs;

            for (victim, vmask) in maskes.iter().rev().enumerate(){
                res[victim * 6 + attacker] |= threats & **vmask;
            }
        }
    }



    res
}
pub(crate) fn lva_mvv_masks_empty( board: &Board)->[BitBoard; 37]{
    let mut res = [EMPTY; 37];
    let color = board.side_to_move();
    let opp = !color;
    let mine = board.color_combined(color);
    let theirs = board.color_combined(opp);
    let blockers = *board.combined();
    let maskes = [board.pieces(Piece::Pawn),board.pieces(Piece::Knight), board.pieces(Piece::Bishop), board.pieces(Piece::Rook), board.pieces(Piece::Queen), board.pieces(Piece::King)];

    for (attacker, pmask) in maskes.iter().enumerate(){
        for square in **pmask & mine{
            let threats = match attacker{
                0 => get_pawn_attacks(square, color, *theirs),
                1 => get_knight_moves(square),
                2 => get_bishop_moves(square, blockers),
                3 => get_rook_moves(square, blockers),
                4 => get_rook_moves(square, blockers) | get_bishop_moves(square, blockers),
                _ => get_king_moves(square)
            } & theirs;

            for (victim, vmask) in maskes.iter().rev().enumerate(){
                res[victim * 6 + attacker] |= threats & **vmask;
            }
        }
    }
    res[36] = !EMPTY;

    res
}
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
/*pub fn search(board: Board, max_depth: usize) -> Option<ChessMove>{

    let mut best_move :Option<ChessMove> = None;
    let mut hash : HashMap<u64,CacheEntry> =  HashMap::new();
    let mut score = Score::default();
    for sq in ALL_SQUARES
    {
        if let Some(pce) = board.piece_on(sq)
        {
            let color = board.color_on(sq).unwrap();
            let value = get_piece_value(pce, sq, color);

            score = match color {
                Color::White => score + value,
                Color::Black => score - value
            };
        }
    }


    let mut moves_vec : Vec<ChessMove> = MoveGen::new_legal(&board).collect();
    let mut frame = Frame::new(board,score, Some(*moves_vec.get(0).unwrap()), None,1, -1_000_000,-1_000_000, 1_000_000 );
    best_move = negamax(&mut frame,max_depth,&mut hash);
    moves_vec.remove(0);
    for mv in moves_vec{
        if let Some(best) = best_move{
            let new_frame = Frame::new(
                board,
                frame.score,
                best_move,
                None,
                1,
                frame.best_score,
                frame.alpha,
                frame.beta
            );

        }
    }



    best_move
}
*/impl Frame {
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
    fn update_best_move(&mut self, best_score: i32, mv: ChessMove){
        if -best_score > self.best_score
        {
            self.best_score = -best_score;
            self.best_move = Some(mv);
        }

    }
}


fn q_search(frame: &mut Frame, rdepth :usize)
{

    if frame.update_game_status(){ return }
    frame.update_best_score();
    frame.update_alpha();
    if frame.is_pruning() { return }
    if rdepth == 0{ return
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

        while let Some(mv) = frame.moves.next(){
            let new_board = frame.board.make_move_new(mv);
            let mut new_frame = Frame::create_child(&frame, mv, &new_board);
            q_search(&mut new_frame, rdepth -1);
            frame.update_best_move(new_frame.best_score, mv);

            frame.update_alpha();

            if frame.is_pruning()
            {
                return
            }
        }

    }






}



pub fn negamax(frame: &mut Frame, max_depth: usize, cache : &mut HashMap<u64, CacheEntry>) -> Option<ChessMove>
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


        while let Some(mv) = frame.moves.next(){




            let new_board = frame.board.make_move_new(mv);
            let hash = new_board.get_hash();
            if let Some(entry) = cache.get(&hash){
                let remaining_depth = max_depth - frame.depth;
                if entry.depth >= remaining_depth{
                    frame.update_best_move(entry.score,mv);
                    frame.update_alpha();
                    if frame.is_pruning()
                    {
                        return frame.best_move
                    }

                    continue;
                }



            }



            let mut new_frame = Frame::create_child(&frame, mv,  &new_board);


            negamax(&mut new_frame, max_depth, cache);

            if -frame.beta < new_frame.best_score && new_frame.best_score < -frame.alpha{
                let cache_entry = CacheEntry::new(new_frame.best_move, max_depth-frame.depth, new_frame.best_score);
                cache.insert(new_board.get_hash(), cache_entry);
            }

            frame.update_best_move(new_frame.best_score,mv);


           frame.update_alpha();

            if frame.is_pruning()
            {
                return frame.best_move
            }


        }
    }

    frame.best_move
}


