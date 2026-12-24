use chess::{get_bishop_moves, get_file, get_knight_moves, get_rook_moves, BitBoard, Board, ChessMove, Color, File, Piece, Square, EMPTY};
use crate::tabels::*;
use std::ops::{Add,  Sub};

#[derive(Debug, Clone, Copy, Default)]
pub struct Score
{
    pub mg: i32,
    pub eg: i32,
}

impl Add for Score
{
    type Output = Self;

    #[inline]
    fn add(self, other: Self) -> Self
    {
        Self {
            mg: self.mg + other.mg,
            eg: self.eg + other.eg,
        }
    }
}

impl Sub for Score
{
    type Output = Self;

    #[inline]
    fn sub(self, other: Self) -> Self
    {
        Self {
            mg: self.mg - other.mg,
            eg: self.eg - other.eg,
        }
    }
}

impl Score
{
    #[inline]
    pub fn interpolate(&self, phase: usize) -> i32
    {
        let phase = phase.min(24) as i32;

        (self.mg * phase + self.eg * (24 - phase)) / 24
    }
}

#[inline]
pub fn pst_to_index(sq: Square, color: Color) -> usize
{
    match color {
        Color::White => sq.to_index() ^ 56,
        Color::Black => sq.to_index()
    }
}

#[inline]
pub fn get_current_eval(pce: Piece, square: Square, color: Color) -> Score
{
    let idx = pst_to_index(square, color);
    let p = pce.to_index();

    Score {
        mg: MG_TABLES[p][idx],
        eg: EG_TABLES[p][idx],
    }
}

#[inline]
pub fn get_piece_value(pce: Piece, square: Square, color: Color) -> Score
{
    let p = pce.to_index();

    let base = Score {
        mg: MG_VALUE[p],
        eg: EG_VALUE[p],
    };

    base + get_current_eval(pce, square, color)
}

pub fn eval_piece_taken(square: Square, board: &Board, color: Color) -> Score
{
    if let Some(pce) = board.piece_on(square)
    {
        return get_piece_value(pce, square, color);
    }

    Score::default()
}

#[inline]
pub fn eval_promotion(mv: ChessMove, color: Color, dest: Square) -> Score
{
    if let Some(prom) = mv.get_promotion()
    {
        let old_value = get_piece_value(Piece::Pawn, dest, color);
        let new_value = get_piece_value(prom, dest, color);

        return new_value - old_value;
    }

    Score::default()
}

pub fn eval_castling(pce: Piece, src: Square, dest: Square, color: Color) -> Score
{
    if pce != Piece::King {
        return Score::default();
    }

    let rank = src.get_rank();

    let (rook_src, rook_dest) = match (src.get_file(), dest.get_file()) {
        (File::E, File::G) => (File::H, File::F),
        (File::E, File::C) => (File::A, File::D),
        _ => return Score::default()
    };

    let current = get_current_eval(Piece::Rook, Square::make_square(rank, rook_src), color);
    let next = get_current_eval(Piece::Rook, Square::make_square(rank, rook_dest), color);

    next - current
}

pub fn eval_en_passant(pce: Piece, src: Square, dest: Square, board: &Board, color: Color) -> Score
{
    if pce != Piece::Pawn || src.get_file() == dest.get_file() || board.piece_on(dest).is_some() {
        return Score::default();
    }

    let captured = Square::make_square(src.get_rank(), dest.get_file());

    get_piece_value(Piece::Pawn, captured, color)
}

#[inline]
fn count_bitboard(bitboard: &BitBoard) -> usize
{
    bitboard.popcnt() as usize
}

pub fn calc_sum_phase(board: Board) -> usize
{
    let knights = board.pieces(Piece::Knight);
    let bishops = board.pieces(Piece::Bishop);
    let rooks = board.pieces(Piece::Rook);
    let queens = board.pieces(Piece::Queen);

    let kcnt = count_bitboard(knights);
    let bcnt = count_bitboard(bishops);
    let rcnt = count_bitboard(rooks);
    let qcnt = count_bitboard(queens);

    kcnt + bcnt + rcnt * 2 + qcnt * 4
}

pub fn eval_mv(mv: ChessMove, board: &Board) -> Score
{
    let src = mv.get_source();
    let dest = mv.get_dest();

    let pce = board.piece_on(src)
        .expect("no piece on that square");

    let color = board.color_on(src)
        .expect("no color on that square");

    let opp_color = !color;

    let current = get_current_eval(pce, src, color);
    let next = get_current_eval(pce, dest, color);
    let captured = eval_piece_taken(dest, board, opp_color);
    let promotion = eval_promotion(mv, color, dest);
    let castles = eval_castling(pce, src, dest, color);
    let en_passant = eval_en_passant(pce, src, dest, board, opp_color);

    next - current + captured + promotion + castles + en_passant
}


#[inline]
fn eval_pair_bishops(color: Color, board: &Board) -> Score{
    let bishop_mask = board.pieces(Piece::Bishop) & board.color_combined(color);
    let mut score = Score::default();
    if (bishop_mask & BitBoard(0xAA55AA55AA55AA55  )) != EMPTY && (bishop_mask & BitBoard(0x55AA55AA55AA55AA)) != EMPTY{
        score = score + Score{
            mg : 2,
            eg : 52
        };

    }

    score
}
#[inline]
fn eval_pair_knights(color: Color, board: &Board)->Score{
    let mut score = Score::default();
    let knight_mask = board.pieces(Piece::Knight) & board.color_combined(color);
    if knight_mask.popcnt() >= 2{
        score = score + Score{
            mg : 2,
            eg : 18
        };

    }
    score
}
#[inline]
fn eval_pair_rooks(color: Color, board: &Board)->Score{
    let mut score = Score::default();
    let rook_mask = board.pieces(Piece::Rook) & board.color_combined(color);
    if rook_mask.popcnt() >= 2 {
        score = score + Score{
            mg : 18,
            eg : 5
        };

    }
    score
}
pub fn eval_pairs_bonus(board: &Board) ->Score{
    let color = board.side_to_move();
    let opp = !color;
    let mut score = Score::default();
    score = score + eval_pair_bishops(color, board);
    score = score - eval_pair_bishops(opp, board);
    score = score + eval_pair_knights(color, board);
    score = score - eval_pair_knights(opp, board);
    score = score + eval_pair_rooks(color, board);
    score = score - eval_pair_rooks(opp, board);

    score


}

fn eval_bishop_mobility(board: &Board, color: Color, square: Square, pthreat : BitBoard, blockers: BitBoard) -> Score{
    let  score  = Score::default();
    let bmoves = get_bishop_moves(square, blockers);
    let occ = board.color_combined(color) ;
    let all = bmoves & !occ  &! pthreat;
    let mg_index =  BISHOP_MOBILITY[all.popcnt() as usize].0;
    let eg_index = BISHOP_MOBILITY[all.popcnt() as usize].1;




    score + Score{
        mg : mg_index,
        eg : eg_index
    }
}
fn eval_knight_mobility(board: &Board, color: Color, square: Square, pthreat: BitBoard) -> Score{
    let  score  = Score::default();
    let kmoves = get_knight_moves(square);
    let occ = board.color_combined(color) ;
    let all = kmoves & ! occ  &!pthreat;
    let mg_index =  KNIGHT_MOBILITY[all.popcnt() as usize].0;
    let eg_index = KNIGHT_MOBILITY[all.popcnt() as usize].1;




    score + Score{
        mg : mg_index,
        eg : eg_index
    }
}
fn eval_rook_mobility(board: &Board, color: Color, square: Square, pthreat: BitBoard, blockers: BitBoard) -> Score{
    let  score  = Score::default();
    let rmoves = get_rook_moves(square, blockers);
    let occ = board.color_combined(color) ;
    let all = rmoves & ! occ &!pthreat;
    let mg_index =  ROOK_MOBILITY[all.popcnt() as usize].0;
    let eg_index = ROOK_MOBILITY[all.popcnt() as usize].1;




    score + Score{
        mg : mg_index,
        eg : eg_index
    }
}
fn eval_queen_mobility(board: &Board, color: Color, square: Square, pthreat: BitBoard, blockers: BitBoard) -> Score{
    let  score  = Score::default();
    let qmoves = get_rook_moves(square, blockers) | get_bishop_moves(square, blockers);
    let occ = board.color_combined(color) ;
    let all = qmoves & ! occ & !pthreat;
    let mg_index =  QUEEN_MOBILITY[all.popcnt() as usize].0;
    let eg_index = QUEEN_MOBILITY[all.popcnt() as usize].1;




    score + Score{
        mg : mg_index,
        eg : eg_index
    }
}
fn get_threat_pawn(board : &Board, color: Color) -> BitBoard{
    let  mask = board.color_combined(color) & board.pieces(Piece::Pawn);
    let mut  naked_mask = mask.0;
    let a_file = !0x0101010101010101;
    let h_file = !0x8080808080808080;
    match color {
        Color::White => {
            naked_mask = ((naked_mask  & a_file) << 7 ) | ((naked_mask & h_file)<< 9);
        },
        Color::Black => {
            naked_mask = ((naked_mask & h_file )>> 7 ) | ((naked_mask  & a_file) >>  9);
        }
    }

    BitBoard(naked_mask)
}

fn eval_mobility_side(board: &Board, color: Color, pthreat: BitBoard, blockers: BitBoard) -> Score{
    let mut score = Score::default();

    let mine = board.color_combined(color);

    let mut kmask = board.pieces(Piece::Knight) & mine;
    let mut bmask = board.pieces(Piece::Bishop) & mine;
    let mut rmask = board.pieces(Piece::Rook) & mine;
    let mut qmask = board.pieces(Piece::Queen) & mine;
    for  square in &mut kmask{
        score =  score + eval_knight_mobility(board, color, square, pthreat);

    }
    for  square in &mut bmask{
        score =  score + eval_bishop_mobility(board, color, square, pthreat, blockers);

    }
    for  square in &mut rmask{
        score =  score + eval_rook_mobility(board, color, square, pthreat, blockers);

    }
    for  square in &mut qmask{
        score =  score + eval_queen_mobility(board, color, square, pthreat, blockers);

    }
    score
}

pub fn eval_mobility(board: &Board)->Score{

    let color = board.side_to_move();
    let mine_pawn = get_threat_pawn(board, color);
    let their_pawn = get_threat_pawn(board, !color);
    let blockers = *board.combined();
    eval_mobility_side(board, color, their_pawn, blockers) - eval_mobility_side(board, !color, mine_pawn, blockers)

}
pub fn eval_pos(board: &Board)-> Score{
    eval_mobility(board) + eval_pairs_bonus(board) + eval_double_pawns(board)
}
fn eval_double_pawn_side(board: &Board, color: Color) -> Score{

    let mut score = Score::default();
    let pawn_mask = board.color_combined(color) & board.pieces(Piece::Pawn);
    for file in chess::ALL_FILES{
        let rank_pawns = get_file(file) & pawn_mask;
        let rcount =  rank_pawns.popcnt();
        let count  =  if rcount > 0 {(rcount -1) as i32} else {0}; //to get the double ones
        let punish = match file{
            File::A | File::H =>{
                Score{
                    mg : DOUBLED_PAWN[0].0 * count,
                    eg : DOUBLED_PAWN[0].1 * count
                }

            },
            File::G | File::B =>{
                Score{
                    mg : DOUBLED_PAWN[1].0 * count,
                    eg : DOUBLED_PAWN[1].1 * count
                }
            }
            File::C | File::F =>{
                Score{
                    mg : DOUBLED_PAWN[2].0 * count,
                    eg : DOUBLED_PAWN[2].1 * count
                }
            },
            File::D | File::E =>{
                Score{
                    mg : DOUBLED_PAWN[3].0 * count,
                    eg : DOUBLED_PAWN[3].1 * count
                }
            }
        };
        score = score + punish

    }


    score
}
pub fn eval_double_pawns(board: &Board) -> Score{
    let color =  board.side_to_move();
    let opp = ! color;
    eval_double_pawn_side(board, color) - eval_double_pawn_side(board, opp)
}
/*fn eval_king_safety_size(board : &Board, color: Color) ->Score{
    let mut score = Score::default();


    score
}
*/
