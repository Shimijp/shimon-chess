use std::collections::HashMap;
use std::time::Instant;
use chess::EMPTY;
use schess::eval::{calc_sum_phase, get_piece_value, Score};
use schess::negamax::{negamax, Frame};
fn game()
{
    use std::io::{self, BufRead, Write};
    use chess::{Board, ChessMove, Color, ALL_SQUARES};


    let mut board = Board::default();
    let mut cache = HashMap::new();
    let mut history  = vec![board.get_hash()];
    for line in io::stdin().lock().lines()
    {
        let line = line.unwrap();
        let mut args = line.split_whitespace();

        match args.next().unwrap_or("") {
            "uci" => {
                println!("id name Schess");
                println!("id author Shimon");
                println!("uciok");
            },

            "isready" => println!("readyok"),

            "ucinewgame" => {
                board = Board::default();
            },

            "position" => {
                board = match args.next() {
                    Some("startpos") => Board::default(),
                    Some("fen") => {
                        let fen = args.by_ref().take(6)
                            .collect::<Vec<_>>().join(" ");

                        let Ok(pos) = fen.parse() else { continue };
                        pos
                    },
                    _ => continue
                };

                history.clear();
                history.push(board.get_hash());
                for text in args.skip(1) // skip "moves"
                {
                    let Ok(mv) = text.parse::<ChessMove>() else { break };

                    if !board.legal(mv) { break; }

                    board = board.make_move_new(mv);
                    history.push(board.get_hash());

                }
            },

            "go" => {
                let  depth = args.skip_while(|&s| s != "depth")
                    .nth(1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(7);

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

                let mut frame = Frame::new(
                    board,
                    score,
                    None,
                    None,
                    0,
                    -1_000_000,
                    -1_000_000,
                    1_000_000
                );
                let start = Instant::now();
                let eg_depth  = match calc_sum_phase(frame.board) {
                    //Were in the end game now....
                    10..=15 => depth +1,
                    5..10 => depth +2,
                    0..5 => depth + 4,
                    _ => depth
                };
                let mut killer_moves = vec![(EMPTY, EMPTY); eg_depth];

                negamax(&mut frame, eg_depth, &mut cache, &mut history, &mut killer_moves);

                let time = start.elapsed().as_millis();
                let plies = 100_000 - frame.best_score.abs();
                let uci_score = if plies < 1000 {
                    let moves = (plies + 1) / 2;
                    format!("mate {}", if frame.best_score > 0 { moves } else { -moves })
                } else {
                    format!("cp {}", frame.best_score)
                };

                match frame.best_move {
                    Some(mv) => {
                        println!("info depth {eg_depth} score {uci_score} time {time} pv {mv}");
                        println!("bestmove {mv}")
                    },
                    None => println!("bestmove 0000")
                }
            },

            "quit" => break,

            _ => {}
        }

        let _ = io::stdout().flush();
    }
}
fn main() {
    game()






}
