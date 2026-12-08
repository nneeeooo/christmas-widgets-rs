#![cfg_attr(windows, windows_subsystem = "windows")]

use widget_core::RgbaImage;

#[cfg(windows)]
mod win;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(windows)]
pub const REG_KEY: &str = "Software\\Cursor Snowflakes";
pub const APP_NAME: &str = "Cursor Snowflakes";
pub const ABOUT_URL: &str = "https://andriilytvyn.pp.ua";

pub struct Flake {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    alpha: f32,
    sprite_idx: usize,
}

pub struct SnowScene {
    pub snow_sprites: [RgbaImage; 5],
    pub digits: [RgbaImage; 10],
    pub img_day: RgbaImage,
    pub img_days: RgbaImage,
    pub flakes: Vec<Flake>,
    pub rng_state: u32,
}

impl SnowScene {
    pub fn load() -> Self {
        let snow_sprites = [
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_01_3x3.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_02_1x1.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_03_3x3.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_04_7x7.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_05_7x7.png"
            )),
        ];
        let digits = [
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_15_17x20.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_06_11x20.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_07_19x20.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_08_18x20.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_09_18x20.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_10_17x20.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_11_17x20.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_12_16x20.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_13_18x20.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/snowflakes/sprite_14_18x20.png"
            )),
        ];
        let img_day = RgbaImage::from_png_bytes(include_bytes!(
            "../../../assets/snowflakes/sprite_16_41x20.png"
        ));
        let img_days = RgbaImage::from_png_bytes(include_bytes!(
            "../../../assets/snowflakes/sprite_17_53x20.png"
        ));

        Self {
            snow_sprites,
            digits,
            img_day,
            img_days,
            flakes: Vec::with_capacity(140),
            rng_state: 0x1234_5678,
        }
    }

    fn next_rand(&mut self) -> u32 {
        self.rng_state = self.rng_state.wrapping_mul(1664525).wrapping_add(1013904223);
        self.rng_state
    }

    fn rand_f32(&mut self) -> f32 {
        (self.next_rand() >> 8) as f32 / 16_777_216.0
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        canvas: &mut RgbaImage,
        cx: f32,
        cy: f32,
        moved: bool,
        show_snow: bool,
        show_countdown: bool,
        countdown_mode: u32,
        ymd: (i32, i32, i32),
        cd_right: i32,
        cd_y: i32,
    ) {
        canvas.clear();

        if show_snow {
            let spawn_count = if moved { 2 } else { 0 };
            for _ in 0..spawn_count {
                if self.flakes.len() < 140 {
                    let ox = (self.rand_f32() - 0.5) * 18.0;
                    let oy = (self.rand_f32() - 0.5) * 12.0;
                    let vx = (self.rand_f32() - 0.5) * 1.4;
                    let vy = 1.1 + self.rand_f32() * 1.8;
                    let sprite_idx = (self.next_rand() as usize) % self.snow_sprites.len();
                    self.flakes.push(Flake {
                        x: cx + ox,
                        y: cy + oy,
                        vx,
                        vy,
                        alpha: 255.0,
                        sprite_idx,
                    });
                }
            }

            let max_y = canvas.height as f32;
            let mut i = 0;
            while i < self.flakes.len() {
                let f = &mut self.flakes[i];
                f.x += f.vx;
                f.y += f.vy;
                f.alpha -= 4.2;
                if f.alpha <= 1.0 || f.y >= max_y {
                    self.flakes.swap_remove(i);
                } else {
                    let spr = &self.snow_sprites[f.sprite_idx];
                    canvas.blit_over(spr, f.x as i32, f.y as i32, f.alpha as u8);
                    i += 1;
                }
            }
        } else {
            self.flakes.clear();
        }

        if show_countdown {
            let (y, m, d) = ymd;
            let (tm, td) = match countdown_mode {
                0 => (12, 25),
                1 => (1, 1),
                _ => (1, 7),
            };
            let today = days_from_civil(y, m, d);
            let mut tgt = days_from_civil(y, tm, td);
            if tgt < today {
                tgt = days_from_civil(y + 1, tm, td);
            }
            let days = (tgt - today) as u32;
            let s = days.to_string();
            let suffix = if days == 1 {
                &self.img_day
            } else {
                &self.img_days
            };
            let mut total_w = suffix.width as i32 + 4;
            for b in s.bytes() {
                total_w += self.digits[(b - b'0') as usize].width as i32;
            }
            let mut x = cd_right - total_w;
            for b in s.bytes() {
                let spr = &self.digits[(b - b'0') as usize];
                canvas.blit_over(spr, x, cd_y, 255);
                x += spr.width as i32;
            }
            canvas.blit_over(suffix, x + 4, cd_y, 255);
        }
    }
}

pub fn days_from_civil(y: i32, m: i32, d: i32) -> i32 {
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn main() {
    #[cfg(windows)]
    win::run();
    #[cfg(target_os = "macos")]
    macos::run();
}
