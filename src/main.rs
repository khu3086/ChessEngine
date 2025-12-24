use chess::{Board, MoveGen};

fn main() {
    // Start from the initial chess position
    let board = Board::default();

    println!("Starting position:");
    println!("{}", board);

    // Generate all legal moves
    let mut move_gen = MoveGen::new_legal(&board);
    let mut move_count = 0;

    println!("\nLegal moves from starting position:");
    for chess_move in move_gen {
        println!("{}", chess_move);
        move_count += 1;
    }

    println!("\nTotal legal moves: {}", move_count); // Should be 20
}