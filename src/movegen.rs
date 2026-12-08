use crate::types::{Color, Square};
use crate::bitboard::{BitBoard};
use std::sync::OnceLock;


pub const FILE_A: u64 = 0x0101_0101_0101_0101;
pub const FILE_B: u64 = FILE_A << 1;
pub const FILE_G: u64 = FILE_A << 6;
pub const FILE_H: u64 = FILE_A << 7;
pub const FILE_AB: u64 = FILE_A | FILE_B;
pub const FILE_GH: u64 = FILE_G | FILE_H;

pub static PAWN_ATKS: [[BitBoard; 64]; 2] = init_pawn_attacks();
pub static KNIGHT_ATKS: [BitBoard; 64] = init_knight_attacks();
pub static KING_ATKS: [BitBoard; 64] = init_king_attacks();

static SLIDERS: OnceLock<SliderTables> = OnceLock::new();


#[inline(always)]
pub fn pawn_attacks(color: Color, sq: Square) -> BitBoard { PAWN_ATKS[color as usize][sq.usize()] }

#[inline(always)]
pub fn knight_attacks(sq: Square) -> BitBoard { KNIGHT_ATKS[sq.usize()] }

#[inline(always)]
pub fn king_attacks(sq: Square) -> BitBoard { KING_ATKS[sq.usize()] }


//////////////////
// HELPER FUNCS //
//////////////////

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

const fn rook_blocker_mask(sq: usize) -> u64 {
    let mut mask: u64 = 0u64;
    let rank: i32 = (sq / 8) as i32;
    let file: i32 = (sq % 8) as i32;

    let mut r: i32 = rank + 1;
    while r <= 6 { mask |= 1u64 << (r * 8 + file); r += 1; }
    let mut r: i32 = rank - 1;
    while r >= 1 { mask |= 1u64 << (r * 8 + file); r -= 1; }
    let mut f: i32 = file + 1;
    while f <= 6 { mask |= 1u64 << (rank * 8 + f); f += 1; }
    let mut f: i32 = file - 1;
    while f >= 1 { mask |= 1u64 << (rank * 8 + f); f -= 1; }

    mask
}

const fn bishop_blocker_mask(sq: usize) -> u64 {
    let mut mask: u64 = 0u64;
    let rank: i32 = (sq / 8) as i32;
    let file: i32 = (sq % 8) as i32;

    let (mut r, mut f) = (rank + 1, file + 1);
    while r <= 6 && f <= 6 { mask |= 1u64 << (r * 8 + f); r += 1; f += 1; }
    let (mut r, mut f) = (rank + 1, file - 1);
    while r <= 6 && f >= 1 { mask |= 1u64 << (r * 8 + f); r += 1; f -= 1; }
    let (mut r, mut f) = (rank - 1, file + 1);
    while r >= 1 && f <= 6 { mask |= 1u64 << (r * 8 + f); r -= 1; f += 1; }
    let (mut r, mut f) = (rank - 1, file - 1);
    while r >= 1 && f >= 1 { mask |= 1u64 << (r * 8 + f); r -= 1; f -= 1; }

    mask
}

const fn rook_ray_gen(sq: usize, blockers: u64) -> u64 {
    let mut atks:u64 = 0u64;
    let rank: i32 = (sq / 8) as i32;
    let file: i32 = (sq % 8) as i32;

    let mut r: i32 = rank + 1;
    while r <= 7 {
        let bit: u64 = 1u64 << (r * 8 + file);
        atks |= bit;
        if (blockers & bit) != 0 { break; }
        r += 1;
    }

    let mut r: i32 = rank - 1;
    while r >= 0 {
        let bit: u64 = 1u64 << (r * 8 + file);
        atks |= bit;
        if (blockers & bit) != 0 { break; }
        r -= 1;
    }

    let mut f: i32 = file + 1;
    while f <= 7 {
        let bit: u64 = 1u64 << (rank * 8 + f);
        atks |= bit;
        if (blockers & bit) != 0 { break; }
        f += 1;
    }

    let mut f: i32 = file - 1;
    while f >= 0 {
        let bit: u64 = 1u64 << (rank * 8 + f);
        atks |= bit;
        if (blockers & bit) != 0 { break; }
        f -= 1;
    }

    atks
}

const fn bishop_ray_gen(sq: usize, blockers: u64) -> u64 {
    let mut atks:u64 = 0u64;
    let rank: i32 = (sq / 8) as i32;
    let file: i32 = (sq % 8) as i32;

    let (mut r, mut f) = (rank + 1, file + 1);
    while r <= 7 && f <= 7 {
        let bit: u64 = 1u64 << (r * 8 + f);
        atks |= bit;
        if (blockers & bit) != 0 { break; }
        r += 1; f += 1;
    }

    let (mut r, mut f) = (rank + 1, file - 1);
    while r <= 7 && f >= 0 {
        let bit: u64 = 1u64 << (r * 8 + f);
        atks |= bit;
        if (blockers & bit) != 0 { break; }
        r += 1; f -= 1;
    }

    let (mut r, mut f) = (rank - 1, file + 1);
    while r >= 0 && f <= 7 {
        let bit: u64 = 1u64 << (r * 8 + f);
        atks |= bit;
        if (blockers & bit) != 0 { break; }
        r -= 1; f += 1;
    }

    let (mut r, mut f) = (rank - 1, file - 1);
    while r >= 0 && f >= 0 {
        let bit: u64 = 1u64 << (r * 8 + f);
        atks |= bit;
        if (blockers & bit) != 0 { break; }
        r -= 1; f -= 1;
    }

    atks
}

const fn set_occupied(idx: usize, bits_in_mask: u32, mut mask: u64) -> u64{
    let mut occupancy: u64 = 0u64;
    let mut count = 0;
    while count < bits_in_mask {
        let lsb = mask.trailing_zeros();
        mask &= mask - 1;
        if (idx & (1 << count)) != 0 {
            occupancy |= 1u64 << lsb;
        }
        count += 1;
    }
    occupancy
}

////////////////////////
// STRUCT DEFINITIONS //
////////////////////////

struct MagicEntry {
    mask: u64,
    magic: u64,
    shift: u32
}

pub struct SliderTables {
    rook_entries: [MagicEntry; 64],
    bishop_entries: [MagicEntry; 64],
    rook_attacks: Box<[[BitBoard; 4096]; 64]>,
    bishop_attacks: Box<[[BitBoard; 512]; 64]>
}

struct RNG(u64); // impl shamelessly stolen from the internet
impl RNG {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn magic_candidates(&mut self) -> u64 {
        self.next_u64() & self.next_u64()& self.next_u64()
    }
}

fn find_magic(sq: usize, is_rook: bool, rng: &mut RNG) -> (MagicEntry, Vec<BitBoard>) {
    let mask = if is_rook { rook_blocker_mask(sq) } else { bishop_blocker_mask(sq) };
    let relevant_bits = mask.count_ones();
    let table_size = 1usize << relevant_bits;
    let shift = 64 - relevant_bits;

    let mut occupancies = vec![0u64; table_size];
    let mut atks = vec![BitBoard::EMPTY; table_size];

    for i in 0..table_size {
        occupancies[i] = set_occupied(i, relevant_bits, mask);
        atks[i] = BitBoard(if is_rook {
            rook_ray_gen(sq, occupancies[i])
        } else {
            bishop_ray_gen(sq, occupancies[i])
        });
    }

    let mut used = vec![None::<BitBoard>; table_size];

    loop {
        let magic = rng.magic_candidates();
        if (mask.wrapping_mul(magic) & 0xFF00_0000_0000_0000).count_ones() < 6 { continue; }
        
        used.fill(None);
        let mut fail = false;
        
        for i in 0..table_size {
            let idx = (occupancies[i].wrapping_mul(magic) >> shift) as usize;
            match used[idx] {
                None => used[idx] = Some(atks[i]),
                Some(existing) if existing == atks[i] => {}
                Some(_) => {
                    fail = true;
                    break;
                }
            }
        }

        if !fail {
            let final_table = used.into_iter().map(|b| b.unwrap_or(BitBoard::EMPTY)).collect();
            return (MagicEntry {mask, magic, shift}, final_table);
        }

    }
}

pub fn init_sliders() -> &'static SliderTables {
    SLIDERS.get_or_init(|| {
        let mut rng = RNG(1070372);
        let mut rook_entries = std::array::from_fn(|_| MagicEntry{mask: 0,magic: 0,shift: 0});
        let mut bishop_entries = std::array::from_fn(|_| MagicEntry{mask: 0,magic: 0,shift: 0});
        let mut rook_attacks = Box::new([[BitBoard::EMPTY; 4096]; 64]);
        let mut bishop_attacks = Box::new([[BitBoard::EMPTY; 512]; 64]);
    
        for sq in 0..64 {
            let (r_entry, r_table) = find_magic(sq, true, &mut rng);
            rook_entries[sq] = r_entry;
            for (i, &bb) in r_table.iter().enumerate() {
                rook_attacks[sq][i] = bb;
            }
            
            let (b_entry, b_table) = find_magic(sq, false, &mut rng);
            bishop_entries[sq] = b_entry;
            for (i, &bb) in b_table.iter().enumerate() {
                bishop_attacks[sq][i] = bb;
            }
        }

        SliderTables { rook_entries, bishop_entries, rook_attacks, bishop_attacks }
    })
}

#[inline(always)]
pub fn rook_attacks(sq: Square, blockers: BitBoard) -> BitBoard {
    let tables = init_sliders();
    let entry = &tables.rook_entries[sq.usize()];
    let occ = blockers.0 & entry.mask;
    let idx = (occ.wrapping_mul(entry.magic) >> entry.shift) as usize;
    tables.rook_attacks[sq.usize()][idx]
}

#[inline(always)]
pub fn bishop_attacks(sq: Square, blockers: BitBoard) -> BitBoard {
    let tables = init_sliders();
    let entry = &tables.bishop_entries[sq.usize()];
    let occ = blockers.0 & entry.mask;
    let idx = (occ.wrapping_mul(entry.magic) >> entry.shift) as usize;
    tables.bishop_attacks[sq.usize()][idx]
}

#[inline(always)]
pub fn queen_attacks(sq: Square, blockers: BitBoard) -> BitBoard {
    rook_attacks(sq, blockers) | bishop_attacks(sq, blockers)
}
