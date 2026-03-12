mod init;
use crate::init::*;
use macroquad::prelude::*;
use std::collections::HashMap;

const COLOURS: [Colour; 2] = [Colour::White, Colour::Black];
const PIECE_TYPES: [PieceType; 6] = [
    PieceType::Pawn,
    PieceType::Knight,
    PieceType::Bishop,
    PieceType::Rook,
    PieceType::King,
    PieceType::Queen,
];

const BLACK: Color = Color::new(50.0/255.0, 90.0/255.0, 50.0/255.0, 1.0);
const SQUARE_SIZE: f32 = 60.0 ;


fn draw_board() {
    for column in 0..8 {
        for row in 0..8 {
            let colour = if (column + row) % 2 == 0 { WHITE } else { BLACK };
            draw_rectangle(
                SQUARE_SIZE * row as f32,
                SQUARE_SIZE * column as f32,
                SQUARE_SIZE,
                SQUARE_SIZE,
                colour,
            );
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "chess".to_string(),
        window_width: 480,
        window_height: 480,
        window_resizable: false,
        ..Default::default()
    }
}

async fn load_textures() -> HashMap<(PieceType, Colour), Texture2D> {
    let mut textures = HashMap::new();
    for &colour in &COLOURS {
        for &kind in &PIECE_TYPES {
            let filename = format!("images/{}{}.png", colour.code(), kind.code());
            let texture = load_texture(&filename).await.unwrap();
            textures.insert((kind, colour), texture);
        }
    }
    textures
}

#[macroquad::main(window_conf)]
async fn main() {
    let game = Game::new();
    println!("{:?}", game.board);

    let textures = load_textures().await;

    loop {
        clear_background(BLACK);
        draw_board();
        for y in 0..8 {
            for x in 0..8 {
                if let Some(piece) = game.board[x][y] {
                let texture = textures.get(&(piece.kind, piece.colour)).unwrap();
                let x_pos: f32 = x as f32 * 60.0;
                let y_pos: f32 = y as f32 * 60.0;
                draw_texture(texture, y_pos, x_pos, WHITE);
                }
            }
        } 
        next_frame().await;
    }
}
