//! The loudness of 8 kHz A-law audio (G.711, PCMA): decoding, the RMS level in dBFS, the background it rises
//! over, and percentiles.

/// The level of silence: digital zero has no logarithm.
pub const SILENCE_DB: f64 = -100.0;

/// One A-law byte as a 16-bit sample (ITU-T G.711).
pub fn alaw_to_linear(byte: u8) -> i16 {
    let byte = byte ^ 0x55;
    let mut value = i32::from(byte & 0x0f) << 4;
    let segment = i32::from((byte & 0x70) >> 4);
    match segment {
        0 => value += 8,
        1 => value += 0x108,
        _ => {
            value += 0x108;
            value <<= segment - 1;
        }
    }
    let value = value as i16;
    if byte & 0x80 != 0 { value } else { -value }
}

/// The RMS level of A-law samples in dBFS: 0 is the loudest, [SILENCE_DB] the floor.
pub fn level_db(samples: &[u8]) -> f64 {
    if samples.is_empty() {
        return SILENCE_DB;
    }
    let sum: f64 = samples.iter().map(|&byte| f64::from(alaw_to_linear(byte)).powi(2)).sum();
    let rms = (sum / samples.len() as f64).sqrt();
    if rms <= 0.0 { SILENCE_DB } else { (20.0 * (rms / 32768.0).log10()).max(SILENCE_DB) }
}

/// The background level: it follows a quieter level within a second or two, a louder one only over about 20 s,
/// so a short noise barely moves it and a fridge that starts humming becomes the new background.
#[derive(Debug, Clone, Default)]
pub struct BackgroundLevel {
    level: Option<f64>,
    windows: u32,
}

impl BackgroundLevel {
    /// Windows of 100 ms before the background settles: 3 s.
    const WARM_UP: u32 = 30;

    /// How far `level` rises over the background, in dB, then learns it. None while the background settles.
    pub fn excess(&mut self, level: f64) -> Option<f64> {
        let background = *self.level.get_or_insert(level);
        let rate = if level < background { 0.05 } else { 0.005 };
        self.level = Some(background + (level - background) * rate);
        self.windows = self.windows.saturating_add(1);
        (self.windows > Self::WARM_UP).then_some(level - background)
    }

    pub fn level(&self) -> Option<f64> {
        self.level
    }
}

/// The value below which `share` (0 to 1) of the sorted values lie, by the nearest rank.
pub fn percentile(sorted: &[f64], share: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let rank = (share * sorted.len() as f64).ceil() as usize;
    Some(sorted[rank.clamp(1, sorted.len()) - 1])
}
