#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Game {
    pub board: [[Option<Piece>; 8]; 8],
    pub castling: CanCastle,
    pub en_passant_target: Option<(u8, u8)>,
    pub colour_to_move: Colour,
}

impl Game {
    pub fn new() -> Self {
        #[rustfmt::skip]
        let board = [
            [BLACK_ROOK, BLACK_KNIGHT, BLACK_BISHOP, BLACK_QUEEN, BLACK_KING, BLACK_BISHOP, BLACK_KNIGHT, BLACK_ROOK],
            [BLACK_PAWN; 8],
            [EMPTY; 8],
            [EMPTY; 8],
            [EMPTY; 8],
            [EMPTY; 8],
            [WHITE_PAWN; 8],
            [WHITE_ROOK, WHITE_KNIGHT, WHITE_BISHOP, WHITE_QUEEN, WHITE_KING, WHITE_BISHOP, WHITE_KNIGHT, WHITE_ROOK],
        ];

        let castling = CanCastle {
            white_kingside: true,
            white_queenside: true,
            black_kingside: true,
            black_queenside: true,
        };

        Game {
            board,
            castling,
            en_passant_target: None,
            colour_to_move: Colour::White,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Piece {
    pub kind: PieceType,
    pub colour: Colour,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct CanCastle {
    pub white_kingside: bool,
    pub white_queenside: bool,
    pub black_kingside: bool,
    pub black_queenside: bool,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PieceType {
    Pawn,
    Knight,
    Bishop,
    Rook,
    King,
    Queen,
}

impl PieceType {
    pub fn code(&self) -> &'static str {
        match self {
            PieceType::Pawn => "P",
            PieceType::Knight => "N",
            PieceType::Bishop => "B",
            PieceType::Rook => "R",
            PieceType::King => "K",
            PieceType::Queen => "Q",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Colour {
    White,
    Black,
}

impl Colour {
    pub fn code(&self) -> &'static str {
        match self {
            Colour::White => "w",
            Colour::Black => "b",
        }
    }
}

pub const WHITE_PAWN:   Option<Piece> = Some(Piece { kind: PieceType::Pawn,     colour: Colour::White });
pub const WHITE_KNIGHT: Option<Piece> = Some(Piece { kind: PieceType::Knight,   colour: Colour::White });
pub const WHITE_BISHOP: Option<Piece> = Some(Piece { kind: PieceType::Bishop,   colour: Colour::White });
pub const WHITE_ROOK:   Option<Piece> = Some(Piece { kind: PieceType::Rook,     colour: Colour::White });
pub const WHITE_KING:   Option<Piece> = Some(Piece { kind: PieceType::King,     colour: Colour::White });
pub const WHITE_QUEEN:  Option<Piece> = Some(Piece { kind: PieceType::Queen,    colour: Colour::White });

pub const BLACK_PAWN:   Option<Piece> = Some(Piece { kind: PieceType::Pawn,     colour: Colour::Black });
pub const BLACK_KNIGHT: Option<Piece> = Some(Piece { kind: PieceType::Knight,   colour: Colour::Black });
pub const BLACK_BISHOP: Option<Piece> = Some(Piece { kind: PieceType::Bishop,   colour: Colour::Black });
pub const BLACK_ROOK:   Option<Piece> = Some(Piece { kind: PieceType::Rook,     colour: Colour::Black });
pub const BLACK_KING:   Option<Piece> = Some(Piece { kind: PieceType::King,     colour: Colour::Black });
pub const BLACK_QUEEN:  Option<Piece> = Some(Piece { kind: PieceType::Queen,    colour: Colour::Black });

pub const EMPTY: Option<Piece> = None;
