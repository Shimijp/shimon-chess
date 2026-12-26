use std::io::Write;
use std::process::{Command, Stdio};

fn play(fen: &str, depth: usize) -> String
{
    let mut engine = Command::new(env!("CARGO_BIN_EXE_schess"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let input = format!("position fen {fen}\ngo depth {depth}\nquit\n");
    engine.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    String::from_utf8(engine.wait_with_output().unwrap().stdout).unwrap()
}

#[test]
fn endgame_searches_one_more_depth() {
    // mate in 2 needs depth 3
    let out = play("7k/8/8/8/8/8/R7/1R4K1 w - - 0 1", 2);
    assert!(out.contains("score mate 2"), "{out}");
    assert!(out.contains("bestmove"), "{out}");
}

#[test]
fn extra_depth_up_to_phase_15() {
    // a queen, rook and knight each is phase 14, every bishop adds 1
    let out = play("3qrbk1/5ppp/5n2/8/8/5N2/5PPP/3QR1K1 w - - 0 1", 2);
    assert!(out.contains("info depth 3 "), "{out}");
    let out = play("3qrbk1/5ppp/5n2/8/8/5N2/5PPP/3QRBK1 w - - 0 1", 2);
    assert!(out.contains("info depth 2 "), "{out}");
}
