use chess::{Board, Game};
use schess::eval::{get_piece_value, Score};
use schess::negamax::{negamax, Frame};
fn game()
{
    use chess::{ALL_FILES, ALL_RANKS, ChessMove, Color, Square};
    use std::io::{self, Write};
    use std::time::Instant;

    let mut game = Game::new();
    let max_depth = 7;

    loop {
        let board = game.current_position();
        let mut score = Score::default();

        println!();

        for &rank in ALL_RANKS.iter().rev()
        {
            print!("{}  ", rank.to_index() + 1);

            for &file in ALL_FILES.iter()
            {
                let sq = Square::make_square(rank, file);

                if let Some(pce) = board.piece_on(sq)
                {
                    let color = board.color_on(sq).unwrap();
                    let value = get_piece_value(pce, sq, color);

                    score = match color {
                        Color::White => score + value,
                        Color::Black => score - value
                    };

                    print!("{} ", pce.to_string(color));
                }
                else {
                    print!(". ");
                }
            }
            println!();
        }

        println!("\n   a b c d e f g h\n");

        if let Some(result) = game.result()
        {
            println!("Game over: {:?}", result);
            break;
        }

        if game.can_declare_draw()
        {
            game.declare_draw();
            println!("Draw!");
            break;
        }

        match board.side_to_move()
        {
            Color::White => {
                print!("Your move: ");
                io::stdout().flush().unwrap();

                let mut input = String::new();

                if io::stdin().read_line(&mut input).unwrap() == 0 {
                    break;
                }

                let input = input.trim();

                if input == "quit" {
                    break;
                }

                if !input.is_ascii() || !matches!(input.len(), 4 | 5) {
                    println!("Invalid move format");
                    continue;
                }

                match input.parse::<ChessMove>()
                {
                    Ok(mv) => {
                        if !game.make_move(mv) {
                            println!("Illegal move!");
                        }
                    },
                    Err(_) => println!("Invalid move format")
                }
            },

            Color::Black => {
                println!("Engine is thinking...");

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

                if let Some(mv) = negamax(&mut frame, max_depth)
                {
                    println!("Engine made move: {mv}");
                    println!("Time: {:?}", start.elapsed());
                    println!("Evaluation: {}", frame.best_score);

                    assert!(game.make_move(mv));
                }
                else {
                    println!("Engine returned no move");
                    break;
                }
            }
        }
    }
}
fn main() {
    game()





}
