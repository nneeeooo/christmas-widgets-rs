#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::*;

#[cfg(target_os = "macos")]
pub mod macos;

#[derive(Clone)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    /// Straight RGBA bytes (width * height * 4)
    pub data: Vec<u8>,
}

impl RgbaImage {
    pub fn from_png_bytes(bytes: &[u8]) -> Self {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().expect("valid PNG header");
        let mut buf = vec![0; reader.output_buffer_size().expect("known output size")];
        let info = reader.next_frame(&mut buf).expect("valid PNG frame");
        let raw = &buf[..info.buffer_size()];
        let data = match info.color_type {
            png::ColorType::Rgba => raw.to_vec(),
            png::ColorType::Rgb => {
                let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
                for rgb in raw.chunks_exact(3) {
                    out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
                }
                out
            }
            png::ColorType::GrayscaleAlpha => {
                let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
                for ga in raw.chunks_exact(2) {
                    out.extend_from_slice(&[ga[0], ga[0], ga[0], ga[1]]);
                }
                out
            }
            png::ColorType::Grayscale => {
                let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
                for &g in raw {
                    out.extend_from_slice(&[g, g, g, 255]);
                }
                out
            }
            png::ColorType::Indexed => unreachable!("EXPAND handles indexed PNGs"),
        };
        Self {
            width: info.width,
            height: info.height,
            data,
        }
    }

    pub fn new_transparent(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            data: vec![0; (width * height * 4) as usize],
        }
    }

    pub fn clear(&mut self) {
        self.data.fill(0);
    }

    /// Alpha-composite `src` onto `self` at `(dst_x, dst_y)` with optional extra opacity `0..=255`.
    pub fn blit_over(&mut self, src: &RgbaImage, dst_x: i32, dst_y: i32, opacity: u8) {
        if opacity == 0 {
            return;
        }
        let dw = self.width as i32;
        let dh = self.height as i32;
        let sw = src.width as i32;
        let sh = src.height as i32;

        let x0 = dst_x.max(0);
        let y0 = dst_y.max(0);
        let x1 = (dst_x + sw).min(dw);
        let y1 = (dst_y + sh).min(dh);
        if x0 >= x1 || y0 >= y1 {
            return;
        }

        for y in y0..y1 {
            let sy = (y - dst_y) as usize;
            let dy = y as usize;
            for x in x0..x1 {
                let sx = (x - dst_x) as usize;
                let si = (sy * src.width as usize + sx) * 4;
                let sa = (src.data[si + 3] as u32 * opacity as u32) / 255;
                if sa == 0 {
                    continue;
                }
                let di = (dy * self.width as usize + x as usize) * 4;
                let inv = 255 - sa;
                for c in 0..3 {
                    let s_c = src.data[si + c] as u32;
                    let d_c = self.data[di + c] as u32;
                    self.data[di + c] = ((s_c * sa + d_c * inv) / 255) as u8;
                }
                let da = self.data[di + 3] as u32;
                self.data[di + 3] = (sa + (da * inv) / 255).min(255) as u8;
            }
        }
    }
}
