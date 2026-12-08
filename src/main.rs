#![allow(dead_code)]

use crate::bitboard::BitBoard;

mod bitboard;
mod board;
mod types;
mod movegen;

fn main() {

    movegen::init_sliders();

    let random = BitBoard((1u64 << 44) | (1u64 << 30));

    println!("{:?}", movegen::rook_attacks(
        types::Square::from_algebraic("e4").unwrap(), random)
    );

}
