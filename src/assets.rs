use rust_embed::Embed;

#[derive(Embed)]
#[folder = "assets/img"]
pub struct Images;

#[derive(Embed)]
#[folder = "assets/snd"]
pub struct Sounds;
