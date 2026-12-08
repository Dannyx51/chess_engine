use std::fmt;
use std::ops::{Not, BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign};
use crate::types::{Square};

#[derive(Copy, Clone, PartialEq, Eq, Default)]
pub struct BitBoard(pub u64);

impl BitBoard {
    pub const EMPTY: Self = Self(0);

    #[inline(always)]
    pub const fn is_empty(self) -> bool { self.0 == 0 }

    #[inline(always)]
    pub const fn from_square(sq: Square) -> Self { Self(1u64 << sq.0) }

    #[inline(always)]
    pub const fn set_bit(&mut self, sq: Square) { self.0 |= 1u64 << sq.0; }

    #[inline(always)]
    pub const fn pop_bit(&mut self, sq: Square) { self.0 &= !(1u64 << sq.0) }

    #[inline(always)]
    pub const fn get_bit(self, sq: Square) -> bool { (self.0 & (1u64 << sq.0)) != 0 }

    #[inline(always)]
    pub const fn count(self) -> u8 { self.0.count_ones() as u8 }

}

impl Iterator for BitBoard {
    type Item = Square;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            None
        } else {
            let lsb: u8 = self.0.trailing_zeros() as u8;
            self.0 &= self.0 - 1;
            Some(Square(lsb))
        }
    }

}

impl fmt::Debug for BitBoard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f)?;
        for rank in (0..8).rev() {
            write!(f, "{} ", rank + 1)?;
            for file in 0..8 {
                let sq = rank * 8 + file;
                let symbol = if self.get_bit(Square(sq)) {'X'} else {'-'};
                write!(f, "{}", symbol)?;
            }
            writeln!(f)?;
        }
        writeln!(f, "  abcdefgh")?;
        writeln!(f, "  Bitboard: 0x{:016x}", self.0)
    }
}

// impl fmt::Display for BitBoard {}

////////////////////////////////////
///  IMPLEMENT BINARY OPERATORS  ///
////////////////////////////////////

impl Not for BitBoard {
    type Output = Self;
    #[inline(always)]
    fn not(self) -> Self { Self(!self.0) }
}

impl BitAnd for BitBoard {
    type Output = Self;
    #[inline(always)]
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl BitAndAssign for BitBoard {
    #[inline(always)]
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}

impl BitOr for BitBoard {
    type Output = Self;
    #[inline(always)]
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl BitOrAssign for BitBoard {
    #[inline(always)]
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}

impl BitXor for BitBoard {
    type Output = Self;
    #[inline(always)]
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl BitXorAssign for BitBoard {
    #[inline(always)]
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
