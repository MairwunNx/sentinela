//! Compares small grey frames with a learned background: which share of the picture changed, in each area, after
//! the frame's overall brightness is matched to the background's. Single pixels that flicker don't count: only
//! blocks of 8 × 8 pixels where most pixels changed.

/// A part of the picture: left, top, right, and bottom, in fractions of its width and height from 0 to 1.
pub type Rect = [f64; 4];

const BLOCK: usize = 8;
const IGNORED: u16 = u16::MAX;

/// Which pixels count, and the area each belongs to.
pub struct Layout {
    width: usize,
    height: usize,
    /// For each pixel: the index of its area, or [IGNORED] under a mask.
    area_of: Vec<u16>,
    area_pixels: Vec<u32>,
    watched: u32,
}

impl Layout {
    /// `areas` in order, each one or more rectangles: a pixel in several takes the first. The pixels outside every
    /// area and every mask form one more area, the last.
    pub fn new(width: usize, height: usize, mask: &[Rect], areas: &[Vec<Rect>]) -> Self {
        let rest = areas.len() as u16;
        let mut area_of = vec![IGNORED; width * height];
        let mut area_pixels = vec![0; areas.len() + 1];
        let mut watched = 0;
        for y in 0..height {
            for x in 0..width {
                let point = ((x as f64 + 0.5) / width as f64, (y as f64 + 0.5) / height as f64);
                if mask.iter().any(|rect| covers(rect, point)) {
                    continue;
                }
                let area = areas.iter().position(|rects| rects.iter().any(|rect| covers(rect, point))).map_or(rest, |index| index as u16);
                area_of[y * width + x] = area;
                area_pixels[area as usize] += 1;
                watched += 1;
            }
        }
        Self { width, height, area_of, area_pixels, watched }
    }

    /// The number of areas, the rest of the picture included.
    pub fn areas(&self) -> usize {
        self.area_pixels.len()
    }

    /// Pixels in an area, after the mask.
    pub fn pixels_in(&self, area: usize) -> u32 {
        self.area_pixels[area]
    }
}

fn covers(rect: &Rect, (x, y): (f64, f64)) -> bool {
    x >= rect[0] && x < rect[2] && y >= rect[1] && y < rect[3]
}

/// What changed in a frame against the background.
pub struct Difference {
    /// How far the frame's mean brightness moved from the background's, as a share of the background's: 0.1 is 10 %
    /// brighter, -0.1 10 % darker.
    pub brightness: f64,
    /// The share of the watched picture whose pixels changed, from 0 to 1, before the blocks' filter.
    pub changed: f64,
    /// For each area, the share of its pixels in blocks that changed, from 0 to 1.
    pub areas: Vec<f64>,
    /// Each pixel that changed, for [Background::learn].
    pub mask: Vec<bool>,
}

/// The picture as the detector expects it: each pixel's slow average.
pub struct Background {
    mean: Vec<f32>,
}

impl Background {
    pub fn new(frame: &[u8]) -> Self {
        Self { mean: frame.iter().map(|&pixel| f32::from(pixel)).collect() }
    }

    /// Takes the frame as the whole background at once.
    pub fn reset(&mut self, frame: &[u8]) {
        for (mean, &pixel) in self.mean.iter_mut().zip(frame) {
            *mean = f32::from(pixel);
        }
    }

    /// Compares the frame, its brightness and contrast matched to the background's, pixel by pixel: a pixel changed
    /// when it differs by `threshold` or more of 255. The match is the straight line that maps the frame's pixels
    /// onto the background's best, by least squares, so a camera's exposure or a dimmer light moves no pixel.
    pub fn compare(&self, frame: &[u8], layout: &Layout, threshold: u8) -> Difference {
        let (mut sum_f, mut sum_b, mut sum_ff, mut sum_fb) = (0f64, 0f64, 0f64, 0f64);
        for (index, &area) in layout.area_of.iter().enumerate() {
            if area != IGNORED {
                let (f, b) = (f64::from(frame[index]), f64::from(self.mean[index]));
                sum_f += f;
                sum_b += b;
                sum_ff += f * f;
                sum_fb += f * b;
            }
        }
        let count = f64::from(layout.watched.max(1));
        let (mean_f, mean_b) = (sum_f / count, sum_b / count);
        let variance = sum_ff / count - mean_f * mean_f;
        let gain = if variance > 1.0 { ((sum_fb / count - mean_f * mean_b) / variance).clamp(0.25, 4.0) } else { 1.0 };
        let offset = mean_b - gain * mean_f;
        let (gain, offset) = (gain as f32, offset as f32);
        let brightness = if mean_b > 1.0 { (mean_f - mean_b) / mean_b } else { 0.0 };
        let threshold = f32::from(threshold);
        let mut mask = vec![false; frame.len()];
        let mut changed = 0u32;
        for (index, &area) in layout.area_of.iter().enumerate() {
            if area != IGNORED && (f32::from(frame[index]) * gain + offset - self.mean[index]).abs() >= threshold {
                mask[index] = true;
                changed += 1;
            }
        }
        let mut in_blocks = vec![0u32; layout.areas()];
        for block_y in (0..layout.height).step_by(BLOCK) {
            for block_x in (0..layout.width).step_by(BLOCK) {
                let (mut watched, mut moved) = (0, 0);
                for y in block_y..(block_y + BLOCK).min(layout.height) {
                    for x in block_x..(block_x + BLOCK).min(layout.width) {
                        let index = y * layout.width + x;
                        if layout.area_of[index] != IGNORED {
                            watched += 1;
                            moved += u32::from(mask[index]);
                        }
                    }
                }
                if watched == 0 || moved * 2 < watched {
                    continue;
                }
                for y in block_y..(block_y + BLOCK).min(layout.height) {
                    for x in block_x..(block_x + BLOCK).min(layout.width) {
                        let area = layout.area_of[y * layout.width + x];
                        if area != IGNORED {
                            in_blocks[area as usize] += 1;
                        }
                    }
                }
            }
        }
        let areas = in_blocks
            .iter()
            .zip(&layout.area_pixels)
            .map(|(&moved, &pixels)| if pixels == 0 { 0.0 } else { f64::from(moved) / f64::from(pixels) })
            .collect();
        let changed = if layout.watched == 0 { 0.0 } else { f64::from(changed) / f64::from(layout.watched) };
        Difference { brightness, changed, areas, mask }
    }

    /// Moves each pixel's average toward the frame: by `rate` where nothing changed, by the slower
    /// `rate_changed` where something did, so a thing that stops still stays visible for a while.
    pub fn learn(&mut self, frame: &[u8], changed: &[bool], rate: f32, rate_changed: f32) {
        for ((mean, &pixel), &moved) in self.mean.iter_mut().zip(frame).zip(changed) {
            let rate = if moved { rate_changed } else { rate };
            *mean += (f32::from(pixel) - *mean) * rate;
        }
    }
}
