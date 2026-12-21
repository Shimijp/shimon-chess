use std::arch::x86_64::_subborrow_u32;
use chess::{Board, ChessMove, MoveGen, Square};
use schess::eval::{eval_mv};

fn main() {
    let mut board = Board::default();
    let mut movegen = MoveGen::new_legal(&board);

    for mv in &mut movegen{
        println!("{:?}", mv);
        println!("eval : {:?}", eval_mv(mv, &board));
    }
    let mv = ChessMove::new(Square::E2,Square::E4, None );
    board.make_move_new(mv );

}
