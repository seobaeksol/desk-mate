use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const MAX_INSTANCES: usize = 12;
pub const DEFAULT_SIZE: i32 = 220;
pub const DEFAULT_REST_MS: u32 = 800;

pub const SIZE_PRESETS: [i32; 6] = [80, 110, 150, 220, 300, 400];
pub const REST_MS_PRESETS: [u32; 4] = [500, 800, 1500, 3000];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LanguagePref {
    #[default]
    System,
    Ko,
    En,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InstanceConfig {
    pub id: String,
    pub skin: String,
    pub size: i32,
    pub rest_ms: u32,
    pub on_top: bool,
    pub fixed: bool,
    pub origin: Option<(i32, i32)>,
}

impl Default for InstanceConfig {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4().simple().to_string(),
            skin: String::new(),
            size: DEFAULT_SIZE,
            rest_ms: DEFAULT_REST_MS,
            on_top: true,
            fixed: false,
            origin: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub language: LanguagePref,
    pub instances: Vec<InstanceConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: LanguagePref::System,
            instances: vec![InstanceConfig::default()],
        }
    }
}

impl AppConfig {
    pub fn sanitize(&mut self) {
        let mut seen = HashSet::new();
        let mut out = Vec::with_capacity(self.instances.len().min(MAX_INSTANCES));
        for mut item in self.instances.drain(..) {
            if out.len() >= MAX_INSTANCES {
                break;
            }
            let key = item.id.trim().to_ascii_lowercase();
            if key.is_empty() || !seen.insert(key) {
                item.id = Uuid::new_v4().simple().to_string();
                seen.insert(item.id.to_ascii_lowercase());
            }
            if !(40..=600).contains(&item.size) {
                item.size = DEFAULT_SIZE;
            }
            if !(100..=10_000).contains(&item.rest_ms) {
                item.rest_ms = DEFAULT_REST_MS;
            }
            out.push(item);
        }
        if out.is_empty() {
            out.push(InstanceConfig::default());
        }
        self.instances = out;
    }
}

pub fn default_config_path() -> PathBuf {
    if let Some(dir) = dirs::config_dir() {
        dir.join("desk-mate").join("config.json")
    } else {
        PathBuf::from("config.json")
    }
}

pub fn load_config(path: &Path) -> AppConfig {
    let Ok(raw) = fs::read_to_string(path) else {
        return AppConfig::default();
    };
    let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) else {
        return AppConfig::default();
    };
    cfg.sanitize();
    cfg
}

pub fn save_config_atomic(path: &Path, cfg: &AppConfig) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json.as_bytes())?;
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp, path)
}
