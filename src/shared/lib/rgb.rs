//! Colour pictures in memory: RGB, 3 bytes a pixel, row by row. Scales them, draws frames on them, and encodes them
//! as JPEG.

use jpeg_encoder::{ColorType, Encoder};

use super::picture::Rect;

#[derive(Debug, Clone)]
pub struct RgbPicture {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

impl RgbPicture {
    pub fn new(width: usize, height: usize, data: Vec<u8>) -> Self {
        debug_assert_eq!(data.len(), width * height * 3);
        Self { width, height, data }
    }

    /// The picture stretched to `width` × `height`, as planes of red, green, and blue from 0 to 1: the input of most
    /// detection models. Each output pixel is the bilinear mix of the four nearest.
    pub fn planes(&self, width: usize, height: usize) -> Vec<f32> {
        let mut out = vec![0f32; 3 * width * height];
        let plane = width * height;
        let scale_x = self.width as f32 / width as f32;
        let scale_y = self.height as f32 / height as f32;
        let (max_x, max_y) = (self.width - 1, self.height - 1);
        for y in 0..height {
            let source_y = ((y as f32 + 0.5) * scale_y - 0.5).max(0.0);
            let (y0, fy) = (source_y as usize, source_y.fract());
            let y1 = (y0 + 1).min(max_y);
            let y0 = y0.min(max_y);
            for x in 0..width {
                let source_x = ((x as f32 + 0.5) * scale_x - 0.5).max(0.0);
                let (x0, fx) = (source_x as usize, source_x.fract());
                let x1 = (x0 + 1).min(max_x);
                let x0 = x0.min(max_x);
                for channel in 0..3 {
                    let at = |px: usize, py: usize| f32::from(self.data[(py * self.width + px) * 3 + channel]);
                    let top = at(x0, y0) * (1.0 - fx) + at(x1, y0) * fx;
                    let bottom = at(x0, y1) * (1.0 - fx) + at(x1, y1) * fx;
                    out[channel * plane + y * width + x] = (top * (1.0 - fy) + bottom * fy) / 255.0;
                }
            }
        }
        out
    }

    /// Draws the outline of `rect`, `thickness` pixels wide, in `colour`.
    pub fn frame(&mut self, rect: &Rect, thickness: usize, colour: [u8; 3]) {
        let to_x = |fraction: f64| ((fraction.clamp(0.0, 1.0) * self.width as f64) as usize).min(self.width - 1);
        let to_y = |fraction: f64| ((fraction.clamp(0.0, 1.0) * self.height as f64) as usize).min(self.height - 1);
        let (left, top, right, bottom) = (to_x(rect[0]), to_y(rect[1]), to_x(rect[2]), to_y(rect[3]));
        for y in top..=bottom {
            for x in left..=right {
                let edge = x < left + thickness || x + thickness > right || y < top + thickness || y + thickness > bottom;
                if edge {
                    let index = (y * self.width + x) * 3;
                    self.data[index..index + 3].copy_from_slice(&colour);
                }
            }
        }
    }

    /// The picture as a JPEG of `quality` from 1 to 100.
    pub fn jpeg(&self, quality: u8) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        let (width, height) = (u16::try_from(self.width), u16::try_from(self.height));
        let (Ok(width), Ok(height)) = (width, height) else {
            return Err(format!("a JPEG can't hold {} × {} pixels", self.width, self.height));
        };
        Encoder::new(&mut out, quality).encode(&self.data, width, height, ColorType::Rgb).map_err(|error| error.to_string())?;
        Ok(out)
    }
}
