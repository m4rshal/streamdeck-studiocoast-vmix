//! Audio Control preparation: pure signal processing, independent of SDK rendering.
pub const FLOOR_DB: f32 = -60.0;
pub const METER_REFRESH_MS: u64 = 100;
pub const LIVE_REFRESH_MS: u64 = 200;
pub const PEAK_HOLD_MS: u64 = 2000;
pub const CLIP_HOLD_MS: u64 = 3000;
pub const RELEASE_DB_PER_SEC: f32 = 25.0;
pub const FADER_TIMEOUT_MS: u64 = 1500;

pub fn monotonic_ms() -> u64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

pub fn amplitude_db(amplitude: f32) -> f32 {
    if amplitude.is_finite() && amplitude > 0.0 {
        20.0 * amplitude.log10()
    } else { f32::NEG_INFINITY }
}

/// Map linear volume amplitude to the existing vMix UI fader percentage.
pub fn adjusted_fader_percent(amplitude: f32, ticks: i32, step_db: f32) -> f32 {
    let db = amplitude_db(amplitude).max(-80.0);
    let next = (db + ticks as f32 * step_db).clamp(-80.0, 0.0);
    if ticks == 0 { return amplitude.clamp(0.0, 1.0).powf(0.25) * 100.0; }
    10.0_f32.powf(next / 80.0) * 100.0
}

pub const BANDS: [(f32, f32, &str); 5] = [
    (-60.0, -36.0, "#164d32"),
    (-36.0, -12.0, "#2cba63"),
    (-12.0, -6.0, "#e5c849"),
    (-6.0, -1.0, "#ed8a32"),
    (-1.0, 0.0, "#e34242"),
];

#[derive(Clone, Debug)]
pub struct Meter {
    pub level: [f32; 2],
    pub peak: [f32; 2],
    pub live: f32,
    pub clip_until_ms: u64,
    peak_until_ms: [u64; 2],
    last_ms: Option<u64>,
    live_at_ms: Option<u64>,
}
impl Default for Meter {
    fn default() -> Self {
        Self { level: [FLOOR_DB; 2], peak: [FLOOR_DB; 2], live: f32::NEG_INFINITY,
            clip_until_ms: 0, peak_until_ms: [0; 2], last_ms: None, live_at_ms: None }
    }
}
impl Meter {
    /// now_ms is a monotonic timestamp. Call only for valid samples.
    pub fn update(&mut self, amplitude: [f32; 2], now_ms: u64) {
        let elapsed = self.last_ms.map_or(0.0, |last| now_ms.saturating_sub(last) as f32 / 1000.0);
        self.last_ms = Some(now_ms);
        let raw = amplitude.map(amplitude_db);
        if self.live_at_ms.map_or(true, |last| now_ms.saturating_sub(last) >= LIVE_REFRESH_MS) {
            self.live = raw[0].max(raw[1]);
            self.live_at_ms = Some(now_ms);
        }
        if raw.iter().any(|v| *v >= 0.0) {
            self.clip_until_ms = now_ms.saturating_add(CLIP_HOLD_MS);
        }
        for i in 0..2 {
            let target = raw[i].clamp(FLOOR_DB, 0.0);
            self.level[i] = target.max(self.level[i] - RELEASE_DB_PER_SEC * elapsed);
            if target >= self.peak[i] {
                self.peak[i] = target;
                self.peak_until_ms[i] = now_ms.saturating_add(PEAK_HOLD_MS);
            } else if now_ms >= self.peak_until_ms[i] {
                self.peak[i] = self.level[i];
            }
        }
    }
    pub fn clipping(&self, now_ms: u64) -> bool { now_ms < self.clip_until_ms }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn db_and_fader_conversion() {
        assert!((amplitude_db(0.1) + 20.0).abs() < 0.001);
        assert_eq!(amplitude_db(0.0), f32::NEG_INFINITY);
        assert!((adjusted_fader_percent(1.0, -1, 1.0) - 97.1628).abs() < 0.01);
    }
    #[test]
    fn stereo_attack_release_peak_clip_and_live_cadence() {
        let mut meter = Meter::default();
        meter.update([1.0, 0.1], 0);
        assert_eq!(meter.level, [0.0, -20.0]);
        assert!(meter.clipping(0));
        meter.update([0.0, 0.0], 100);
        assert_eq!(meter.level, [-2.5, -22.5]);
        assert_eq!(meter.peak[0], 0.0);
        assert_eq!(meter.live, 0.0);
        meter.update([0.0, 0.0], 200);
        assert_eq!(meter.live, f32::NEG_INFINITY);
        meter.update([0.0, 0.0], 2000);
        assert!(meter.peak[0] < 0.0);
        assert!(!meter.clipping(3000));
    }
}
