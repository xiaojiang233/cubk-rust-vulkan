#[path = "../src/atlas.rs"]
mod atlas;
#[path = "../src/draw.rs"]
mod draw;
#[path = "../src/game.rs"]
mod game;
#[path = "../src/text.rs"]
mod text;

mod assets {
    #[derive(rust_embed::Embed)]
    #[folder = "../assets/img"]
    pub struct Images;
    #[derive(rust_embed::Embed)]
    #[folder = "../assets/snd"]
    pub struct Sounds;
}
