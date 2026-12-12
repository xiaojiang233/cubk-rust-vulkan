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

#[link(wasm_import_module = "env")]
extern "C" {
    fn seed() -> u32;
    fn visit();
    fn store(ptr: *const u8, len: usize);
    fn load(ptr: *mut u8, len: usize) -> usize;
    fn clip(name: *const u8, len: usize, data: *const u8, size: usize);
    fn sound(name: *const u8, len: usize, gap: f32, rate: f32, volume: f32);
    fn mute(value: bool);
    fn upload(slot: u32, width: u32, height: u32, data: *const u8);
    fn patch(left: u32, top: u32, width: u32, height: u32, data: *const u8);
    fn begin(data: *const draw::Vert, count: usize);
    fn batch(first: u32, count: u32, horizontal: f32, vertical: f32, mode: f32, edge: f32);
    fn grade(saturation: f32, contrast: f32, hue: f32);
}

fn persist(value: &str) {
    unsafe { store(value.as_ptr(), value.len()) }
}
fn restore() -> String {
    let mut bytes = vec![0; 65536];
    let count = unsafe { load(bytes.as_mut_ptr(), bytes.len()) };
    bytes.truncate(count);
    String::from_utf8(bytes).unwrap_or_default()
}

mod audio {
    pub struct Audio;
    impl Audio {
        pub fn set_muted(&mut self, value: bool) {
            unsafe { super::mute(value) }
        }
        pub fn play(&mut self, name: &str, gap: Option<f32>, rate: f32, volume: f32) {
            unsafe {
                super::sound(
                    name.as_ptr(),
                    name.len(),
                    gap.unwrap_or_default(),
                    rate,
                    volume,
                )
            }
        }
    }
}

struct Client {
    game: game::Game,
    art: game::Art,
    fonts: text::Fonts,
    frame: draw::FrameGeom,
}
thread_local! { static CLIENT: std::cell::RefCell<Client> = std::cell::RefCell::new(Client::new()); }

impl Client {
    fn new() -> Self {
        let game = game::Game::new();
        let mut art = game::Art::from_atlas(atlas::load_embedded().unwrap()).unwrap();
        unsafe { upload(0, art.width, art.height, art.pixels.as_ptr()) }
        art.pixels = Vec::new();
        let mut fonts = text::Fonts::load().unwrap();
        game.warm_text(&mut fonts);
        unsafe {
            upload(1, 4096, 4096, fonts.pixels.as_ptr());
            mute(game.muted())
        }
        fonts.clear_dirty();
        for path in assets::Sounds::iter() {
            let name = path.trim_end_matches(".mp3");
            let file = assets::Sounds::get(&path).unwrap();
            unsafe {
                clip(
                    name.as_ptr(),
                    name.len(),
                    file.data.as_ptr(),
                    file.data.len(),
                )
            }
        }
        Self {
            game,
            art,
            fonts,
            frame: Default::default(),
        }
    }
}

#[no_mangle]
pub extern "C" fn input(action: i32, horizontal: f32, vertical: f32) {
    CLIENT.with_borrow_mut(|client| {
        let game = &mut client.game;
        match action {
            0 => game.pointer_move(horizontal, vertical),
            1 => game.pointer_down(horizontal, vertical, &mut audio::Audio),
            2 => game.pointer_up(),
            3 => game.key_bet(horizontal as i32),
            4 => game.key_mute(&mut audio::Audio),
            _ => game.save(),
        }
    })
}

#[no_mangle]
pub extern "C" fn tick(seconds: f64) {
    CLIENT.with_borrow_mut(|client| {
        let Client {
            game,
            art,
            fonts,
            frame,
        } = client;
        game.update(seconds, &mut audio::Audio, Some(fonts));
        frame.calls.clear();
        frame.verts.clear();
        game.draw(&mut draw::Canvas::new(frame, fonts, art.white), art);
        unsafe {
            for rect in &fonts.dirty {
                patch(rect.x, rect.y, rect.w, rect.h, fonts.pixels.as_ptr())
            }
            fonts.clear_dirty();
            begin(frame.verts.as_ptr(), frame.verts.len());
            for call in &frame.calls {
                batch(
                    call.first,
                    call.count,
                    call.shake[0],
                    call.shake[1],
                    call.clip_mode,
                    call.clip_e,
                )
            }
            let values = game.grade();
            grade(values[0], values[1], values[2]);
        }
    })
}
