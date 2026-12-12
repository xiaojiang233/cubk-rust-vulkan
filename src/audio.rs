use std::collections::HashMap;
use std::io::Cursor;
use std::time::Instant;

use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};

pub struct Audio {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    clips: HashMap<String, Vec<u8>>,
    last: HashMap<String, f32>,
    sinks: Vec<Sink>,
    start: Instant,
    muted: bool,
}

impl Audio {
    pub fn embedded() -> Self {
        let (stream, handle) = match OutputStream::try_default() {
            Ok(pair) => (Some(pair.0), Some(pair.1)),
            Err(err) => {
                eprintln!("音频设备不可用，游戏将静音运行: {err}");
                (None, None)
            }
        };
        let mut clips = HashMap::new();
        for path in crate::assets::Sounds::iter() {
            let path = path.as_ref();
            if !path.to_ascii_lowercase().ends_with(".mp3") {
                continue;
            }
            let file_name = path.rsplit(['/', '\\']).next().unwrap_or(path);
            let name = file_name.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(file_name);
            if let Some(file) = crate::assets::Sounds::get(path) {
                clips.insert(name.to_string(), file.data.into_owned());
            }
        }
        Self {
            _stream: stream,
            handle,
            clips,
            last: HashMap::new(),
            sinks: Vec::new(),
            start: Instant::now(),
            muted: false,
        }
    }

    pub fn silent() -> Self {
        Self {
            _stream: None,
            handle: None,
            clips: HashMap::new(),
            last: HashMap::new(),
            sinks: Vec::new(),
            start: Instant::now(),
            muted: true,
        }
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        let volume = if muted { 0.0 } else { 1.0 };
        for sink in &self.sinks {
            sink.set_volume(volume);
        }
    }

    pub fn play(&mut self, name: &str, gap: Option<f32>, rate: f32, vol: f32) {
        let now = self.start.elapsed().as_secs_f32();
        if let Some(gap) = gap {
            let prev = self.last.get(name).copied().unwrap_or(-99.0);
            if now - prev < gap {
                return;
            }
        }
        self.last.insert(name.to_string(), now);
        let Some(handle) = &self.handle else {
            return;
        };
        let Some(bytes) = self.clips.get(name) else {
            return;
        };
        let Ok(decoder) = Decoder::new(Cursor::new(bytes.clone())) else {
            return;
        };
        let source = decoder.amplify(vol).speed(rate.max(0.05));
        let Ok(sink) = Sink::try_new(handle) else {
            return;
        };
        sink.set_volume(if self.muted { 0.0 } else { 1.0 });
        sink.append(source);
        self.sinks.push(sink);
        if self.sinks.len() > 24 {
            self.sinks.retain(|s| !s.empty());
        }
    }
}
