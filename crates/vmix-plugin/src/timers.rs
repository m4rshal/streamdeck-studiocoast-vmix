use std::time::{Duration, Instant};

use crate::contracts::ActionParams;

pub const MAX_SECONDS: u32 = 359_999;

#[derive(Clone, Debug)]
pub struct Countdown {
    pub preset: u32,
    configured: u32,
    remaining: Duration,
    deadline: Option<Instant>,
    started: bool,
}

impl Countdown {
    pub fn new(p: &ActionParams) -> Self {
        let preset = p.countdown_duration.clamp(1, MAX_SECONDS);
        Self { preset, configured: preset, remaining: Duration::from_secs(preset.into()), deadline: None, started: false }
    }

    pub fn sync(&mut self, p: &ActionParams) {
        let preset = p.countdown_duration.clamp(1, MAX_SECONDS);
        if self.configured != preset { *self = Self::new(p); }
    }

    pub fn remaining(&self, now: Instant) -> Duration {
        self.deadline.map(|d| d.saturating_duration_since(now)).unwrap_or(self.remaining)
    }

    pub fn status(&self, now: Instant) -> &'static str {
        if self.remaining(now).is_zero() { "DONE" }
        else if self.deadline.is_some() { "RUNNING" }
        else if self.started { "PAUSED" } else { "READY" }
    }

    pub fn toggle(&mut self, now: Instant) {
        let left = self.remaining(now);
        if left.is_zero() { self.reset(false); return; }
        if self.deadline.is_some() { self.remaining = left; self.deadline = None; }
        else { self.deadline = Some(now + left); self.started = true; }
    }

    pub fn reset(&mut self, default: bool) {
        if default { self.preset = self.configured; }
        self.remaining = Duration::from_secs(self.preset.into());
        self.deadline = None;
        self.started = false;
    }

    pub fn adjust(&mut self, p: &ActionParams, ticks: i32, pressed: bool, now: Instant) {
        let running = self.status(now) == "RUNNING";
        if running && !p.countdown_adjust_running { return; }
        if ticks == 0 { return; }
        let step = if pressed { p.countdown_fine_step } else { p.countdown_step }.clamp(1, MAX_SECONDS);
        let delta = i64::from(ticks) * i64::from(step) * 1000;
        let min = if self.started { 0 } else { 1000 };
        let left = (self.remaining(now).as_millis() as i64 + delta).clamp(min, i64::from(MAX_SECONDS)*1000);
        self.remaining = Duration::from_millis(left as u64);
        self.deadline = if running { Some(now + self.remaining) } else { None };
        if !self.started { self.preset = (left as u64).div_ceil(1000) as u32; }
    }
}

pub fn clock(ms: u64) -> String {
    let seconds = ms / 1000;
    if seconds >= 3600 { format!("{:02}:{:02}:{:02}", seconds/3600, seconds/60%60, seconds%60) }
    else { format!("{:02}:{:02}", seconds/60, seconds%60) }
}

pub fn seek(position: u64, duration: u64, ticks: i32, step: u32) -> u64 {
    (i128::from(position) + i128::from(ticks) * i128::from(step.clamp(1, 3600)) * 1000).clamp(0, i128::from(duration)) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_uses_deadline_and_pauses() {
        let p = ActionParams::default();
        let t = Instant::now();
        let mut c = Countdown::new(&p);
        c.toggle(t);
        assert_eq!(c.remaining(t + Duration::from_secs(11)).as_secs(), 289);
        c.toggle(t + Duration::from_secs(11));
        assert_eq!(c.remaining(t + Duration::from_secs(30)).as_secs(), 289);
        c.toggle(t + Duration::from_secs(30));
        assert_eq!(c.status(t + Duration::from_secs(319)), "DONE");
        c.reset(false);
        assert_eq!(c.status(t), "READY");
    }

    #[test]
    fn fine_rotation_and_seek_bounds() {
        let p = ActionParams::default();
        let t = Instant::now();
        let mut c = Countdown::new(&p);
        c.adjust(&p, 2, true, t);
        assert_eq!(c.preset, 310);
        c.reset(true);
        assert_eq!(c.preset, 300);
        c.adjust(&p, -100, false, t);
        assert_eq!(c.preset, 1);
        assert_eq!(seek(1000, 60000, -4, 5), 0);
        assert_eq!(seek(59000, 60000, 4, 5), 60000);
    }

    #[test]
    fn running_adjustment_can_be_disabled() {
        let p = ActionParams { countdown_adjust_running: false, ..ActionParams::default() };
        let now = Instant::now();
        let mut c = Countdown::new(&p);
        c.toggle(now);
        c.adjust(&p, 1, false, now + Duration::from_secs(5));
        assert_eq!(c.remaining(now + Duration::from_secs(5)).as_secs(), 295);
    }

    #[test]
    fn defaults_deserialize_legacy_params() {
        let p: ActionParams = serde_json::from_str("{}").unwrap();
        assert_eq!(p.countdown_duration, 300);
        assert_eq!(p.media_seek_step, 5);
        assert!(!p.media_start_position);
    }
}
