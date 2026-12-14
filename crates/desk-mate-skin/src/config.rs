use desk_mate_core::{FrameTimingConfig, Mood};
use serde_json::{Map, Value};

#[derive(Debug, Clone)]
pub struct SkinConfig {
    pub name: Option<String>,
    pub scale: f32,
    pub auto_fit: bool,
    pub pixel_art: bool,
    pub enter_hold_sec: f64,
    pub mood_scale: [f32; 5],
    pub fps: [Option<f64>; 5],
}

impl Default for SkinConfig {
    fn default() -> Self {
        Self {
            name: None,
            scale: 1.0,
            auto_fit: true,
            pixel_art: false,
            enter_hold_sec: 1.2,
            mood_scale: [1.0; 5],
            fps: [None; 5],
        }
    }
}

impl SkinConfig {
    pub fn timing(&self) -> FrameTimingConfig {
        FrameTimingConfig {
            fps: self.fps,
            enter_hold_sec: self.enter_hold_sec,
        }
    }

    pub fn to_pretty_json(&self) -> String {
        let mut root = Map::new();
        if let Some(ref name) = self.name {
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                root.insert("name".into(), Value::String(trimmed.to_string()));
            }
        }
        root.insert("scale".into(), json_f64(self.scale as f64));
        root.insert("autoFit".into(), Value::Bool(self.auto_fit));
        root.insert("pixelArt".into(), Value::Bool(self.pixel_art));
        root.insert("enterHoldSec".into(), json_f64(self.enter_hold_sec));

        let mut ms = Map::new();
        let mut fps_map = Map::new();
        for mood in Mood::ALL {
            let key = mood.file_key();
            ms.insert(key.into(), json_f64(self.mood_scale[mood.index()] as f64));
            let fps_val = self.fps[mood.index()].unwrap_or(0.0);
            fps_map.insert(key.into(), json_f64(fps_val));
        }
        root.insert("moodScale".into(), Value::Object(ms));
        root.insert("fps".into(), Value::Object(fps_map));

        serde_json::to_string_pretty(&Value::Object(root)).unwrap_or_else(|_| "{}".into())
    }
}

fn json_f64(v: f64) -> Value {
    let rounded = (v * 10_000.0).round() / 10_000.0;
    serde_json::Number::from_f64(rounded)
        .map(Value::Number)
        .unwrap_or(Value::from(0))
}

/// Lenient, case-insensitive `skin.json` parser. Returns defaults on malformed input.
pub fn parse_skin_json(raw: &str) -> SkinConfig {
    let mut cfg = SkinConfig::default();
    let Ok(Value::Object(root)) = serde_json::from_str::<Value>(raw) else {
        return cfg;
    };

    if let Some(Value::String(s)) = get_ci(&root, "name") {
        let trimmed = s.trim();
        if !trimmed.is_empty() {
            cfg.name = Some(trimmed.to_string());
        }
    }
    if let Some(v) = get_f64_ci(&root, "scale") {
        if v > 0.05 {
            cfg.scale = v as f32;
        }
    }
    if let Some(v) = get_bool_ci(&root, "autoFit") {
        cfg.auto_fit = v;
    }
    if let Some(v) = get_bool_ci(&root, "pixelArt") {
        cfg.pixel_art = v;
    }
    if let Some(v) = get_f64_ci(&root, "enterHoldSec") {
        if v > 0.1 {
            cfg.enter_hold_sec = v;
        }
    }
    if let Some(Value::Object(ms)) = get_ci(&root, "moodScale") {
        for mood in Mood::ALL {
            if let Some(v) = get_f64_ci(ms, mood.file_key()) {
                if v > 0.05 {
                    cfg.mood_scale[mood.index()] = v as f32;
                }
            }
        }
    }
    if let Some(Value::Object(fps_obj)) = get_ci(&root, "fps") {
        for mood in Mood::ALL {
            if let Some(v) = get_f64_ci(fps_obj, mood.file_key()) {
                if v > 0.0 {
                    cfg.fps[mood.index()] = Some(v);
                }
            }
        }
    }

    cfg
}

fn get_ci<'a>(map: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    map.iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v)
}

fn get_f64_ci(map: &Map<String, Value>, key: &str) -> Option<f64> {
    match get_ci(map, key)? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

fn get_bool_ci(map: &Map<String, Value>, key: &str) -> Option<bool> {
    match get_ci(map, key)? {
        Value::Bool(b) => Some(*b),
        Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => None,
        },
        _ => None,
    }
}
