use core::fmt;
use std::{fmt::Write, ops};

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Color {
    White,
    Black
}
impl ops::Not for Color {
    type Output = Self;
    #[inline(always)]
    fn not(self) -> Self::Output{
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White
        }
    }
}

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum PieceType {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Piece(pub u8);

impl Piece {
    const COLOR_SHIFT: u8 = 3;
    const PIECE_MASK: u8 = 0b0000_0111;

    #[inline(always)]
    pub const fn new(color: Color, piece: PieceType) -> Self {
        Self(((color as u8) << Self::COLOR_SHIFT) | (piece as u8))
    }

    #[inline(always)]
    pub const fn ptype(self) -> PieceType {
        match self.0 & Self::PIECE_MASK {
            0 => PieceType::Pawn,
            1 => PieceType::Knight,
            2 => PieceType::Bishop,
            3 => PieceType::Rook,
            4 => PieceType::Queen,
            _ => PieceType::King
        }
    }

    #[inline(always)]
    pub const fn color(self) -> Color {
        if (self.0 >> Self::COLOR_SHIFT) == 0 {
            Color::White
        } else {
            Color::Black
        }
    }

}

impl fmt::Display for Piece {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        let ch = match (self.color(), self.ptype()) {
            (Color::White, PieceType::Pawn) => 'P',
            (Color::White, PieceType::Knight) => 'N',
            (Color::White, PieceType::Bishop) => 'B',
            (Color::White, PieceType::Rook) => 'R',
            (Color::White, PieceType::Queen) => 'Q',
            (Color::White, PieceType::King) => 'K',
            (Color::Black, PieceType::Pawn) => 'p',
            (Color::Black, PieceType::Knight) => 'n',
            (Color::Black, PieceType::Bishop) => 'b',
            (Color::Black, PieceType::Rook) => 'r',
            (Color::Black, PieceType::Queen) => 'q',
            (Color::Black, PieceType::King) => 'k',
        };
        f.write_char(ch)
    }
}