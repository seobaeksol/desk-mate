use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mood {
    Rest,
    Typing,
    Fast,
    Back,
    Enter,
}

impl Mood {
    pub const ALL: [Mood; 5] = [
        Mood::Rest,
        Mood::Typing,
        Mood::Fast,
        Mood::Back,
        Mood::Enter,
    ];

    pub const fn index(self) -> usize {
        match self {
            Mood::Rest => 0,
            Mood::Typing => 1,
            Mood::Fast => 2,
            Mood::Back => 3,
            Mood::Enter => 4,
        }
    }

    pub const fn file_key(self) -> &'static str {
        match self {
            Mood::Rest => "rest",
            Mood::Typing => "type",
            Mood::Fast => "fast",
            Mood::Back => "back",
            Mood::Enter => "enter",
        }
    }

    pub fn from_file_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "rest" => Some(Mood::Rest),
            "type" | "typing" => Some(Mood::Typing),
            "fast" => Some(Mood::Fast),
            "back" | "backspace" => Some(Mood::Back),
            "enter" => Some(Mood::Enter),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyKind {
    Enter,
    Backspace,
    Other,
}

impl KeyKind {
    pub const fn from_vk(vk: i32) -> Self {
        match vk {
            13 => KeyKind::Enter,
            8 => KeyKind::Backspace,
            _ => KeyKind::Other,
        }
    }
}
