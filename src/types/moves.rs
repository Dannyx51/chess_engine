// use std::fmt;
use crate::types::{PieceType, Square};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveFlag {
    Normal,
    DoublePawnPush,
    KingCastle,
    QueenCastle,
    Capture,
    EnPassantCapture,
    KnightPromo,
    BishopPromo,
    RookPromo,
    QueenPromo,
    KnightPromoCapture,
    BishopPromoCapture,
    RookPromoCapture,
    QueenPromoCapture
}


#[derive(Copy, Clone, PartialEq, Eq, Default, Debug)]
pub struct Move(pub u16);
// bit representations: 
// 0000 0000 000X XXXX -> FROM
// 0000 0XXX XXX0 0000 -> TO
// XXXX X000 0000 0000 -> FLAG

impl Move {
    pub const NULL: Self = Self(0);

    #[inline(always)]
    pub const fn new(from: Square, to: Square, flag: MoveFlag) -> Self {
        Self((from.0 as u16) | ((to.0 as u16) << 6) | ((flag as u16) << 12))
    }

    #[inline(always)]
    pub const fn from(self) -> Square {
        Square((self.0 & 0x3F) as u8)
    }
     
    #[inline(always)]
    pub const fn to(self) -> Square {
        Square(((self.0 >> 6) & 0x3F) as u8)
    }

    #[inline(always)]
    pub const fn is_capture(self) -> bool {
        (self.0 & (1 << 14)) != 0
    }

    #[inline(always)]
    pub const fn is_promo(self) -> bool {
        (self.0 & (1 << 15)) != 0
    }

    #[inline(always)]
    pub const fn promo_piece(self) -> Option<PieceType> {
        if !self.is_promo() { return None; }
        
        match (self.0 >> 12) & 0b11 {
            0 => Some(PieceType::Knight),
            1 => Some(PieceType::Bishop),
            2 => Some(PieceType::Rook),
            _ => Some(PieceType::Queen)
        }
    }

}