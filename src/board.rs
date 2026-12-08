use std::fmt;
use crate::bitboard::BitBoard;
use crate::movegen::{bishop_attacks, king_attacks, knight_attacks, pawn_attacks, rook_attacks};
use crate::types::{Color, PieceType, CastlingRights, Piece, Square};

pub const DEFAULT_START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

pub struct Board {
    pub pieces: [[BitBoard; 6]; 2],
    pub occupancies: [BitBoard; 3],
    pub side_to_move: Color,
    pub castling_rights: CastlingRights,
    pub en_passant: Option<Square>,
    pub halfmove: u8,
    pub fullmove_number: u16,
    pub mailbox: [Option<Piece>; 64]
}

impl Board {
    pub fn empty() -> Self {
        Self {
            pieces: [[BitBoard::EMPTY; 6]; 2],
            occupancies: [BitBoard::EMPTY; 3],
            side_to_move: Color::White,
            castling_rights: CastlingRights::NONE,
            en_passant: None,
            halfmove: 0,
            fullmove_number: 1,
            mailbox: [None; 64]
        }
    }

    pub fn load_fen(fen: &str) -> Result<Self, &'static str> {
        let mut board = Self::empty();
        let fen_parts: Vec<&str> = fen.split_whitespace().collect();
        if fen_parts.len() < 4 {
            return Err("Invalid FEN: expected at least 4 fields");
        }

        let mut rank: u8 = 7;
        let mut file: u8 = 0;

        // pull out the pieces
        for ch in fen_parts[0].chars() {
            match ch {
                '/' => {
                    if rank == 0 { return Err("Invalid FEN: too many ranks"); }
                    rank -= 1;
                    file = 0;
                }
                '1'..='8' => {
                    file += ch.to_digit(10).unwrap() as u8;
                }
                _ => {
                    if file >= 8 { return Err("Invalid FEN: too many files in rank"); }
                    let piece = match ch {
                        'P' => Piece::new(Color::White, PieceType::Pawn),
                        'N' => Piece::new(Color::White, PieceType::Knight),
                        'B' => Piece::new(Color::White, PieceType::Bishop),
                        'R' => Piece::new(Color::White, PieceType::Rook),
                        'Q' => Piece::new(Color::White, PieceType::Queen),
                        'K' => Piece::new(Color::White, PieceType::King),
                        'p' => Piece::new(Color::Black, PieceType::Pawn),
                        'n' => Piece::new(Color::Black, PieceType::Knight),
                        'b' => Piece::new(Color::Black, PieceType::Bishop),
                        'r' => Piece::new(Color::Black, PieceType::Rook),
                        'q' => Piece::new(Color::Black, PieceType::Queen),
                        'k' => Piece::new(Color::Black, PieceType::King),
                        _ => return Err("Invalid FEN: unknown piece character")
                    };
                    let sq = Square::from_coords(file, rank);
                    board.set_piece(piece, sq);
                    file += 1;
                }
            }
        }

        // side to move
        board.side_to_move = match fen_parts[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err("Invalid FEN: side to move must be 'w' or 'b'")
        };

        // castling
        if fen_parts[2] != "-" {
            for ch in fen_parts[2].chars() {
                match ch {
                    'K' => board.castling_rights.set(CastlingRights::WK),
                    'Q' => board.castling_rights.set(CastlingRights::WQ),
                    'k' => board.castling_rights.set(CastlingRights::BK),
                    'q' => board.castling_rights.set(CastlingRights::BQ),
                    _ => { return Err("Invalid FEN: invalid castling setting") }
                }
            }
        }

        if fen_parts[3] != "-" {
            let bytes = fen_parts[3].as_bytes();
            if bytes.len() != 2 { return Err("Invalid FEN: invalid en_passant square") }
            let ep_file = bytes[0].wrapping_sub(b'a');
            let ep_rank = bytes[1].wrapping_sub(b'1');
            if ep_file >= 8 || ep_rank >= 8 { return Err("Invalid FEN: en_passant square out of bounds") }
            board.en_passant = Some(Square::from_coords(ep_file, ep_rank));
        }

        if let Some(halfmove) = fen_parts.get(4) {
            board.halfmove = halfmove.parse().map_err(|_| "Invalid FEN: invalid halfmove clock")?;
        }

        if let Some(fullmove) = fen_parts.get(5) {
            board.fullmove_number = fullmove.parse().map_err(|_| "Invalid FEN: invalid fullmove number")?;
        }

        Ok(board)
    }


    pub fn set_piece(&mut self, piece: Piece, sq: Square) {
        self.pieces[piece.color() as usize][piece.ptype() as usize].set_bit(sq);
        self.occupancies[piece.color() as usize].set_bit(sq);
        self.occupancies[2].set_bit(sq);
        self.mailbox[sq.usize()] = Some(piece);
    }

    pub fn rem_piece(&mut self, sq: Square) {
        if let Some(piece) = self.mailbox[sq.usize()].take() {
            self.pieces[piece.color() as usize][piece.ptype() as usize].pop_bit(sq);
            self.occupancies[piece.color() as usize].pop_bit(sq);
            self.occupancies[2].pop_bit(sq);
        }
    }

    pub fn get_piecebb(&self, color: Color, pt: PieceType) -> BitBoard {
        self.pieces[color as usize][pt as usize]
    }

    pub fn get_mut_piecebb(&mut self, color: Color, pt: PieceType) -> &mut BitBoard {
        &mut self.pieces[color as usize][pt as usize]
    }


    pub fn is_square_attacked(&self, sq: Square, color: Color) -> bool {
        let blockers = self.occupancies[2];

        if !(pawn_attacks(!color, sq) & self.get_piecebb(color, PieceType::Pawn)).is_empty() {
            return true;
        } 
        if !(knight_attacks(sq) & self.get_piecebb(color, PieceType::Knight)).is_empty() {
            return true;
        }
        if !(king_attacks(sq) & self.get_piecebb(color, PieceType::King)).is_empty() {
            return true;
        }

        let diag = self.get_piecebb(color, PieceType::Bishop)
            | self.get_piecebb(color, PieceType::Queen);
        if !(bishop_attacks(sq, blockers) & diag).is_empty() {
            return true;
        }

        let ortho = self.get_piecebb(color, PieceType::Rook)
            | self.get_piecebb(color, PieceType::Queen);
        if !(rook_attacks(sq, blockers) & ortho).is_empty() {
            return true;
        }

        false
    }

    pub fn in_check(&self, color: Color) -> bool {
        let king_sq = Square(self.get_piecebb(color, PieceType::King).0.trailing_zeros() as u8);
        self.is_square_attacked(king_sq, !color)
    }


    
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for rank in (0..8).rev() {
            let mut empty_count = 0;
            for file in 0..8 {
                let sq = (rank * 8 + file) as usize;
                match self.mailbox[sq] {
                    Some(piece) => {
                        if empty_count > 0 {
                            write!(f, "{}", empty_count)?;
                            empty_count = 0;
                        }
                        write!(f, "{}", piece)?;
                    }
                    None => empty_count += 1,
                }
            }
            if empty_count > 0 {
                write!(f, "{}", empty_count)?;
            }
            if rank > 0 {
                write!(f, "/")?;
            }
        }

        let side = match self.side_to_move {
            Color::White => 'w',
            Color::Black => 'b'
        };
        write!(f, " {} ", side)?;

        write!(f,"{}", self.castling_rights)?;

        match self.en_passant {
            Some(sq) => {
                write!(f, " {}", sq)?;
            }
            None => write!(f, " -")?
        }

        write!(f, " {} {}", self.halfmove, self.fullmove_number)
    }
}


