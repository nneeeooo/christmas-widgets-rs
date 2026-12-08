#![cfg_attr(windows, windows_subsystem = "windows")]

use widget_core::RgbaImage;

#[cfg(windows)]
mod win;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(windows)]
pub const REG_KEY: &str = "Software\\Green Christmas Tree";
pub const APP_NAME: &str = "Green Christmas Tree";
pub const ABOUT_URL: &str = "https://andriilytvyn.pp.ua";

pub struct StarParticle {
    x: f32,
    y: f32,
    vx: f32,
    frame: usize,
}

pub struct TreeScene {
    pub tree: RgbaImage,
    pub garland: [RgbaImage; 8],
    pub stars: [RgbaImage; 6],
    pub particles: Vec<StarParticle>,
    pub rng_state: u32,
    pub tick: usize,
}

impl TreeScene {
    pub fn load() -> Self {
        let tree = RgbaImage::from_png_bytes(include_bytes!(
            "../../../assets/tree/sprite_07_200x310.png"
        ));
        let garland = [
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/tree/sprite_08_200x310.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/tree/sprite_09_200x310.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/tree/sprite_10_200x310.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/tree/sprite_11_200x310.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/tree/sprite_12_200x310.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/tree/sprite_13_200x310.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/tree/sprite_14_200x310.png"
            )),
            RgbaImage::from_png_bytes(include_bytes!(
                "../../../assets/tree/sprite_15_200x310.png"
            )),
        ];
        let stars = [
            RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_01_19x20.png")),
            RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_02_19x20.png")),
            RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_03_19x20.png")),
            RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_04_19x20.png")),
            RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_05_19x20.png")),
            RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_06_19x20.png")),
        ];

        let mut rng_state = 0x1357_9bdfu32;
        let mut next_r = |max: u32| -> u32 {
            rng_state = rng_state.wrapping_mul(1664525).wrapping_add(1013904223);
            (rng_state >> 8) % max
        };
        let particles = (0..150)
            .map(|_| StarParticle {
                x: next_r(180) as f32,
                y: next_r(280) as f32,
                vx: (next_r(50) as f32 / 25.0) - 1.0,
                frame: next_r(12) as usize,
            })
            .collect();

        Self {
            tree,
            garland,
            stars,
            particles,
            rng_state,
            tick: 0,
        }
    }

    fn next_rand(&mut self) -> u32 {
        self.rng_state = self.rng_state.wrapping_mul(1664525).wrapping_add(1013904223);
        self.rng_state
    }

    fn rand_range(&mut self, max: u32) -> u32 {
        (self.next_rand() >> 8) % max
    }

    pub fn step(&mut self, canvas: &mut RgbaImage, show_stars: bool, show_garland: bool) {
        self.tick = self.tick.wrapping_add(1);
        canvas.clear();
        canvas.blit_over(&self.tree, 0, 0, 255);

        if show_garland {
            let g_idx = (self.tick / 5) % self.garland.len();
            canvas.blit_over(&self.garland[g_idx], 0, 0, 255);
        }

        if show_stars {
            for i in 0..self.particles.len() {
                if self.particles[i].frame > 10 {
                    self.particles[i].frame = 0;
                }
                if self.particles[i].y >= 290.0 {
                    self.particles[i].x = self.rand_range(180) as f32;
                    self.particles[i].y = self.rand_range(20) as f32;
                    self.particles[i].frame = 0;
                    self.particles[i].vx = (self.rand_range(50) as f32 / 25.0) - 1.0;
                }
                let u = self.particles[i].frame + 1;
                let sprite_idx = (if u > 6 { 13 - u } else { u }).saturating_sub(1).min(5);
                let px = self.particles[i].x as i32;
                let py = self.particles[i].y as i32;
                canvas.blit_over(&self.stars[sprite_idx], px, py, 255);

                self.particles[i].frame += 1;
                self.particles[i].y += 1.2;
                self.particles[i].x += self.particles[i].vx;
            }
        }
    }
}

fn main() {
    #[cfg(windows)]
    win::run();
    #[cfg(target_os = "macos")]
    macos::run();
}
