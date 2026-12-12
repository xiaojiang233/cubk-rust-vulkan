use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::path::PathBuf;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::atlas::{Atlas, Spr};
use crate::audio::Audio;
use crate::draw::{Align, Canvas, FontKind, Txt};
use crate::text::Fonts;

pub const W: f32 = 1280.0;
pub const H: f32 = 720.0;
const PIVOT_X: f32 = 640.0;
const PIVOT_Y: f32 = 726.0;
const TIP_LEN: f32 = 255.0;
const ANCHOR_X: f32 = 0.5075757575757576;
const ANCHOR_Y: f32 = 0.5945945945945946;

const BETS: [i32; 7] = [1, 2, 5, 10, 20, 50, 100];
const BGS: [&str; 5] = ["bg_tank", "bg_plants", "bg_office", "bg_market", "bg_seabed"];

const WIN_SMALL: [&str; 3] = ["编译通过！", "所有权已转移", "赢麻了"];
const WIN_BIG: [&str; 1] = ["我中意钓蟹"];
const MISS: [&str; 7] = ["脱钩", "生命周期不够长", "借用检查没过", "蟹跑了", "cannot borrow", "差一点", "它 move 走了"];
const EMPTY: [&str; 3] = ["空军", "钓到了空气", "棍母"];
const NAMES: [&str; 4] = ["徐俊鹏", "张梦媛", "朱仲登", "猪神"];
const MARQUEE: [&str; 3] = [
    "恭喜玩家【{n}】钓到裸指针蟹",
    "温馨提示：适度钓蟹益脑，沉迷钓蟹伤身",
    "玩家【{n}】被海胆扎了，损失惨重",
];
const ERRORS: [&str; 3] = [
    "error[E0382]: borrow of moved value: `crab`",
    "error[E0499]: cannot borrow `hook` as mutable more than once at a time",
    "error[E0106]: missing lifetime specifier",
];

#[derive(Clone, Copy)]
struct CrabDef {
    id: &'static str,
    name: &'static str,
    mult: i32,
    tier: u8,
    weight: f32,
    speed: f32,
    size: f32,
}

const CRABS: [CrabDef; 52] = [
    CrabDef { id: "ferris", name: "蟹", mult: 2, tier: 0, weight: 8.0, speed: 102.0, size: 139.0 },
    CrabDef { id: "html5", name: "尖括号蟹", mult: 2, tier: 0, weight: 6.0, speed: 88.0, size: 145.0 },
    CrabDef { id: "css3", name: "居中失败蟹", mult: 3, tier: 0, weight: 6.0, speed: 73.0, size: 136.0 },
    CrabDef { id: "javascript", name: "未定义蟹", mult: 3, tier: 0, weight: 6.0, speed: 85.0, size: 133.0 },
    CrabDef { id: "php", name: "世界最好蟹", mult: 4, tier: 0, weight: 6.0, speed: 96.0, size: 133.0 },
    CrabDef { id: "bash", name: "删库跑路蟹", mult: 4, tier: 0, weight: 6.0, speed: 82.0, size: 144.0 },
    CrabDef { id: "perl", name: "只写不读蟹", mult: 5, tier: 0, weight: 6.0, speed: 77.0, size: 135.0 },
    CrabDef { id: "go", name: "地鼠蟹", mult: 6, tier: 1, weight: 2.2, speed: 115.0, size: 163.0 },
    CrabDef { id: "typescript", name: "类型体操蟹", mult: 7, tier: 1, weight: 2.2, speed: 94.0, size: 152.0 },
    CrabDef { id: "android", name: "越用越卡蟹", mult: 8, tier: 1, weight: 2.2, speed: 101.0, size: 166.0 },
    CrabDef { id: "nodejs", name: "依赖地狱蟹", mult: 8, tier: 1, weight: 2.2, speed: 123.0, size: 164.0 },
    CrabDef { id: "c", name: "段错误蟹", mult: 8, tier: 1, weight: 2.2, speed: 110.0, size: 164.0 },
    CrabDef { id: "git", name: "合并冲突蟹", mult: 9, tier: 1, weight: 2.2, speed: 91.0, size: 158.0 },
    CrabDef { id: "sqlite", name: "单文件蟹", mult: 9, tier: 1, weight: 2.2, speed: 71.0, size: 158.0 },
    CrabDef { id: "dart", name: "飞镖蟹", mult: 9, tier: 1, weight: 2.2, speed: 88.0, size: 164.0 },
    CrabDef { id: "python", name: "人生苦短蟹", mult: 10, tier: 1, weight: 2.2, speed: 117.0, size: 150.0 },
    CrabDef { id: "mysql", name: "慢查询蟹", mult: 10, tier: 1, weight: 2.2, speed: 99.0, size: 155.0 },
    CrabDef { id: "nginx", name: "502 蟹", mult: 10, tier: 1, weight: 2.2, speed: 94.0, size: 158.0 },
    CrabDef { id: "ruby", name: "脱轨蟹", mult: 11, tier: 1, weight: 2.2, speed: 110.0, size: 162.0 },
    CrabDef { id: "ubuntu", name: "超级用户蟹", mult: 11, tier: 1, weight: 2.2, speed: 120.0, size: 161.0 },
    CrabDef { id: "java", name: "空指针蟹", mult: 12, tier: 1, weight: 2.2, speed: 69.0, size: 166.0 },
    CrabDef { id: "debian", name: "蚊香蟹", mult: 12, tier: 1, weight: 2.2, speed: 115.0, size: 153.0 },
    CrabDef { id: "linux", name: "企鹅蟹", mult: 18, tier: 2, weight: 0.7, speed: 112.0, size: 185.0 },
    CrabDef { id: "cplusplus", name: "未定义行为蟹", mult: 20, tier: 2, weight: 0.7, speed: 86.0, size: 184.0 },
    CrabDef { id: "csharp", name: "升调蟹", mult: 22, tier: 2, weight: 0.7, speed: 88.0, size: 179.0 },
    CrabDef { id: "redis", name: "缓存击穿蟹", mult: 22, tier: 2, weight: 0.7, speed: 132.0, size: 178.0 },
    CrabDef { id: "swift", name: "鸟人蟹", mult: 24, tier: 2, weight: 0.7, speed: 105.0, size: 174.0 },
    CrabDef { id: "mongodb", name: "发芽蟹", mult: 24, tier: 2, weight: 0.7, speed: 97.0, size: 180.0 },
    CrabDef { id: "docker", name: "我这能跑蟹", mult: 25, tier: 2, weight: 0.7, speed: 83.0, size: 182.0 },
    CrabDef { id: "kotlin", name: "墨镜蟹", mult: 26, tier: 2, weight: 0.7, speed: 78.0, size: 184.0 },
    CrabDef { id: "angular", name: "暴躁蟹", mult: 27, tier: 2, weight: 0.7, speed: 89.0, size: 182.0 },
    CrabDef { id: "react", name: "钩子成瘾蟹", mult: 28, tier: 2, weight: 0.7, speed: 80.0, size: 189.0 },
    CrabDef { id: "svelte", name: "苗条蟹", mult: 29, tier: 2, weight: 0.7, speed: 101.0, size: 187.0 },
    CrabDef { id: "github", name: "猫耳蟹", mult: 30, tier: 2, weight: 0.7, speed: 82.0, size: 175.0 },
    CrabDef { id: "scala", name: "楼梯蟹", mult: 31, tier: 2, weight: 0.7, speed: 86.0, size: 187.0 },
    CrabDef { id: "vuejs", name: "大 V 蟹", mult: 32, tier: 2, weight: 0.7, speed: 87.0, size: 190.0 },
    CrabDef { id: "elixir", name: "不死药蟹", mult: 33, tier: 2, weight: 0.7, speed: 82.0, size: 182.0 },
    CrabDef { id: "bun", name: "包子蟹", mult: 34, tier: 2, weight: 0.7, speed: 119.0, size: 185.0 },
    CrabDef { id: "postgresql", name: "大象蟹", mult: 35, tier: 2, weight: 0.7, speed: 98.0, size: 177.0 },
    CrabDef { id: "godot", name: "等不来蟹", mult: 36, tier: 2, weight: 0.7, speed: 116.0, size: 186.0 },
    CrabDef { id: "kubernetes", name: "船长蟹", mult: 38, tier: 2, weight: 0.7, speed: 79.0, size: 174.0 },
    CrabDef { id: "cloudflare", name: "赛博菩萨蟹", mult: 40, tier: 2, weight: 0.7, speed: 124.0, size: 187.0 },
    CrabDef { id: "lua", name: "从一开始蟹", mult: 50, tier: 3, weight: 0.5, speed: 151.0, size: 198.0 },
    CrabDef { id: "bsod", name: "蓝屏蟹", mult: 60, tier: 3, weight: 0.5, speed: 132.0, size: 204.0 },
    CrabDef { id: "zig", name: "闪电蟹", mult: 65, tier: 3, weight: 0.5, speed: 159.0, size: 207.0 },
    CrabDef { id: "haskell", name: "单子蟹", mult: 70, tier: 3, weight: 0.5, speed: 154.0, size: 199.0 },
    CrabDef { id: "wasm", name: "马赛克蟹", mult: 75, tier: 3, weight: 0.5, speed: 145.0, size: 196.0 },
    CrabDef { id: "e404", name: "找不到蟹", mult: 80, tier: 3, weight: 0.5, speed: 138.0, size: 199.0 },
    CrabDef { id: "vim", name: "退不出蟹", mult: 90, tier: 3, weight: 0.5, speed: 126.0, size: 202.0 },
    CrabDef { id: "archlinux", name: "顺便一提蟹", mult: 100, tier: 3, weight: 0.5, speed: 163.0, size: 194.0 },
    CrabDef { id: "unsafe", name: "裸指针蟹", mult: 150, tier: 4, weight: 0.0, speed: 42.0, size: 520.0 },
    CrabDef { id: "corro", name: "这不是蟹", mult: -5, tier: 5, weight: 5.0, speed: 65.0, size: 135.0 },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Title,
    Play,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CrabState {
    Swim,
    Hooked,
    Gone,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HookState {
    Out,
    Back,
}

struct Crab {
    id: u64,
    skin: usize,
    x: f32,
    y: f32,
    base_y: f32,
    vx: f32,
    amp: f32,
    freq: f32,
    ph: f32,
    t: f32,
    scale: f32,
    state: CrabState,
    pity: i32,
    flash: f32,
    flee: f32,
    wob: f32,
}

struct Hook {
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    left: f32,
    bet: i32,
    tier: i32,
    state: HookState,
    crab: Option<u64>,
    done: bool,
}

struct Floater {
    s: String,
    x: f32,
    y: f32,
    vy: f32,
    life: f32,
    max: f32,
    size: f32,
    fill: [f32; 4],
    font: FontKind,
    rot: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PKind {
    Star,
    Coin,
}

struct Particle {
    kind: PKind,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max: f32,
    rot: f32,
    vr: f32,
    size: f32,
}

struct Rng(u64);

impl Rng {
    fn new() -> Self {
        #[cfg(target_arch = "wasm32")]
        let t = unsafe { crate::seed() } as u64;
        #[cfg(not(target_arch = "wasm32"))]
        let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0xC0FFEE);
        Self(t | 1)
    }

    fn u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x as u32
    }

    fn f32(&mut self) -> f32 {
        (self.u32() >> 8) as f32 * (1.0 / 16_777_216.0)
    }

    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f32()
    }

    fn index(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        ((self.f32() * n as f32) as usize).min(n - 1)
    }
}

pub struct Art {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub white: (f32, f32),
    crabs: Vec<Spr>,
    bgs: Vec<Spr>,
    rod: Spr,
    hand: Spr,
    coin: Spr,
    hook: Spr,
    cat: Spr,
}

impl Art {
    pub fn from_atlas(atlas: Atlas) -> Result<Self> {
        let spr = |name: &str| -> Result<Spr> {
            atlas.sprites.get(name).copied().with_context(|| format!("缺少图片 {name}"))
        };
        let crabs = CRABS.iter().map(|c| spr(&format!("crab_{}", c.id))).collect::<Result<Vec<_>>>()?;
        let bgs = BGS.iter().map(|name| spr(name)).collect::<Result<Vec<_>>>()?;
        Ok(Self {
            width: atlas.width,
            height: atlas.height,
            pixels: atlas.pixels,
            white: atlas.white,
            crabs,
            bgs,
            rod: spr("rod")?,
            hand: spr("hand")?,
            coin: spr("coin")?,
            hook: spr("hook")?,
            cat: spr("cat")?,
        })
    }
}

pub struct Game {
    persist: bool,
    rng: Rng,
    phase: Phase,
    time: f32,
    coins: i32,
    bet_idx: usize,
    caught: i32,
    welfare: i32,
    dex: Vec<u32>,
    muted: bool,
    crabs: Vec<Crab>,
    hooks: Vec<Hook>,
    floats: Vec<Floater>,
    parts: Vec<Particle>,
    next_id: u64,
    pointer: [f32; 2],
    held: bool,
    angle: f32,
    cast_cd: f64,
    shake: f32,
    filter: f32,
    win_t: f32,
    win_text: String,
    dim: f32,
    banner: f32,
    warn: f32,
    warn_text: String,
    punch: f32,
    speech: f32,
    combo: i32,
    combo_t: f64,
    spawn_cd: f64,
    boss_cd: f64,
    boss: Option<u64>,
    matrix: f32,
    matrix_cd: f32,
    gpu_cd: f32,
    bg: usize,
    bg_next: Option<usize>,
    bg_t: f32,
    marquee: String,
    marquee_x: f32,
    marquee_w: f32,
    cursor_x: f32,
    cursor_y: f32,
    cursor_tx: f32,
    cursor_ty: f32,
    cursor_wait: f32,
    cursor_click: f32,
    dex_open: bool,
    link: [f32; 4],
}

impl Game {
    pub fn new() -> Self {
        Self::create(true)
    }

    pub fn simulated() -> Self {
        Self::create(false)
    }

    fn create(persist: bool) -> Self {
        let save = if persist { load_save() } else { SaveFile::default() };
        let mut rng = Rng::new();
        let mut dex = vec![0u32; CRABS.len()];
        for (id, count) in &save.dex {
            if let Some(i) = CRABS.iter().position(|c| c.id == id) {
                dex[i] = *count;
            }
        }
        let bg = rng.index(BGS.len());
        let mut game = Self {
            persist,
            rng,
            phase: Phase::Title,
            time: 0.0,
            coins: save.coins,
            bet_idx: save.bet_idx,
            caught: save.caught,
            welfare: save.welfare,
            dex,
            muted: save.muted,
            crabs: Vec::new(),
            hooks: Vec::new(),
            floats: Vec::new(),
            parts: Vec::new(),
            next_id: 1,
            pointer: [W * 0.5, H / 3.0],
            held: false,
            angle: -PI * 0.5,
            cast_cd: 0.0,
            shake: 0.0,
            filter: 0.0,
            win_t: 0.0,
            win_text: String::new(),
            dim: 0.0,
            banner: 0.0,
            warn: 0.0,
            warn_text: String::new(),
            punch: 0.0,
            speech: 0.0,
            combo: 0,
            combo_t: 0.0,
            spawn_cd: 0.5,
            boss_cd: 70.0,
            boss: None,
            matrix: 0.0,
            matrix_cd: 40.0,
            gpu_cd: 20.0,
            bg,
            bg_next: None,
            bg_t: 0.0,
            marquee: String::new(),
            marquee_x: W,
            marquee_w: 0.0,
            cursor_x: 900.0,
            cursor_y: 400.0,
            cursor_tx: 300.0,
            cursor_ty: 200.0,
            cursor_wait: 1.0,
            cursor_click: 0.0,
            dex_open: false,
            link: [1000.0, 688.0, 260.0, 28.0],
        };
        for _ in 0..7 {
            let skin = game.pick_skin();
            let y = game.rng.range(120.0, 500.0);
            let dir = if game.rng.f32() < 0.5 { 1.0 } else { -1.0 };
            let id = game.spawn_crab(skin, y, dir, 0.0);
            let x = game.rng.range(100.0, 1180.0);
            if let Some(c) = game.crabs.iter_mut().find(|c| c.id == id) {
                c.x = x;
            }
        }
        game
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn coins(&self) -> i32 {
        self.coins
    }

    pub fn save(&self) {
        if !self.persist {
            return;
        }
        let dex = self
            .dex
            .iter()
            .enumerate()
            .filter(|(_, n)| **n > 0)
            .map(|(i, n)| (CRABS[i].id.to_string(), *n))
            .collect();
        let file = SaveFile {
            coins: self.coins,
            bet_idx: self.bet_idx,
            caught: self.caught,
            welfare: self.welfare,
            dex,
            muted: self.muted,
        };
        #[cfg(target_arch = "wasm32")]
        crate::persist(&serde_json::to_string(&file).unwrap());
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = save_path() {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(text) = serde_json::to_string(&file) {
                let _ = std::fs::write(path, text);
            }
        }
    }

    pub fn grade(&self) -> [f32; 4] {
        let e = self.filter.clamp(0.0, 1.0);
        if e > 0.01 {
            let deg = ((self.time * 20.0).sin() * 25.0 * e).round();
            [1.3 + 3.0 * e, 1.0 + 0.5 * e, deg.to_radians(), 0.0]
        } else {
            [1.3, 1.0, 0.0, 0.0]
        }
    }

    pub fn pointer_move(&mut self, x: f32, y: f32) {
        self.pointer = [x, y];
    }

    pub fn pointer_up(&mut self) {
        self.held = false;
    }

    pub fn pointer_down(&mut self, x: f32, y: f32, audio: &mut Audio) {
        self.pointer = [x, y];
        match self.phase {
            Phase::Title => {
                if hit(self.link, x, y) {
                    open_url("https://cubk.cn");
                    return;
                }
                self.phase = Phase::Play;
            }
            Phase::Play => {
                if self.dex_open {
                    self.dex_open = false;
                    return;
                }
                if self.hit_button(x, y, audio) {
                    return;
                }
                self.held = true;
                self.aim();
                self.try_cast(audio);
            }
        }
    }

    pub fn key_bet(&mut self, delta: i32) {
        if self.phase != Phase::Play {
            return;
        }
        self.change_bet(delta);
    }

    pub fn key_mute(&mut self, audio: &mut Audio) {
        if self.phase != Phase::Play {
            return;
        }
        self.muted = !self.muted;
        audio.set_muted(self.muted);
        self.save();
    }

    pub fn update(&mut self, elapsed: f64, audio: &mut Audio, fonts: Option<&mut Fonts>) {
        let elapsed = elapsed.min(0.05);
        let dt = elapsed as f32;
        self.time += dt;
        self.shake = (self.shake - dt * 1.8).max(0.0);
        self.filter = (self.filter - dt).max(0.0);
        self.win_t = (self.win_t - dt).max(0.0);
        self.dim = (self.dim - dt).max(0.0);
        self.banner = (self.banner - dt).max(0.0);
        self.warn = (self.warn - dt).max(0.0);
        self.punch = (self.punch - dt * 3.0).max(0.0);
        self.speech = (self.speech - dt).max(0.0);
        self.cast_cd = (self.cast_cd - elapsed).max(0.0);
        if self.combo_t > 0.0 {
            self.combo_t -= elapsed;
            if self.combo_t <= 0.0 {
                self.combo_t = 0.0;
                self.combo = 0;
            }
        }
        if let Some(next) = self.bg_next {
            self.bg_t += dt / 0.9;
            if self.bg_t >= 1.0 {
                self.bg = next;
                self.bg_next = None;
            }
        }
        self.spawn_cd -= elapsed;
        if self.spawn_cd <= 0.0 && self.crabs.len() < 14 {
            if self.phase == Phase::Play && self.rng.f32() < 0.12 {
                self.spawn_school();
            } else {
                let skin = self.pick_skin();
                let y = self.rng.range(120.0, 500.0);
                let dir = if self.rng.f32() < 0.5 { 1.0 } else { -1.0 };
                self.spawn_crab(skin, y, dir, 0.0);
            }
            self.spawn_cd = 0.45 + self.rng.f32() as f64 * (1.1 - 0.45);
        }

        let mut boss_left = false;
        for crab in &mut self.crabs {
            if crab.state != CrabState::Swim {
                continue;
            }
            crab.t += dt;
            crab.x += crab.vx * dt * (1.0 + crab.flee * 2.2);
            crab.y = crab.base_y + (crab.t * crab.freq + crab.ph).sin() * crab.amp;
            crab.flee = (crab.flee - dt * 1.6).max(0.0);
            crab.flash = (crab.flash - dt).max(0.0);
            let size = CRABS[crab.skin].size;
            let off = (crab.vx > 0.0 && crab.x > W + size) || (crab.vx < 0.0 && crab.x < -size);
            if off {
                crab.state = CrabState::Gone;
                if self.boss == Some(crab.id) {
                    boss_left = true;
                }
            }
        }
        if boss_left {
            self.float_text("裸 指 针 蟹 跑 了", W * 0.5, 300.0, 50.0, hex(0xff2222), FontKind::Song, 2.0, None);
            self.clear_boss();
        }
        self.crabs.retain(|c| c.state != CrabState::Gone);

        for f in &mut self.floats {
            f.life -= dt;
            f.y += f.vy * dt;
        }
        self.floats.retain(|f| f.life > 0.0);
        for p in &mut self.parts {
            p.life -= dt;
            p.rot += p.vr * dt;
            if p.kind == PKind::Coin && p.life < p.max - 0.3 {
                let n = (dt * 9.0).min(1.0);
                p.x += (46.0 - p.x) * n;
                p.y += (62.0 - p.y) * n;
            } else {
                p.x += p.vx * dt;
                p.y += p.vy * dt;
                p.vx *= 0.94;
                p.vy *= 0.94;
            }
        }
        self.parts.retain(|p| p.life > 0.0);

        if self.phase != Phase::Play {
            return;
        }

        if self.boss.is_none() {
            self.boss_cd -= elapsed;
            if self.boss_cd <= 0.0 {
                self.spawn_boss(audio);
            }
        }
        if self.boss.is_some() {
            self.matrix = 1.0;
        } else {
            self.matrix = (self.matrix - dt).max(0.0);
            self.matrix_cd -= dt;
            if self.matrix_cd <= 0.0 {
                self.matrix = 6.0;
                self.matrix_cd = self.rng.range(40.0, 70.0);
            }
        }
        self.gpu_cd -= dt;
        if self.gpu_cd <= 0.0 {
            self.banner = 3.0;
            self.gpu_cd = self.rng.range(25.0, 45.0);
        }
        self.aim();
        if self.held {
            self.try_cast(audio);
        }
        self.update_hooks(dt, audio);

        self.marquee_x -= 130.0 * dt;
        if self.marquee.is_empty() || self.marquee_x < -self.marquee_w {
            self.pick_marquee(fonts);
        }
        self.cursor_click = (self.cursor_click - dt * 2.5).max(0.0);
        let dx = self.cursor_tx - self.cursor_x;
        let dy = self.cursor_ty - self.cursor_y;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist > 6.0 {
            self.cursor_x += dx / dist * 300.0 * dt;
            self.cursor_y += dy / dist * 300.0 * dt;
        } else {
            self.cursor_wait -= dt;
            if self.cursor_wait <= 0.0 {
                self.cursor_click = 1.0;
                self.cursor_wait = self.rng.range(0.8, 3.0);
                let candidates = [
                    [1215.0, 560.0], [1180.0, 370.0], [1130.0, 54.0], [513.0, 686.0],
                    [self.rng.range(0.0, W), self.rng.range(0.0, H)],
                    [self.rng.range(0.0, W), self.rng.range(0.0, H)],
                ];
                let spot = candidates[self.rng.index(candidates.len())];
                self.cursor_tx = spot[0];
                self.cursor_ty = spot[1];
            }
        }
    }

    pub fn draw(&mut self, canvas: &mut Canvas, art: &Art) {
        let shake = if self.shake > 0.0 {
            [self.rng.range(-1.0, 1.0) * self.shake * 22.0, self.rng.range(-1.0, 1.0) * self.shake * 22.0]
        } else {
            [0.0, 0.0]
        };
        canvas.set_shake(shake);
        canvas.set_clip(0.0, 0.0);
        self.draw_world(canvas, art);
        canvas.set_shake([0.0, 0.0]);
        canvas.set_clip(0.0, 0.0);
        if self.phase == Phase::Title {
            self.draw_title(canvas);
        } else {
            self.draw_win(canvas);
            if self.dex_open {
                self.draw_dex(canvas, art);
            }
            self.draw_cursor(canvas);
        }
    }

    fn draw_world(&mut self, canvas: &mut Canvas, art: &Art) {
        let bg_a = if self.dim > 0.0 { 0.3 } else { 1.0 };
        draw_bg(canvas, art.bgs[self.bg], self.time, bg_a);
        if let Some(next) = self.bg_next {
            let e = self.bg_t.clamp(0.0, 1.0) * 2260.0;
            if e > 1.0 {
                canvas.set_clip(1.0, e);
                draw_bg(canvas, art.bgs[next], self.time, 1.0);
                canvas.set_clip(2.0, e);
                canvas.rect(0.0, 0.0, W, H, [1.0, 1.0, 1.0, 1.0]);
                canvas.set_clip(0.0, 0.0);
            }
        }
        for crab in &self.crabs {
            if crab.state == CrabState::Swim {
                draw_crab(canvas, crab, art.crabs[crab.skin], self.time);
            }
        }
        if self.phase == Phase::Play {
            let tip = self.tip();
            for hook in &self.hooks {
                let mid = [(tip[0] + hook.x) * 0.5, (tip[1] + hook.y) * 0.5 + 20.0];
                canvas.curve(tip, mid, [hook.x, hook.y], 2.0, hex(0xffffff));
                let ang = if hook.state == HookState::Out {
                    hook.dy.atan2(hook.dx)
                } else {
                    (hook.y - tip[1]).atan2(hook.x - tip[0])
                };
                let rh = 46.0 + hook.tier as f32 * 5.0;
                let rw = rh * art.hook.w / art.hook.h;
                canvas.sprite(art.hook, hook.x, hook.y, rw, rh, 0.88, 0.04, ang - PI * 0.5, 1.0, 1.0, hex(0xffffff));
            }
            for crab in &self.crabs {
                if crab.state == CrabState::Hooked {
                    draw_crab(canvas, crab, art.crabs[crab.skin], self.time);
                }
            }
            let rot = self.angle + PI * 0.5;
            let rh = 285.0;
            let rw = rh * art.rod.w / art.rod.h;
            canvas.sprite(art.rod, PIVOT_X, PIVOT_Y, rw, rh, 0.35, 261.0 / 285.0, rot, 1.0, 1.0, hex(0xffffff));
            let hh = 215.0;
            let hw = hh * art.hand.w / art.hand.h;
            canvas.sprite(art.hand, PIVOT_X, PIVOT_Y, hw, hh, 0.42, 127.0 / 215.0, rot, 1.0, 1.0, hex(0xffffff));
        }
        for p in &self.parts {
            match p.kind {
                PKind::Coin => {
                    canvas.sprite(art.coin, p.x, p.y, p.size, p.size, 0.5, 0.5, 0.0, p.rot.cos(), 1.0, hex(0xffffff));
                }
                PKind::Star => {
                    let alpha = (p.life / 0.3).clamp(0.0, 1.0);
                    canvas.star(p.x, p.y, p.size, p.rot, alpha);
                }
            }
        }
        if self.phase == Phase::Play {
            self.draw_hud(canvas, art);
        }
        for f in &self.floats {
            let t = f.life / f.max;
            let n = 1.0 + (t - 0.8).max(0.0) * 2.5;
            let mut style = Txt::new(f.size * n);
            style.kind = f.font;
            style.align = Align::Center;
            style.fill = Some(f.fill);
            style.stroke = Some((hex(0x000000), (f.size / 7.0).max(4.0)));
            style.rot = f.rot;
            style.alpha = (t * 3.0).clamp(0.0, 1.0);
            canvas.text(&f.s, f.x, f.y, &style);
        }
    }

    fn draw_hud(&mut self, canvas: &mut Canvas, art: &Art) {
        if self.matrix > 0.0 {
            let travel = self.time * 70.0;
            let shift = (travel / 26.0) as i32;
            let alpha = 0.72 * self.matrix.min(1.0);
            let mut style = Txt::new(17.0);
            style.kind = FontKind::Mono;
            style.fill = Some(hexa(0xff0000, alpha));
            style.xform = Some([1.0, 0.16, -0.22, 1.0, 110.0, 0.0]);
            for n in -6..34 {
                let idx = (n + shift).rem_euclid(ERRORS.len() as i32) as usize;
                let y = n as f32 * 26.0 - travel.rem_euclid(26.0);
                canvas.text(ERRORS[idx], 0.0, y, &style);
            }
        }
        canvas.rect(0.0, 0.0, W, 28.0, hexa(0x000000, 0.5));
        let mut marquee = Txt::new(18.0);
        marquee.kind = FontKind::Song;
        marquee.fill = Some(hex(0xffff00));
        canvas.text(&self.marquee, self.marquee_x, 20.0, &marquee);

        let coin_s = 54.0 * (1.0 + self.punch * 0.25);
        canvas.sprite(art.coin, 46.0, 62.0, coin_s, coin_s, 0.5, 0.5, 0.0, 1.0, 1.0, hex(0xffffff));
        let coins = self.coins.to_string();
        let mut coin_style = Txt::new(46.0);
        coin_style.stroke = Some((hex(0x000000), 7.0));
        let coin_w = canvas.measure(&coins, &coin_style);
        canvas.text(&coins, 82.0, 80.0, &coin_style);
        let mut vip = Txt::new(24.0);
        vip.kind = FontKind::Arial;
        vip.fill = Some(hex(0xffdd00));
        vip.stroke = Some((hex(0xaa0000), 4.0));
        vip.rot = -0.12;
        canvas.text("VIP0", 96.0 + coin_w, 72.0, &vip);
        let mut warn = Txt::new(14.0);
        warn.kind = FontKind::Mono;
        warn.bold = false;
        warn.fill = Some(hex(0xffff00));
        canvas.text("warning: unused variable: `coins`", 16.0, 108.0, &warn);

        button(canvas, "图鉴", 1094.0, 40.0, 72.0, 28.0, 16.0);
        button(canvas, if self.muted { "声音:关" } else { "声音:开" }, 1172.0, 40.0, 92.0, 28.0, 16.0);

        canvas.rect(1096.0, 318.0, 168.0, 86.0, hex(0xffffff));
        let border = if (self.time * 10.0).sin() > 0.0 { hex(0xff0000) } else { hex(0x0000ff) };
        stroke_rect(canvas, 1096.0, 318.0, 168.0, 86.0, 4.0, border);
        let ferris = art.crabs[0];
        let fh = 66.0 * ferris.h / ferris.w;
        canvas.sprite(ferris, 1200.0, 352.0, 66.0, fh, 0.0, 0.0, 0.0, 1.0, 1.0, hex(0xffffff));
        let mut ad = Txt::new(20.0);
        ad.fill = Some(hex(0x000000));
        canvas.text("Rewrite it", 1104.0, 348.0, &ad);
        ad.size = 22.0;
        ad.fill = Some(hex(0xee4433));
        canvas.text("in Rust!!", 1104.0, 374.0, &ad);
        ad.size = 11.0;
        ad.kind = FontKind::Song;
        ad.bold = false;
        ad.fill = Some(hex(0x888888));
        canvas.text("广告", 1100.0, 398.0, &ad);

        let mut water = Txt::new(30.0);
        water.kind = FontKind::Song;
        water.align = Align::Center;
        water.fill = Some(hex(0xffffff));
        water.alpha = 0.26;
        canvas.text("未注册版 抠图大师 UNREGISTERED", W * 0.5, 150.0, &water);

        let cat_h = 100.0 * art.cat.h / art.cat.w;
        let bob = (self.time * 2.0).sin() * 4.0;
        canvas.sprite(art.cat, 1166.0, 498.0 + bob, 100.0, cat_h, 0.0, 0.0, 0.0, 1.0, 1.0, hex(0xffffff));
        canvas.rect(1168.0, 612.0, 96.0, 24.0, hex(0xee0000));
        let mut svc = Txt::new(17.0);
        svc.kind = FontKind::Song;
        svc.align = Align::Center;
        svc.fill = Some(hex(0xffffff));
        canvas.text("在线客服", 1216.0, 630.0, &svc);
        canvas.circle(1258.0, 506.0, 7.0, hex(0x00ff00));
        if self.speech > 0.0 {
            canvas.rect(1090.0, 470.0, 84.0, 44.0, hex(0xffffff));
            stroke_rect(canvas, 1090.0, 470.0, 84.0, 44.0, 2.0, hex(0x000000));
            let mut hmm = Txt::new(26.0);
            hmm.kind = FontKind::Song;
            hmm.align = Align::Center;
            hmm.fill = Some(hex(0x000000));
            canvas.text("嗯？", 1132.0, 502.0, &hmm);
        }

        button(canvas, "减", 726.0, 672.0, 46.0, 36.0, 20.0);
        button(canvas, "加", 928.0, 672.0, 46.0, 36.0, 20.0);
        let mut bet = Txt::new(22.0);
        bet.kind = FontKind::Song;
        bet.align = Align::Center;
        bet.fill = Some(hex(0xffffff));
        bet.stroke = Some((hex(0x000000), 5.0));
        canvas.text(&format!("每钩 {} 金币", BETS[self.bet_idx]), 850.0, 699.0, &bet);
        canvas.rect(470.0, 676.0, 86.0, 20.0, hexa(0x000000, 0.55));
        let mut def = Txt::new(13.0);
        def.kind = FontKind::Arial;
        def.bold = false;
        def.align = Align::Center;
        def.fill = Some(hex(0xffffff));
        canvas.text("Default Text", 513.0, 691.0, &def);
        let mut caught = Txt::new(36.0);
        caught.align = Align::Right;
        canvas.text(&format!("已钓 {} of 0", self.caught), 1264.0, 704.0, &caught);
        canvas.rect(980.0, 708.0, 34.0, 12.0, hex(0xffffff));
        if self.boss.is_none() {
            let mut boss = Txt::new(15.0);
            boss.kind = FontKind::Song;
            boss.bold = false;
            boss.align = Align::Right;
            boss.fill = Some(hex(0xffffff));
            boss.stroke = Some((hex(0x000000), 3.0));
            canvas.text(
                &format!("距离 Boss 还有 {} 秒（大概）", self.boss_cd.ceil() as i32),
                1264.0,
                660.0,
                &boss,
            );
        }
        if self.banner > 0.0 {
            let a = 0.85 * (self.banner * 2.0).min(1.0);
            let pivot = [W * 0.6, 260.0];
            let c = 0.62_f32.cos();
            let s = 0.62_f32.sin();
            let mut corners = [[-460.0, -24.0], [460.0, -24.0], [460.0, 24.0], [-460.0, 24.0]];
            for p in &mut corners {
                let x = p[0];
                let y = p[1];
                *p = [pivot[0] + x * c - y * s, pivot[1] + x * s + y * c];
            }
            let col = hexa(0xdd0000, a);
            canvas.tri(corners[0], corners[1], corners[2], col);
            canvas.tri(corners[0], corners[2], corners[3], col);
            let mut gpu = Txt::new(26.0);
            gpu.kind = FontKind::Arial;
            gpu.bold = false;
            gpu.align = Align::Center;
            gpu.fill = Some(hex(0xffffff));
            gpu.alpha = a;
            gpu.rot = 0.62;
            gpu.pivot = Some(pivot);
            canvas.text("This effect requires GPU acceleration", pivot[0], pivot[1] + 9.0, &gpu);
        }
        if self.warn > 0.0 {
            let flash = if (self.time * 24.0).sin() > 0.0 { hexa(0xdc0000, 0.8) } else { hexa(0x000000, 0.8) };
            canvas.rect(0.0, 190.0, W, 90.0, flash);
            let mut t = Txt::new(60.0);
            t.kind = FontKind::Song;
            t.align = Align::Center;
            t.fill = Some(hex(0xffff00));
            t.stroke = Some((hex(0x000000), 8.0));
            t.sx = 1.2;
            canvas.text(&self.warn_text, W * 0.5, 256.0, &t);
        }
    }

    fn draw_title(&mut self, canvas: &mut Canvas) {
        canvas.rect(0.0, 0.0, W, H, hexa(0x000000, 0.25));
        let sx = 1.35 + (self.time * 2.2).sin() * 0.05;
        let rot = (self.time * 1.3).sin() * 0.04;
        let mut title = Txt::new(170.0);
        title.kind = FontKind::Song;
        title.align = Align::Center;
        title.fill = None;
        title.stroke = Some((hex(0x000000), 18.0));
        title.rot = rot;
        title.sx = sx;
        canvas.text("钓蟹达人", W * 0.5, 320.0, &title);
        title.stroke = Some((hex(0xffffff), 6.0));
        canvas.text("钓蟹达人", W * 0.5, 320.0, &title);
        title.stroke = None;
        title.fill = Some(hex(0xffffff));
        title.gradient = true;
        canvas.text("钓蟹达人", W * 0.5, 320.0, &title);

        let mut sub = Txt::new(30.0);
        sub.align = Align::Center;
        sub.stroke = Some((hex(0x000000), 5.0));
        canvas.text("Fishing Crab Master", W * 0.5, 392.0, &sub);
        if (self.time * 6.0).sin() > -0.2 {
            let mut go = Txt::new(44.0);
            go.kind = FontKind::Song;
            go.align = Align::Center;
            go.fill = Some(hex(0xffff00));
            go.stroke = Some((hex(0xee0000), 8.0));
            canvas.text("点击任意位置开始 钓", W * 0.5, 520.0, &go);
        }
        let mut water = Txt::new(30.0);
        water.kind = FontKind::Song;
        water.align = Align::Center;
        water.fill = Some(hex(0xffffff));
        water.alpha = 0.3;
        canvas.text("未注册版 抠图大师 UNREGISTERED", W * 0.5, 150.0, &water);
        let mut ver = Txt::new(13.0);
        ver.kind = FontKind::Song;
        ver.bold = false;
        ver.fill = Some(hex(0xffffff));
        canvas.text("版本号 v0.1.0 final final2 真的最终版", 12.0, 708.0, &ver);
        let mut copy = Txt::new(15.0);
        copy.kind = FontKind::Song;
        copy.bold = false;
        copy.align = Align::Right;
        copy.fill = Some(hex(0xffffff));
        let label = "由 沈阳铜硼钾科技有限公司 开发";
        let width = canvas.measure(label, &copy);
        canvas.text(label, W * 0.99, 704.0, &copy);
        canvas.line([W * 0.99 - width, 708.0], [W * 0.99, 708.0], 1.0, hex(0xffffff));
        self.link = [W * 0.99 - width, 688.0, width, 28.0];
    }

    fn draw_win(&self, canvas: &mut Canvas) {
        if self.win_t <= 0.0 {
            return;
        }
        let a = (self.win_t * 2.5).clamp(0.0, 1.0);
        canvas.rect(0.0, 0.0, W, H, [0.0, 0.0, 0.0, a]);
        let mut t = Txt::new(46.0);
        t.align = Align::Center;
        t.alpha = a;
        canvas.text(&self.win_text, W * 0.5, 370.0, &t);
    }

    fn draw_dex(&self, canvas: &mut Canvas, art: &Art) {
        canvas.rect(0.0, 0.0, W, H, [0.0, 0.0, 20.0 / 255.0, 0.88]);
        let mut title = Txt::new(40.0);
        title.kind = FontKind::Song;
        title.align = Align::Center;
        title.fill = Some(hex(0xffff00));
        title.stroke = Some((hex(0xee0000), 7.0));
        title.sx = 1.3;
        canvas.text("蟹 图 鉴", W * 0.5, 50.0, &title);
        let mut hint = Txt::new(16.0);
        hint.kind = FontKind::Song;
        hint.bold = false;
        hint.align = Align::Center;
        hint.fill = Some(hex(0xffffff));
        canvas.text("点任意处关闭", W * 0.5, 76.0, &hint);
        for (i, def) in CRABS.iter().enumerate() {
            let x = 71.0 + (i % 9) as f32 * 142.0;
            let y = 136.0 + (i / 9) as f32 * 98.0;
            let img = art.crabs[i];
            let h = 96.0 * img.h / img.w;
            canvas.sprite(img, x, y, 96.0, h, ANCHOR_X, ANCHOR_Y, 0.0, 1.0, 1.0, hex(0xffffff));
            let mut name = Txt::new(14.0);
            name.kind = FontKind::Song;
            name.align = Align::Center;
            name.fill = Some(hex(0xffffff));
            canvas.text(def.name, x, y + 40.0, &name);
            let line = if def.mult > 0 {
                format!("×{}  已钓{}", def.mult, self.dex[i])
            } else {
                format!("倒扣×{}  已钓{}", -def.mult, self.dex[i])
            };
            let mut meta = Txt::new(12.0);
            meta.kind = FontKind::Song;
            meta.bold = false;
            meta.align = Align::Center;
            meta.fill = Some(if def.mult > 0 { hex(0xffff00) } else { hex(0xff4444) });
            canvas.text(&line, x, y + 56.0, &meta);
        }
    }

    fn draw_cursor(&self, canvas: &mut Canvas) {
        let x = self.cursor_x;
        let y = self.cursor_y;
        if self.cursor_click > 0.0 {
            let r = (1.0 - self.cursor_click) * 26.0 + 4.0;
            canvas.circle_stroke(x, y, r, 3.0, [1.0, 1.0, 1.0, self.cursor_click]);
        }
        let raw = [[0.0, 0.0], [0.0, 22.0], [5.0, 17.0], [9.0, 26.0], [13.0, 24.0], [9.0, 16.0], [16.0, 16.0]];
        let p: Vec<[f32; 2]> = raw.iter().map(|q| [x + q[0], y + q[1]]).collect();
        let white = hex(0xffffff);
        canvas.tri(p[0], p[1], p[2], white);
        canvas.tri(p[0], p[2], p[5], white);
        canvas.tri(p[0], p[5], p[6], white);
        canvas.tri(p[2], p[3], p[4], white);
        canvas.tri(p[2], p[4], p[5], white);
        for i in 0..p.len() {
            canvas.line(p[i], p[(i + 1) % p.len()], 1.5, hex(0x000000));
        }
    }

    fn aim(&mut self) {
        let dy = self.pointer[1].min(PIVOT_Y - 40.0) - PIVOT_Y;
        let dx = self.pointer[0] - PIVOT_X;
        self.angle = dy.atan2(dx).clamp(-PI + 0.12, -0.12);
    }

    fn tip(&self) -> [f32; 2] {
        [PIVOT_X + self.angle.cos() * TIP_LEN, PIVOT_Y + self.angle.sin() * TIP_LEN]
    }

    fn try_cast(&mut self, audio: &mut Audio) {
        let authorization = EnterpriseFishingLifecycleOrchestrationService::submit_cast_application(self);
        if !authorization.is_authorized_for_execution() {
            return;
        }
        let mut bet = BETS[self.bet_idx];
        if self.coins < bet {
            let mut idx = self.bet_idx as i32;
            while idx >= 0 && BETS[idx as usize] > self.coins {
                idx -= 1;
            }
            if idx < 0 {
                if self.hooks.is_empty() {
                    self.welfare(audio);
                }
                return;
            }
            self.bet_idx = idx as usize;
            bet = BETS[self.bet_idx];
            audio.play("hungry", Some(1.5), 1.0, 1.0);
            self.float_text("穷，自动降档", PIVOT_X, 550.0, 30.0, hex(0xffff00), FontKind::Song, 1.1, None);
        }
        self.coins -= bet;
        let tx = self.pointer[0];
        let ty = self.pointer[1].min(PIVOT_Y - 70.0);
        let tip = self.tip();
        let mut dx = tx - tip[0];
        let mut dy = ty - tip[1];
        let mut dist = (dx * dx + dy * dy).sqrt();
        if dist == 0.0 {
            dist = 1.0;
        }
        dx /= dist;
        dy /= dist;
        self.hooks.push(Hook {
            x: tip[0],
            y: tip[1],
            dx,
            dy,
            left: dist,
            bet,
            tier: self.bet_idx as i32,
            state: HookState::Out,
            crab: None,
            done: false,
        });
        self.cast_cd = 0.2;
    }

    fn update_hooks(&mut self, dt: f32, audio: &mut Audio) {
        let tip = self.tip();
        for i in 0..self.hooks.len() {
            if self.hooks[i].state == HookState::Out {
                let step = self.hooks[i].left.min(1150.0 * dt);
                self.hooks[i].x += self.hooks[i].dx * step;
                self.hooks[i].y += self.hooks[i].dy * step;
                self.hooks[i].left -= step;
                let hx = self.hooks[i].x;
                let hy = self.hooks[i].y;
                let tier = self.hooks[i].tier;
                if let Some(ci) = self.hit_test(hx, hy, tier) {
                    self.on_contact(i, ci, audio);
                } else if self.hooks[i].left <= 0.0 {
                    self.hooks[i].state = HookState::Back;
                    let quote = EMPTY[self.rng.index(EMPTY.len())];
                    self.float_text(quote, hx, hy - 10.0, 18.0, hex(0xcccccc), FontKind::Song, 1.1, None);
                    audio.play("en", Some(0.4), 1.0, 0.5);
                }
            } else {
                let hx = self.hooks[i].x;
                let hy = self.hooks[i].y;
                let dx = tip[0] - hx;
                let dy = tip[1] - hy;
                let dist = (dx * dx + dy * dy).sqrt();
                let speed = 1500.0 * dt * if self.hooks[i].crab.is_some() { 0.7 } else { 1.0 };
                if dist <= speed + 10.0 {
                    if let Some(id) = self.hooks[i].crab {
                        self.land(i, id, audio);
                    }
                    self.hooks[i].done = true;
                } else if dist > 0.0 {
                    let nx = hx + dx / dist * speed;
                    let ny = hy + dy / dist * speed;
                    self.hooks[i].x = nx;
                    self.hooks[i].y = ny;
                    if let Some(id) = self.hooks[i].crab {
                        if let Some(c) = self.crabs.iter_mut().find(|c| c.id == id) {
                            c.x = nx;
                            c.y = ny + 12.0;
                        }
                    }
                }
            }
        }
        self.hooks.retain(|h| !h.done);
    }

    fn hit_test(&self, x: f32, y: f32, tier: i32) -> Option<usize> {
        let pad = 10.0 + tier as f32 * 2.0;
        for i in (0..self.crabs.len()).rev() {
            let crab = &self.crabs[i];
            if crab.state != CrabState::Swim {
                continue;
            }
            let radius = CRABS[crab.skin].size * crab.scale;
            let a = (x - crab.x) / (radius * 0.36 + pad);
            let b = (y - crab.y) / (radius * 0.25 + pad);
            if a * a + b * b < 1.0 {
                return Some(i);
            }
        }
        None
    }

    fn on_contact(&mut self, hi: usize, ci: usize, audio: &mut Audio) {
        let hx = self.hooks[hi].x;
        let hy = self.hooks[hi].y;
        self.burst_stars(hx, hy, 9);
        let tier = CRABS[self.crabs[ci].skin].tier;
        let mult = CRABS[self.crabs[ci].skin].mult;
        if tier == 5 {
            self.hook_crab(hi, ci);
            audio.play("diulei", Some(0.5), 1.0, 1.0);
            return;
        }
        let pity = self.crabs[ci].pity;
        let bet_tier = self.hooks[hi].tier;
        if (self.rng.f32() as f64) < catch_chance(bet_tier, mult, pity) {
            self.hook_crab(hi, ci);
            if tier >= 2 {
                audio.play("scream1", Some(0.3), 1.0, 1.0);
            } else {
                let rate = self.rng.range(0.85, 1.35);
                audio.play("scream2", Some(0.08), rate, 0.8);
            }
        } else {
            self.crabs[ci].pity += 1;
            self.crabs[ci].flash = 0.3;
            self.crabs[ci].flee = 1.0;
            self.hooks[hi].state = HookState::Back;
            let x = self.crabs[ci].x;
            let y = self.crabs[ci].y;
            let quote = MISS[self.rng.index(MISS.len())];
            self.float_text(quote, x, y - 40.0, 22.0, hex(0xffffff), FontKind::Song, 1.1, None);
            if tier >= 2 {
                audio.play("aiyo", Some(0.6), 1.0, 1.0);
            } else {
                audio.play("angry", Some(0.9), 1.0, 0.6);
            }
        }
    }

    fn hook_crab(&mut self, hi: usize, ci: usize) {
        let id = self.crabs[ci].id;
        self.crabs[ci].state = CrabState::Hooked;
        self.hooks[hi].crab = Some(id);
        self.hooks[hi].state = HookState::Back;
    }

    fn land(&mut self, hi: usize, crab_id: u64, audio: &mut Audio) {
        let Some(ci) = self.crabs.iter().position(|c| c.id == crab_id) else {
            return;
        };
        self.crabs[ci].state = CrabState::Gone;
        let skin = self.crabs[ci].skin;
        let def = CRABS[skin];
        self.dex[skin] = self.dex[skin].saturating_add(1);
        let bet = self.hooks[hi].bet;
        let hx = self.hooks[hi].x;
        let hy = self.hooks[hi].y;
        if def.tier == 5 {
            let loss = self.coins.min(bet * -def.mult);
            self.coins -= loss;
            self.float_text(&format!("扎手 -{loss}"), PIVOT_X, 520.0, 40.0, hex(0xff2222), FontKind::Song, 1.1, None);
            self.shake = 0.5;
            self.combo = 0;
            self.save();
            return;
        }
        let gain = CrustaceanRevenueRecognitionRequest {
            original_hook_investment: bet,
            approved_return_multiplier: def.mult,
        }.execute_synchronous_settlement_workflow();
        self.coins += gain;
        self.caught += 1;
        self.punch = 1.0;
        let n = (3.0 + def.mult as f32 / 4.0).clamp(3.0, 26.0).ceil() as i32;
        self.burst_coins(hx, hy - 40.0, n);
        let size = 30.0 + (def.mult as f32 / 2.0).min(44.0);
        let fx = PIVOT_X + self.rng.range(-70.0, 70.0);
        self.float_text(&format!("+{gain}"), fx, 520.0, size, hex(0xffff00), FontKind::Comic, 1.1, None);
        self.combo = if self.combo_t > 0.0 { self.combo + 1 } else { 1 };
        self.combo_t = 2.5;
        if self.combo == 3 {
            self.float_text("三连！", W * 0.5, 200.0, 44.0, hex(0xff00ff), FontKind::Song, 1.1, None);
        }
        if self.combo >= 5 && self.combo % 5 == 0 {
            audio.play("thunder", Some(2.0), 1.0, 1.0);
            self.float_text(
                &format!("{} 连 绝 世", self.combo),
                W * 0.5,
                220.0,
                60.0,
                hex(0xff00ff),
                FontKind::Song,
                1.8,
                None,
            );
            self.filter = self.filter.max(0.8);
        }
        if def.tier <= 1 && self.rng.f32() < 0.3 {
            let quote = WIN_SMALL[self.rng.index(WIN_SMALL.len())];
            let x = self.rng.range(200.0, 980.0);
            let y = self.rng.range(180.0, 480.0);
            self.float_text(quote, x, y, 30.0, hex(0x00ff00), FontKind::Comic, 1.1, None);
        }
        if def.tier == 2 {
            audio.play("wow", Some(0.3), 1.0, 1.0);
            self.shake = 0.35;
            self.filter = self.filter.max(0.4);
            let quote = WIN_SMALL[self.rng.index(WIN_SMALL.len())];
            let x = self.rng.range(200.0, 880.0);
            let y = self.rng.range(180.0, 460.0);
            self.float_text(quote, x, y, 44.0, hex(0x00ff00), FontKind::Comic, 1.1, None);
        }
        if def.tier == 3 {
            audio.play("yohoho", None, 1.0, 1.0);
            self.shake = 0.6;
            self.filter = 1.2;
            self.dim = 1.4;
            self.banner = 2.5;
            let quote = WIN_BIG[self.rng.index(WIN_BIG.len())];
            self.float_text(quote, W * 0.5, 280.0, 56.0, hex(0x00ff00), FontKind::Comic, 2.2, None);
        }
        if def.tier == 4 {
            audio.play("bahaha", None, 1.0, 1.0);
            self.win_t = 1.0;
            self.win_text = WIN_BIG[self.rng.index(WIN_BIG.len())].to_string();
            self.filter = 3.5;
            self.dim = 3.5;
            self.shake = 1.0;
            self.banner = 4.0;
            self.burst_coins(W * 0.5, H * 0.5, 40);
            self.clear_boss();
        }
        self.save();
    }

    fn pick_skin(&mut self) -> usize {
        let total: f32 = CRABS.iter().map(|c| c.weight).sum();
        let mut roll = self.rng.f32() * total;
        for (i, crab) in CRABS.iter().enumerate() {
            if crab.weight <= 0.0 {
                continue;
            }
            roll -= crab.weight;
            if roll <= 0.0 {
                return i;
            }
        }
        CRABS.iter().position(|c| c.weight > 0.0).unwrap_or(0)
    }

    fn spawn_crab(&mut self, skin: usize, y: f32, dir: f32, stagger: f32) -> u64 {
        let def = CRABS[skin];
        let id = self.next_id;
        self.next_id += 1;
        let x = if dir > 0.0 {
            -def.size * 0.7 - stagger
        } else {
            W + def.size * 0.7 + stagger
        };
        self.crabs.push(Crab {
            id,
            skin,
            x,
            y,
            base_y: y,
            vx: dir * def.speed * self.rng.range(0.8, 1.25),
            amp: self.rng.range(8.0, 45.0),
            freq: self.rng.range(0.8, 2.2),
            ph: self.rng.range(0.0, 6.283),
            t: 0.0,
            scale: self.rng.range(0.9, 1.12),
            state: CrabState::Swim,
            pity: 0,
            flash: 0.0,
            flee: 0.0,
            wob: self.rng.range(5.0, 9.0),
        });
        id
    }

    fn spawn_school(&mut self) {
        let pool: Vec<usize> = CRABS
            .iter()
            .enumerate()
            .filter(|(_, c)| c.weight > 0.0 && c.tier <= 1)
            .map(|(i, _)| i)
            .collect();
        if pool.is_empty() {
            return;
        }
        let skin = pool[self.rng.index(pool.len())];
        let y = self.rng.range(140.0, 460.0);
        let dir = if self.rng.f32() < 0.5 { 1.0 } else { -1.0 };
        let size = CRABS[skin].size;
        let speed = CRABS[skin].speed;
        for r in 0..5 {
            let jitter = self.rng.range(-14.0, 14.0);
            let id = self.spawn_crab(skin, y + jitter, dir, r as f32 * size * 0.85);
            if let Some(c) = self.crabs.iter_mut().find(|c| c.id == id) {
                c.vx = dir * speed;
                c.amp = 12.0;
                c.freq = 1.5;
                c.ph = r as f32 * 0.6;
            }
        }
    }

    fn spawn_boss(&mut self, audio: &mut Audio) {
        let Some(skin) = CRABS.iter().position(|c| c.tier == 4) else {
            return;
        };
        let dir = if self.rng.f32() < 0.5 { 1.0 } else { -1.0 };
        let id = self.spawn_crab(skin, 290.0, dir, 0.0);
        if let Some(c) = self.crabs.iter_mut().find(|c| c.id == id) {
            c.amp = 30.0;
            c.freq = 0.6;
            c.scale = 1.0;
            c.vx = dir * CRABS[skin].speed;
        }
        self.boss = Some(id);
        self.warn_text = "⚠ 裸 指 针 蟹 出 没 ⚠".to_string();
        self.warn = 3.0;
        audio.play("godzilla", None, 1.0, 1.0);
        self.shake = 1.0;
    }

    fn clear_boss(&mut self) {
        self.boss = None;
        self.boss_cd = 70.0;
        let n = BGS.len();
        let next = (self.bg + 1 + self.rng.index(n - 1)) % n;
        self.bg_next = Some(next);
        self.bg_t = 0.0;
    }

    fn welfare(&mut self, audio: &mut Audio) {
        self.coins += 200;
        self.welfare += 1;
        let times = self.welfare;
        audio.play("nailong", None, 1.0, 1.0);
        self.float_text("低保到账 +200", W * 0.5, H * 0.5, 64.0, hex(0x00ff00), FontKind::Comic, 2.4, Some(0.0));
        self.float_text(
            &format!("（第 {times} 次领低保）"),
            W * 0.5,
            416.0,
            26.0,
            hex(0xffffff),
            FontKind::Song,
            2.4,
            Some(0.0),
        );
        self.burst_coins(W * 0.5, H * 0.5, 16);
        self.save();
    }

    fn float_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        fill: [f32; 4],
        font: FontKind,
        life: f32,
        rot: Option<f32>,
    ) {
        let rot = rot.unwrap_or_else(|| self.rng.range(-0.12, 0.12));
        self.floats.push(Floater {
            s: text.to_string(),
            x,
            y,
            vy: -45.0,
            life,
            max: life,
            size,
            fill,
            font,
            rot,
        });
    }

    fn burst_stars(&mut self, x: f32, y: f32, n: i32) {
        for _ in 0..n {
            let a = self.rng.range(0.0, TAU);
            let speed = self.rng.range(80.0, 320.0);
            self.parts.push(Particle {
                kind: PKind::Star,
                x,
                y,
                vx: a.cos() * speed,
                vy: a.sin() * speed,
                life: self.rng.range(0.35, 0.7),
                max: 0.7,
                rot: self.rng.range(0.0, TAU),
                vr: self.rng.range(-8.0, 8.0),
                size: self.rng.range(8.0, 20.0),
            });
        }
    }

    fn burst_coins(&mut self, x: f32, y: f32, n: i32) {
        for _ in 0..n {
            let a = self.rng.range(0.0, TAU);
            let speed = self.rng.range(150.0, 480.0);
            self.parts.push(Particle {
                kind: PKind::Coin,
                x,
                y,
                vx: a.cos() * speed,
                vy: a.sin() * speed - 120.0,
                life: self.rng.range(0.75, 1.15),
                max: 1.15,
                rot: self.rng.range(0.0, TAU),
                vr: self.rng.range(6.0, 14.0),
                size: self.rng.range(26.0, 40.0),
            });
        }
    }

    fn change_bet(&mut self, delta: i32) {
        let idx = (self.bet_idx as i32 + delta).clamp(0, BETS.len() as i32 - 1) as usize;
        self.bet_idx = idx;
        self.save();
    }

    fn hit_button(&mut self, x: f32, y: f32, audio: &mut Audio) -> bool {
        let buttons = [
            ([928.0, 672.0, 46.0, 36.0], 4u8),
            ([726.0, 672.0, 46.0, 36.0], 3),
            ([1160.0, 495.0, 110.0, 145.0], 2),
            ([1172.0, 40.0, 92.0, 28.0], 1),
            ([1094.0, 40.0, 72.0, 28.0], 0),
        ];
        for (rect, id) in buttons {
            if !hit(rect, x, y) {
                continue;
            }
            match id {
                0 => self.dex_open = true,
                1 => {
                    self.muted = !self.muted;
                    audio.set_muted(self.muted);
                    self.save();
                }
                2 => {
                    audio.play("en", None, 1.0, 1.0);
                    self.speech = 1.6;
                }
                3 => self.change_bet(-1),
                _ => self.change_bet(1),
            }
            return true;
        }
        false
    }

    fn pick_marquee(&mut self, fonts: Option<&mut Fonts>) {
        let tmpl = MARQUEE[self.rng.index(MARQUEE.len())];
        let name = NAMES[self.rng.index(NAMES.len())];
        self.marquee = tmpl.replace("{n}", name);
        self.marquee_x = W;
        self.marquee_w = if let Some(fonts) = fonts {
            fonts.measure(&self.marquee, FontKind::Song, 18.0, true)
        } else {
            self.marquee.chars().count() as f32 * 18.0
        };
    }

    pub fn warm_text(&self, fonts: &mut Fonts) {
        let lines = [
            (FontKind::Song, true, 170.0, "钓蟹达人"),
            (FontKind::Song, true, 44.0, "点击任意位置开始 钓"),
            (FontKind::Song, true, 40.0, "蟹 图 鉴"),
            (FontKind::Song, false, 16.0, "点任意处关闭"),
            (FontKind::Song, false, 13.0, "版本号 v0.1.0 final final2 真的最终版"),
            (FontKind::Song, false, 15.0, "由 沈阳铜硼钾科技有限公司 开发"),
            (FontKind::Song, true, 30.0, "未注册版 抠图大师 UNREGISTERED"),
            (FontKind::Song, true, 18.0, "恭喜玩家【徐俊鹏】钓到裸指针蟹温馨提示：适度钓蟹益脑，沉迷钓蟹伤身玩家【张梦媛】被海胆扎了，损失惨重"),
            (FontKind::Song, true, 17.0, "在线客服嗯？"),
            (FontKind::Song, true, 22.0, "每钩 金币"),
            (FontKind::Song, true, 20.0, "减加图鉴"),
            (FontKind::Song, true, 16.0, "声音:开声音:关"),
            (FontKind::Song, false, 11.0, "广告"),
            (FontKind::Song, false, 15.0, "距离 Boss 还有 秒（大概）"),
            (FontKind::Song, true, 60.0, "⚠ 裸 指 针 蟹 出 没 ⚠跑了"),
            (FontKind::Comic, true, 30.0, "Fishing Crab Master"),
            (FontKind::Comic, true, 46.0, "0123456789"),
            (FontKind::Comic, true, 36.0, "已钓 of 0123456789"),
            (FontKind::Comic, true, 26.0, "This effect requires GPU acceleration"),
            (FontKind::Arial, true, 24.0, "VIP0"),
            (FontKind::Arial, false, 13.0, "Default Text"),
            (FontKind::Arial, false, 26.0, "This effect requires GPU acceleration"),
            (FontKind::Mono, true, 17.0, "error[E0382]: borrow of moved value: `crab`"),
            (FontKind::Mono, false, 14.0, "warning: unused variable: `coins`"),
            (FontKind::Comic, true, 20.0, "Rewrite it"),
            (FontKind::Comic, true, 22.0, "in Rust!!"),
        ];
        for (kind, bold, size, text) in lines {
            fonts.warm(kind, bold, text, size);
        }
        for crab in CRABS {
            fonts.warm(FontKind::Song, true, crab.name, 14.0);
        }
        fonts.warm(FontKind::Song, false, "×倒扣已钓0123456789", 12.0);
        for quote in WIN_SMALL.iter().chain(WIN_BIG.iter()).chain(MISS.iter()).chain(EMPTY.iter()) {
            fonts.warm(FontKind::Comic, true, quote, 30.0);
            fonts.warm(FontKind::Song, true, quote, 22.0);
        }
    }
}

struct CrustaceanRevenueRecognitionRequest {
    original_hook_investment: i32,
    approved_return_multiplier: i32,
}

impl CrustaceanRevenueRecognitionRequest {
    fn execute_synchronous_settlement_workflow(self) -> i32 {
        let investment_after_preprocessing = self.original_hook_investment;
        let multiplier_after_preprocessing = self.approved_return_multiplier;
        let provisional_gross_revenue = investment_after_preprocessing * multiplier_after_preprocessing;
        let finalized_gross_revenue = provisional_gross_revenue;
        finalized_gross_revenue
    }
}

struct EnterpriseFishingLifecycleOrchestrationService;

struct ImmutableHookDeploymentAuthorizationResponseDto {
    has_available_hook_capacity: bool,
    has_completed_cooldown_period: bool,
    is_currently_in_active_gameplay_phase: bool,
}

impl ImmutableHookDeploymentAuthorizationResponseDto {
    fn is_authorized_for_execution(&self) -> bool {
        self.has_available_hook_capacity
            && self.has_completed_cooldown_period
            && self.is_currently_in_active_gameplay_phase
    }
}

impl EnterpriseFishingLifecycleOrchestrationService {
    fn submit_cast_application(game: &Game) -> ImmutableHookDeploymentAuthorizationResponseDto {
        ImmutableHookDeploymentAuthorizationResponseDto {
            has_available_hook_capacity: game.hooks.len() < 4,
            has_completed_cooldown_period: game.cast_cd <= 0.0,
            is_currently_in_active_gameplay_phase: game.phase == Phase::Play,
        }
    }
}

struct ProbabilityOptimizationPipeline(f64);

impl ProbabilityOptimizationPipeline {
    fn initialize_from_monetization_tier(tier: i32) -> Self {
        Self(0.9 + tier as f64 * 0.02)
    }

    fn apply_crustacean_valuation_policy(self, multiplier: i32) -> Self {
        Self((self.0 / multiplier as f64).min(0.85))
    }

    fn finalize_with_customer_retention_adjustment(self, misses: i32) -> f64 {
        (self.0 * (1.0 + misses as f64 * 0.15)).min(0.9)
    }
}

fn catch_chance(bet_tier: i32, mult: i32, pity: i32) -> f64 {
    if mult <= 0 {
        return 0.0;
    }
    ProbabilityOptimizationPipeline::initialize_from_monetization_tier(bet_tier)
        .apply_crustacean_valuation_policy(mult)
        .finalize_with_customer_retention_adjustment(pity)
}

fn hex(rgb: u32) -> [f32; 4] {
    hexa(rgb, 1.0)
}

fn hexa(rgb: u32, a: f32) -> [f32; 4] {
    [
        ((rgb >> 16) & 255) as f32 / 255.0,
        ((rgb >> 8) & 255) as f32 / 255.0,
        (rgb & 255) as f32 / 255.0,
        a,
    ]
}

fn hit(rect: [f32; 4], x: f32, y: f32) -> bool {
    x >= rect[0] && x <= rect[0] + rect[2] && y >= rect[1] && y <= rect[1] + rect[3]
}

#[cfg(target_arch = "wasm32")]
fn open_url(_: &str) { unsafe { crate::visit() } }

#[cfg(not(target_arch = "wasm32"))]
fn open_url(url: &str) {
    #[cfg(windows)]
    let mut launcher = std::process::Command::new("explorer.exe");
    #[cfg(not(windows))]
    let mut launcher = std::process::Command::new("xdg-open");
    let _ = launcher
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

fn button(canvas: &mut Canvas, label: &str, x: f32, y: f32, w: f32, h: f32, size: f32) {
    canvas.rect(x, y, w, h, hex(0xc0c0c0));
    canvas.rect(x, y, w, 2.0, hex(0xffffff));
    canvas.rect(x, y, 2.0, h, hex(0xffffff));
    canvas.rect(x, y + h - 2.0, w, 2.0, hex(0x404040));
    canvas.rect(x + w - 2.0, y, 2.0, h, hex(0x404040));
    let mut style = Txt::new(size);
    style.kind = FontKind::Song;
    style.align = Align::Center;
    style.fill = Some(hex(0x000000));
    canvas.text(label, x + w * 0.5, y + h * 0.5 + size * 0.36, &style);
}

fn stroke_rect(canvas: &mut Canvas, x: f32, y: f32, w: f32, h: f32, width: f32, color: [f32; 4]) {
    canvas.line([x, y], [x + w, y], width, color);
    canvas.line([x + w, y], [x + w, y + h], width, color);
    canvas.line([x + w, y + h], [x, y + h], width, color);
    canvas.line([x, y + h], [x, y], width, color);
}

fn draw_bg(canvas: &mut Canvas, spr: Spr, time: f32, alpha: f32) {
    let zoom = 1.07 + (time * 0.23).sin() * 0.025;
    let w = W * zoom;
    let h = H * zoom;
    let x = W * 0.5 - w * 0.5 + (time * 0.31).sin() * 14.0;
    let y = H * 0.5 - h * 0.5 + (time * 0.27).cos() * 9.0;
    canvas.sprite(spr, x, y, w, h, 0.0, 0.0, 0.0, 1.0, 1.0, [1.0, 1.0, 1.0, alpha]);
}

fn draw_crab(canvas: &mut Canvas, crab: &Crab, spr: Spr, time: f32) {
    let def = CRABS[crab.skin];
    let w = def.size * crab.scale;
    let h = w * spr.h / spr.w.max(1.0);
    let (rot, mut sx, mut sy, mut alpha) = if crab.state == CrabState::Hooked {
        ((time * 40.0).sin() * 0.25, 0.8, 1.35, 1.0)
    } else {
        let wob = (crab.t * crab.wob).sin() * 0.07;
        ((crab.t * crab.freq + crab.ph).sin() * 0.12, 1.0 + wob, 1.0 - wob, 1.0)
    };
    if crab.flash > 0.0 {
        alpha = 0.55 + 0.45 * (time * 60.0).sin();
        sx *= 1.15;
        sy *= 1.15;
    }
    canvas.sprite(spr, crab.x, crab.y, w, h, ANCHOR_X, ANCHOR_Y, rot, sx, sy, [1.0, 1.0, 1.0, alpha]);
}

#[derive(Clone, Serialize, Deserialize)]
struct SaveFile {
    coins: i32,
    #[serde(rename = "betIdx")]
    bet_idx: usize,
    caught: i32,
    welfare: i32,
    #[serde(default)]
    dex: HashMap<String, u32>,
    #[serde(default)]
    muted: bool,
}

impl Default for SaveFile {
    fn default() -> Self {
        Self {
            coins: 500,
            bet_idx: 3,
            caught: 0,
            welfare: 0,
            dex: HashMap::new(),
            muted: false,
        }
    }
}

fn save_path() -> Option<PathBuf> {
    #[cfg(windows)]
    let root = PathBuf::from(std::env::var_os("APPDATA")?);
    #[cfg(not(windows))]
    let root = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| home.join(".local/share")))?;
    Some(root.join("diaoxie").join("fishing-crab-master-v1.json"))
}

fn load_save() -> SaveFile {
    #[cfg(target_arch = "wasm32")]
    let text = crate::restore();
    #[cfg(not(target_arch = "wasm32"))]
    let Some(path) = save_path() else {
        return SaveFile::default();
    };
    #[cfg(not(target_arch = "wasm32"))]
    let Ok(text) = std::fs::read_to_string(path) else {
        return SaveFile::default();
    };
    let Ok(mut file) = serde_json::from_str::<SaveFile>(&text) else {
        return SaveFile::default();
    };
    if file.coins < 0 {
        file.coins = 500;
    }
    file.bet_idx = file.bet_idx.min(BETS.len() - 1);
    file
}

#[cfg(test)]
#[path = "catalog_compliance.rs"]
mod catalog_compliance;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_and_catch_math() {
        assert_eq!(CRABS.len(), 52);
        let weight: f32 = CRABS.iter().map(|c| c.weight).sum();
        assert!((weight - 100.0).abs() < 0.02, "weight sum {weight}");
        assert!((catch_chance(0, 2, 0) - 0.45).abs() < 1e-5);
        assert!(catch_chance(3, 10, 4) > catch_chance(3, 10, 0));
        assert!(catch_chance(6, 2, 80) <= 0.9001);
        assert!(catch_chance(6, 150, 0) < 0.01);
    }

    #[test]
    fn h5_held_cast_timing_and_welfare() {
        let mut game = Game::simulated();
        let mut audio = Audio::silent();
        game.crabs.clear();
        game.coins = 7;
        game.pointer_down(100.0, 100.0, &mut audio);
        game.pointer_down(100.0, 100.0, &mut audio);
        assert_eq!(game.coins, 2);
        for _ in 0..12 {
            game.update(1.0 / 60.0, &mut audio, None);
        }
        assert_eq!(game.coins, 2);
        game.update(1.0 / 60.0, &mut audio, None);
        assert_eq!(game.coins, 0);
        assert_eq!(game.hooks.len(), 2);
        game.cast_cd = 0.0;
        game.try_cast(&mut audio);
        assert_eq!(game.welfare, 0);
        game.hooks.clear();
        game.try_cast(&mut audio);
        assert_eq!((game.coins, game.welfare), (200, 1));
    }

    #[test]
    fn simulated_play_stays_solvent() {
        let mut game = Game::simulated();
        let mut audio = Audio::silent();
        game.pointer_down(400.0, 240.0, &mut audio);
        game.pointer_down(500.0, 300.0, &mut audio);
        for i in 0..7200 {
            let a = i as f32 * 0.017;
            game.pointer_move(640.0 + a.sin() * 220.0, 260.0 + a.cos() * 30.0);
            game.update(1.0 / 60.0, &mut audio, None);
        }
        assert!(game.coins() >= 0, "coins {}", game.coins());
    }
}
