use crate::types::{Color, Square};
use crate::bitboard::{BitBoard};

pub const FILE_A: u64 = 0x0101_0101_0101_0101;
pub const FILE_B: u64 = FILE_A << 1;
pub const FILE_G: u64 = FILE_A << 6;
pub const FILE_H: u64 = FILE_A << 7;
pub const FILE_AB: u64 = FILE_A | FILE_B;
pub const FILE_GH: u64 = FILE_G | FILE_H;

pub static PAWN_ATKS: [[BitBoard; 64]; 2] = init_pawn_attacks();
pub static KNIGHT_ATKS: [BitBoard; 64] = init_knight_attacks();
pub static KING_ATKS: [BitBoard; 64] = init_king_attacks();

const fn init_pawn_attacks() -> [[BitBoard; 64]; 2] {
    let mut table = [[BitBoard::EMPTY; 64]; 2];
    let mut sq: usize = 0;
    while sq < 64 {
        let bb: u64 = 1u64 << sq;

        let white_atks: u64 = ((bb << 7) & !FILE_H) | ((bb << 9) & !FILE_A);
        let black_atks: u64 = ((bb >> 7) & !FILE_A) | ((bb >> 9) & !FILE_H);

        table[Color::White as usize][sq] = BitBoard(white_atks);
        table[Color::Black as usize][sq] = BitBoard(black_atks);

        sq += 1;
    }
    table
}

const fn init_knight_attacks() -> [BitBoard; 64] {
    let mut table: [BitBoard; 64] = [BitBoard::EMPTY; 64];
    let mut sq: usize = 0;
    while sq < 64 {
        let bb: u64 = 1u64 << sq;
        let atks: u64 = ((bb << 17) & !FILE_A)
            | ((bb << 15) & !FILE_H)
            | ((bb << 10) & !FILE_AB)
            | ((bb << 6)  & !FILE_GH)
            | ((bb >> 6)  & !FILE_AB)
            | ((bb >> 10) & !FILE_GH)
            | ((bb >> 15) & !FILE_A)
            | ((bb >> 17) & !FILE_H);
        table[sq] = BitBoard(atks);
        sq += 1;
    }
    table
}

const fn init_king_attacks() -> [BitBoard; 64] {
    let mut table: [BitBoard; 64] = [BitBoard::EMPTY; 64];
    let mut sq: usize = 0;
    while sq < 64 {
        let bb: u64 = 1u64 << sq;
        let atks: u64 = (bb << 8)
            | (bb >> 8)
            | ((bb << 1) & !FILE_A)
            | ((bb >> 1) & !FILE_H)
            | ((bb << 9) & !FILE_A)
            | ((bb << 7) & !FILE_H)
            | ((bb >> 7) & !FILE_A)
            | ((bb >> 9) & !FILE_H);
        table[sq] = BitBoard(atks);
        sq += 1;
    }
    table
}

#[inline(always)]
pub fn pawn_attacks(color: Color, sq: Square) -> BitBoard { PAWN_ATKS[color as usize][sq.usize()] }

#[inline(always)]
pub fn knight_attacks(sq: Square) -> BitBoard { KNIGHT_ATKS[sq.usize()] }

#[inline(always)]
pub fn king_attacks(sq: Square) -> BitBoard { KING_ATKS[sq.usize()] }

