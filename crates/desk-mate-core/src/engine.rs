use std::collections::VecDeque;

use crate::mood::{KeyKind, Mood};
use crate::spring::Spring;

pub const CPS_WINDOW_SEC: f64 = 1.2;
pub const FAST_ENTER_CPS: f64 = 6.5;
pub const FAST_EXIT_CPS: f64 = 4.5;
pub const FAST_MIN_HOLD_SEC: f64 = 0.7;
pub const BACK_HOLD_SEC: f64 = 0.4;
pub const MAX_TICK_DT: f32 = 0.05;

#[derive(Debug, Clone, Copy)]
pub struct FrameTimingConfig {
    pub fps: [Option<f64>; 5],
    pub enter_hold_sec: f64,
}

impl Default for FrameTimingConfig {
    fn default() -> Self {
        Self {
            fps: [None; 5],
            enter_hold_sec: 1.2,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CharacterEngine {
    pub mood: Mood,
    pub frame: usize,
    pub cps: f64,
    pub squash: Spring,
    pub tilt: Spring,
    pub lift: Spring,

    key_times: VecDeque<f64>,
    last_key: f64,
    last_back: f64,
    fast_since: f64,
    frame_clock: f64,
    key_count: u64,
    dirty: bool,
}

impl CharacterEngine {
    pub fn new(initial_parity: u64, now: f64) -> Self {
        Self {
            mood: Mood::Rest,
            frame: 0,
            cps: 0.0,
            squash: Spring::new(),
            tilt: Spring::new(),
            lift: Spring::new(),
            key_times: VecDeque::new(),
            last_key: now - 10.0,
            last_back: now - 10.0,
            fast_since: now,
            frame_clock: now,
            key_count: initial_parity,
            dirty: true,
        }
    }

    pub fn handle_key(&mut self, kind: KeyKind, now: f64) {
        self.key_times.push_back(now);
        self.last_key = now;
        self.key_count = self.key_count.wrapping_add(1);
        self.dirty = true;

        self.squash.v += if self.mood == Mood::Fast { 0.9 } else { 2.0 };
        let dir = if self.key_count % 2 == 0 { 1.0 } else { -1.0 };
        self.tilt.v += dir * if self.mood == Mood::Fast { 0.5 } else { 1.6 };
        if self.squash.x > 0.1 {
            self.squash.x = 0.1;
        }

        match kind {
            KeyKind::Enter => {
                self.set_mood(Mood::Enter, false, now);
            }
            KeyKind::Backspace => {
                self.last_back = now;
                if self.mood == Mood::Enter {
                    self.set_mood(Mood::Back, false, now);
                } else if self.mood != Mood::Back {
                    let from_rest = self.mood == Mood::Rest;
                    self.set_mood(Mood::Back, from_rest, now);
                }
            }
            KeyKind::Other => match self.mood {
                Mood::Enter | Mood::Back => {
                    self.set_mood(Mood::Typing, false, now);
                }
                Mood::Rest => {
                    self.set_mood(Mood::Typing, true, now);
                }
                Mood::Typing | Mood::Fast => {}
            },
        }
    }

    pub fn set_mood(&mut self, next: Mood, pop: bool, now: f64) {
        let prev = self.mood;
        self.mood = next;
        self.frame = 0;
        self.frame_clock = now;
        self.dirty = true;
        if pop {
            if prev == Mood::Rest {
                self.lift.v += 240.0;
            }
            self.squash.v += 1.5;
        }
        if next == Mood::Fast {
            self.fast_since = now;
        }
    }

    pub fn pop(&mut self) {
        self.lift.v += 240.0;
        self.squash.v += 1.5;
        self.dirty = true;
    }

    pub fn announce_skin(&mut self, now: f64) {
        self.frame = 0;
        self.frame_clock = now;
        self.lift.v += 180.0;
        self.squash.v += 1.2;
        self.dirty = true;
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn frame_duration(&self, mood: Mood, timing: &FrameTimingConfig) -> f64 {
        if let Some(fps) = timing.fps[mood.index()] {
            if fps > 0.0 {
                return 1.0 / fps;
            }
        }
        match mood {
            Mood::Fast => (0.095 - (self.cps - 6.0) * 0.006).max(0.04),
            Mood::Rest => 1.0 / 15.0,
            Mood::Back => 0.05,
            Mood::Enter => 1.0 / 20.0,
            Mood::Typing => (0.06 - self.cps * 0.004).max(0.035),
        }
    }

    /// Advances state machine, frame index, and 3-axis springs.
    /// Returns `true` when the visual output should be re-rendered.
    pub fn tick(
        &mut self,
        now: f64,
        raw_dt: f32,
        rest_ms: u32,
        frame_counts: [usize; 5],
        timing: &FrameTimingConfig,
    ) -> bool {
        let dt = raw_dt.clamp(0.0, MAX_TICK_DT);

        while let Some(&front) = self.key_times.front() {
            if now - front > CPS_WINDOW_SEC {
                self.key_times.pop_front();
            } else {
                break;
            }
        }
        self.cps = self.key_times.len() as f64 / CPS_WINDOW_SEC;
        let rest_sec = rest_ms as f64 / 1000.0;

        let prev_frame = self.frame;
        let prev_mood = self.mood;

        if self.mood == Mood::Enter {
            let count = frame_counts[Mood::Enter.index()].max(1);
            let last_idx = count.saturating_sub(1);
            let elapsed = (now - self.frame_clock).max(0.0);
            let step = self.frame_duration(Mood::Enter, timing);
            let target = if last_idx == 0 {
                0
            } else {
                ((elapsed / step) as usize).min(last_idx)
            };
            self.frame = target;
            let total_duration = timing.enter_hold_sec.max(count as f64 * step + 0.35);
            if self.frame >= last_idx && elapsed >= total_duration {
                self.set_mood(Mood::Rest, false, now);
            }
        } else if now - self.last_key > rest_sec {
            if self.mood != Mood::Rest {
                self.set_mood(Mood::Rest, false, now);
            }
        } else if self.mood == Mood::Back && now - self.last_back > BACK_HOLD_SEC {
            self.set_mood(Mood::Rest, false, now);
        } else if self.mood == Mood::Typing && self.cps >= FAST_ENTER_CPS {
            self.set_mood(Mood::Fast, true, now);
        } else if self.mood == Mood::Fast
            && self.cps < FAST_EXIT_CPS
            && now - self.fast_since > FAST_MIN_HOLD_SEC
        {
            self.set_mood(Mood::Typing, false, now);
        }

        let current_count = frame_counts[self.mood.index()];
        if current_count > 1 && self.mood != Mood::Enter {
            let step = self.frame_duration(self.mood, timing);
            if step > 0.0 {
                while now - self.frame_clock >= step {
                    self.frame_clock += step;
                    self.frame = (self.frame + 1) % current_count;
                }
            }
        }

        let was_moving =
            !self.squash.is_settled() || !self.tilt.is_settled() || !self.lift.is_settled();

        self.squash.step(dt, 900.0, 26.0);
        self.tilt.step(dt, 700.0, 20.0);
        self.lift.step(dt, 500.0, 22.0);
        if self.lift.x < 0.0 {
            self.lift.x = 0.0;
            if self.lift.v < 0.0 {
                self.lift.v = 0.0;
            }
        }

        let is_moving =
            !self.squash.is_settled() || !self.tilt.is_settled() || !self.lift.is_settled();

        let should_draw = self.dirty
            || prev_frame != self.frame
            || prev_mood != self.mood
            || was_moving
            || is_moving
            || (self.mood == Mood::Rest && current_count > 1);

        self.dirty = false;
        should_draw
    }
}
