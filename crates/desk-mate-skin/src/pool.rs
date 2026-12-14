use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Weak};

use crate::loader::load_skin;
use crate::sprite::LoadedSkin;

pub struct SkinPool {
    skins_root: PathBuf,
    entries: HashMap<String, Weak<LoadedSkin>>,
}

impl SkinPool {
    pub fn new(skins_root: PathBuf) -> Self {
        Self {
            skins_root,
            entries: HashMap::new(),
        }
    }

    pub fn skins_root(&self) -> &PathBuf {
        &self.skins_root
    }

    fn normalize(skin_id: &str) -> String {
        skin_id.trim().to_lowercase()
    }

    pub fn acquire(&mut self, skin_id: &str) -> Arc<LoadedSkin> {
        let key = Self::normalize(skin_id);
        if let Some(weak) = self.entries.get(&key) {
            if let Some(existing) = weak.upgrade() {
                return existing;
            }
        }

        let loaded = load_skin(&self.skins_root, skin_id);
        let actual_key = Self::normalize(&loaded.id);
        if actual_key != key {
            if let Some(weak) = self.entries.get(&actual_key) {
                if let Some(existing) = weak.upgrade() {
                    return existing;
                }
            }
        }

        let arc = Arc::new(loaded);
        self.entries.insert(actual_key, Arc::downgrade(&arc));
        arc
    }

    pub fn invalidate(&mut self, skin_id: &str) {
        let key = Self::normalize(skin_id);
        self.entries.remove(&key);
    }

    pub fn invalidate_all(&mut self) {
        self.entries.clear();
    }

    pub fn active_count(&self) -> usize {
        self.entries
            .values()
            .filter(|w| w.strong_count() > 0)
            .count()
    }
}
