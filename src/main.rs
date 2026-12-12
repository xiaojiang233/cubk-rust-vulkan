#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod assets;
mod atlas;
mod audio;
mod draw;
mod game;
mod text;
mod vulkan;

use std::time::Instant;

use anyhow::{Context, Result};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{CursorIcon, Window, WindowId};

use game::{Game, H, W};
use vulkan::Gpu;

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("{info}");
        eprintln!("{msg}");
        message_box("钓蟹达人", &msg);
    }));
    if let Err(err) = run() {
        let msg = format!("{err:?}");
        eprintln!("{msg}");
        message_box("钓蟹达人", &msg);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let images = atlas::load_embedded()?;
    let art = game::Art::from_atlas(images)?;
    let mut fonts = text::Fonts::load()?;
    let mut audio = audio::Audio::embedded();
    let game = Game::new();
    audio.set_muted(game.muted());
    game.warm_text(&mut fonts);
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App {
        window: None,
        window_id: None,
        gpu: None,
        game,
        art,
        fonts,
        audio,
        geom: draw::FrameGeom::default(),
        last: Instant::now(),
        fps_frames: 0,
        fps_time: 0.0,
        cursor: [W * 0.5, H / 3.0],
        inside: false,
        resized: false,
        failed: false,
    };
    event_loop.run_app(&mut app).context("事件循环退出")?;
    Ok(())
}

struct App {
    window: Option<Window>,
    window_id: Option<WindowId>,
    gpu: Option<Gpu>,
    game: Game,
    art: game::Art,
    fonts: text::Fonts,
    audio: audio::Audio,
    geom: draw::FrameGeom,
    last: Instant,
    fps_frames: u32,
    fps_time: f32,
    cursor: [f32; 2],
    inside: bool,
    resized: bool,
    failed: bool,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() || self.failed {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("钓蟹达人")
            .with_inner_size(LogicalSize::new(1280.0, 720.0))
            .with_min_inner_size(LogicalSize::new(640.0, 360.0))
            .with_window_icon(load_icon());
        let window = match event_loop.create_window(attrs) {
            Ok(window) => window,
            Err(err) => {
                self.fail(event_loop, format!("创建窗口失败: {err}"));
                return;
            }
        };
        window.set_cursor(CursorIcon::Crosshair);
        let gpu = match Gpu::new(&window, self.art.width, self.art.height, &self.art.pixels, &mut self.fonts) {
            Ok(gpu) => gpu,
            Err(err) => {
                self.fail(event_loop, format!("{err:?}"));
                return;
            }
        };
        self.window_id = Some(window.id());
        self.window = Some(window);
        self.gpu = Some(gpu);
        self.last = Instant::now();
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if self.failed {
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                self.game.save();
                event_loop.exit();
            }
            WindowEvent::Focused(false) => self.game.pointer_up(),
            WindowEvent::Resized(_) => self.resized = true,
            WindowEvent::CursorMoved { position, .. } => self.track(position.x as f32, position.y as f32),
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                if state == ElementState::Pressed {
                    if self.inside {
                        self.game.pointer_down(self.cursor[0], self.cursor[1], &mut self.audio);
                    }
                } else {
                    self.game.pointer_up();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state != ElementState::Pressed {
                    return;
                }
                match &event.logical_key {
                    Key::Named(NamedKey::Escape) if !event.repeat => {
                        self.game.save();
                        event_loop.exit();
                    }
                    Key::Named(NamedKey::ArrowLeft) => self.game.key_bet(-1),
                    Key::Named(NamedKey::ArrowRight) => self.game.key_bet(1),
                    Key::Character(ch) if ch.eq_ignore_ascii_case("a") => self.game.key_bet(-1),
                    Key::Character(ch) if ch.eq_ignore_ascii_case("d") => self.game.key_bet(1),
                    Key::Character(ch) if ch.eq_ignore_ascii_case("m") => self.game.key_mute(&mut self.audio),
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(err) = self.paint() {
                    self.fail(event_loop, format!("{err:?}"));
                    return;
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.game.save();
    }
}

impl App {
    fn track(&mut self, x: f32, y: f32) {
        let Some((win_w, win_h)) = self.screen() else {
            return;
        };
        if let Some(pos) = screen_to_game(x, y, win_w, win_h) {
            self.cursor = pos;
            self.inside = true;
            self.game.pointer_move(pos[0], pos[1]);
        } else {
            self.inside = false;
        }
    }

    fn screen(&self) -> Option<(f32, f32)> {
        self.gpu.as_ref().map(|gpu| gpu.screen()).filter(|(w, h)| *w >= 1.0 && *h >= 1.0)
    }

    fn paint(&mut self) -> Result<()> {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        let window = self.window.as_ref().context("窗口还没创建")?;
        let size = window.inner_size();
        let (win_w, win_h) = (size.width, size.height);
        if self.resized {
            self.resized = false;
            if let Some(gpu) = self.gpu.as_mut() {
                gpu.hint_size(win_w, win_h);
                gpu.recreate()?;
            }
        } else if let Some(gpu) = self.gpu.as_mut() {
            gpu.hint_size(win_w, win_h);
        }
        self.game.update(dt, &mut self.audio, Some(&mut self.fonts));
        self.geom.verts.clear();
        self.geom.calls.clear();
        {
            let mut canvas = draw::Canvas::new(&mut self.geom, &mut self.fonts, self.art.white);
            self.game.draw(&mut canvas, &self.art);
        }
        let grade = self.game.grade();
        self.gpu
            .as_mut()
            .context("设备还没创建")?
            .draw(window, &self.geom, grade, &mut self.fonts)?;
        self.fps_frames += 1;
        self.fps_time += dt as f32;
        if self.fps_time >= 0.5 {
            if let Some(window) = &self.window {
                let fps = self.fps_frames as f32 / self.fps_time;
                window.set_title(&format!("钓蟹达人  {fps:.0} fps"));
            }
            self.fps_frames = 0;
            self.fps_time = 0.0;
        }
        Ok(())
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, message: String) {
        self.failed = true;
        self.game.save();
        eprintln!("{message}");
        message_box("钓蟹达人", &message);
        event_loop.exit();
    }
}

fn screen_to_game(x: f32, y: f32, win_w: f32, win_h: f32) -> Option<[f32; 2]> {
    if win_w < 1.0 || win_h < 1.0 {
        return None;
    }
    let scale = (win_w / W).min(win_h / H);
    let dw = W * scale;
    let dh = H * scale;
    let ox = (win_w - dw) * 0.5;
    let oy = (win_h - dh) * 0.5;
    if x < ox || y < oy || x > ox + dw || y > oy + dh {
        return None;
    }
    Some([(x - ox) / scale, (y - oy) / scale])
}

fn load_icon() -> Option<winit::window::Icon> {
    let file = assets::Images::get("crab_ferris.png")?;
    let image = image::load_from_memory(&file.data).ok()?.to_rgba8();
    let small = image::imageops::resize(&image, 64, 64, image::imageops::FilterType::Triangle);
    let (w, h) = small.dimensions();
    winit::window::Icon::from_rgba(small.into_raw(), w, h).ok()
}

fn message_box(title: &str, text: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        fn wide(s: &str) -> Vec<u16> {
            std::ffi::OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
        }
        let title = wide(title);
        let text = wide(text);
        unsafe {
            MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), 0x10);
        }
    }
    #[cfg(not(windows))]
    let _ = (title, text);
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: *mut std::ffi::c_void, text: *const u16, caption: *const u16, typ: u32) -> i32;
}
