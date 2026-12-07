#![allow(dead_code)]

mod bitboard;
mod board;
mod types;
mod movegen;

fn main() {

    println!("{:?}", movegen::knight_attacks(
        types::Square::from_algebraic("e4").unwrap())
    );

}
