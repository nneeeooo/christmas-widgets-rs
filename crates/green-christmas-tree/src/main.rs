#![windows_subsystem = "windows"]

use std::ptr::{null, null_mut};

use widget_core::{
    LayeredSurface, PopupMenu, RgbaImage, WM_TRAY, add_tray_icon, enable_dpi_awareness, open_url,
    reg, remove_tray_icon, to_wide,
};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, GWLP_USERDATA, HWND_NOTOPMOST,
    HWND_TOPMOST, IDC_ARROW, KillTimer, LoadCursorW, LoadIconW, MSG, PostQuitMessage,
    RegisterClassW,
    SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, SW_SHOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow, TPM_RIGHTBUTTON,
    TrackPopupMenu, TranslateMessage, WM_COMMAND, WM_DESTROY, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

const REG_KEY: &str = "Software\\Green Christmas Tree";
const APP_NAME: &str = "Green Christmas Tree";
const ABOUT_URL: &str = "https://andriilytvyn.pp.ua";

const ID_ABOUT: usize = 1001;
const ID_STARS: usize = 1002;
const ID_GARLAND: usize = 1003;
const ID_ONTOP: usize = 1004;
const ID_STARTUP: usize = 1005;
const ID_EXIT: usize = 1006;
const ID_TRANS_BASE: usize = 1100; // 1100..=1109 (0%..90%)

struct StarParticle {
    x: f32,
    y: f32,
    vx: f32,
    frame: usize,
}

struct AppState {
    hwnd: HWND,
    surface: LayeredSurface,
    canvas: RgbaImage,
    tree: RgbaImage,
    garland: [RgbaImage; 8],
    stars: [RgbaImage; 6],
    particles: Vec<StarParticle>,
    rng_state: u32,
    tick: usize,
    show_stars: bool,
    show_garland: bool,
    trans_idx: u32, // 0..=9 -> 0%..90%
    on_top: bool,
    startup: bool,
    dragging: bool,
    drag_offset: POINT,
}

impl AppState {
    fn next_rand(&mut self) -> u32 {
        self.rng_state = self.rng_state.wrapping_mul(1664525).wrapping_add(1013904223);
        self.rng_state
    }

    fn rand_range(&mut self, max: u32) -> u32 {
        (self.next_rand() >> 8) % max
    }

    fn master_alpha(&self) -> u8 {
        let pct = (100 - (self.trans_idx.min(9) * 10)) as u32;
        ((pct * 255) / 100) as u8
    }

    fn render(&mut self, pos: Option<(i32, i32)>) {
        self.canvas.clear();
        self.canvas.blit_over(&self.tree, 0, 0, 255);

        if self.show_garland {
            let g_idx = (self.tick / 5) % self.garland.len();
            self.canvas.blit_over(&self.garland[g_idx], 0, 0, 255);
        }

        if self.show_stars {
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
                self.canvas.blit_over(&self.stars[sprite_idx], px, py, 255);

                self.particles[i].frame += 1;
                self.particles[i].y += 1.2;
                self.particles[i].x += self.particles[i].vx;
            }
        }

        self.surface.present(self.hwnd, &self.canvas, pos, self.master_alpha());
    }

    fn save_settings(&self) {
        reg::write_dword(REG_KEY, "Stars", self.show_stars as u32);
        reg::write_dword(REG_KEY, "Garland", self.show_garland as u32);
        reg::write_dword(REG_KEY, "TrVal", self.trans_idx);
        reg::write_dword(REG_KEY, "OnTop", self.on_top as u32);
        reg::write_dword(REG_KEY, "StartUp", self.startup as u32);
        reg::set_startup(APP_NAME, self.startup);

        let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        unsafe {
            if GetWindowRect(self.hwnd, &mut rc) != 0 {
                reg::write_dword(REG_KEY, "Left", rc.left as u32);
                reg::write_dword(REG_KEY, "Top", rc.top as u32);
            }
        }
    }

    fn apply_topmost(&self) {
        let insert_after = if self.on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
        unsafe {
            SetWindowPos(self.hwnd, insert_after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }

    fn show_context_menu(&self) {
        let menu = PopupMenu::new();
        menu.add_item(ID_ABOUT, "About...");
        menu.add_separator();

        let opts = PopupMenu::new();
        opts.add_item(ID_STARS, "Stars");
        opts.add_item(ID_GARLAND, "Garland");
        opts.set_checked(ID_STARS as u32, self.show_stars);
        opts.set_checked(ID_GARLAND as u32, self.show_garland);

        let trans = PopupMenu::new();
        for i in 0..10 {
            trans.add_item(ID_TRANS_BASE + i, &format!("{}%", i * 10));
        }
        trans.set_radio(
            ID_TRANS_BASE as u32,
            (ID_TRANS_BASE + 9) as u32,
            (ID_TRANS_BASE + self.trans_idx as usize) as u32,
        );
        opts.add_submenu("Transparent", trans);

        opts.add_item(ID_ONTOP, "Always OnTop");
        opts.add_item(ID_STARTUP, "Start when I start Windows");
        opts.set_checked(ID_ONTOP as u32, self.on_top);
        opts.set_checked(ID_STARTUP as u32, self.startup);

        menu.add_submenu("Options", opts);
        menu.add_separator();
        menu.add_item(ID_EXIT, "Exit");

        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            GetCursorPos(&mut pt);
            SetForegroundWindow(self.hwnd);
            TrackPopupMenu(menu.0, TPM_RIGHTBUTTON, pt.x, pt.y, 0, self.hwnd, null());
        }
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if !ptr.is_null() {
        let state = &mut *ptr;
        match msg {
            WM_TIMER => {
                state.tick = state.tick.wrapping_add(1);
                state.render(None);
                return 0;
            }
            WM_LBUTTONDOWN => {
                let mut cur = POINT { x: 0, y: 0 };
                let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                GetCursorPos(&mut cur);
                GetWindowRect(hwnd, &mut rc);
                state.dragging = true;
                state.drag_offset = POINT {
                    x: cur.x - rc.left,
                    y: cur.y - rc.top,
                };
                SetCapture(hwnd);
                return 0;
            }
            WM_MOUSEMOVE => {
                if state.dragging {
                    let mut cur = POINT { x: 0, y: 0 };
                    GetCursorPos(&mut cur);
                    SetWindowPos(
                        hwnd,
                        null_mut(),
                        cur.x - state.drag_offset.x,
                        cur.y - state.drag_offset.y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
                return 0;
            }
            WM_LBUTTONUP => {
                if state.dragging {
                    state.dragging = false;
                    ReleaseCapture();
                    state.save_settings();
                }
                return 0;
            }
            WM_RBUTTONUP => {
                state.show_context_menu();
                return 0;
            }
            WM_TRAY => {
                let msg_id = lparam as u32;
                if msg_id == WM_RBUTTONUP || msg_id == WM_LBUTTONUP {
                    state.show_context_menu();
                }
                return 0;
            }
            WM_COMMAND => {
                let id = wparam & 0xffff;
                match id {
                    ID_ABOUT => open_url(ABOUT_URL),
                    ID_STARS => {
                        state.show_stars = !state.show_stars;
                        state.render(None);
                        state.save_settings();
                    }
                    ID_GARLAND => {
                        state.show_garland = !state.show_garland;
                        state.render(None);
                        state.save_settings();
                    }
                    ID_ONTOP => {
                        state.on_top = !state.on_top;
                        state.apply_topmost();
                        state.save_settings();
                    }
                    ID_STARTUP => {
                        state.startup = !state.startup;
                        state.save_settings();
                    }
                    ID_EXIT => {
                        KillTimer(hwnd, 1);
                        state.save_settings();
                        remove_tray_icon(hwnd);
                        DestroyWindow(hwnd);
                    }
                    id if (ID_TRANS_BASE..ID_TRANS_BASE + 10).contains(&id) => {
                        state.trans_idx = (id - ID_TRANS_BASE) as u32;
                        state.render(None);
                        state.save_settings();
                    }
                    _ => {}
                }
                return 0;
            }
            WM_DESTROY => {
                KillTimer(hwnd, 1);
                remove_tray_icon(hwnd);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                PostQuitMessage(0);
                return 0;
            }
            _ => {}
        }
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn main() {
    enable_dpi_awareness();
    let tree = RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_07_200x310.png"));
    let garland = [
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_08_200x310.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_09_200x310.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_10_200x310.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_11_200x310.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_12_200x310.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_13_200x310.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_14_200x310.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_15_200x310.png")),
    ];
    let stars = [
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_01_19x20.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_02_19x20.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_03_19x20.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_04_19x20.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_05_19x20.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/tree/sprite_06_19x20.png")),
    ];

    let show_stars = reg::read_dword(REG_KEY, "Stars").map_or(true, |v| v != 0);
    let show_garland = reg::read_dword(REG_KEY, "Garland").map_or(true, |v| v != 0);
    let trans_idx = reg::read_dword(REG_KEY, "TrVal").unwrap_or(1).min(9);
    let on_top = reg::read_dword(REG_KEY, "OnTop").map_or(true, |v| v != 0);
    let startup = reg::read_dword(REG_KEY, "StartUp").map_or(false, |v| v != 0);

    let w = tree.width;
    let h = tree.height;

    unsafe {
        let hinstance = GetModuleHandleW(null());
        let cls_name = to_wide("GreenChristmasTreeRs");
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: LoadIconW(hinstance, 1 as *const u16),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: cls_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let scr_w = GetSystemMetrics(SM_CXSCREEN);
        let scr_h = GetSystemMetrics(SM_CYSCREEN);
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
        let init_x = reg::read_dword(REG_KEY, "Left")
            .map(|v| (v as i32).clamp(vx, vx + vw - w as i32))
            .unwrap_or(scr_w - w as i32 - 40);
        let init_y = reg::read_dword(REG_KEY, "Top")
            .map(|v| (v as i32).clamp(vy, vy + vh - h as i32))
            .unwrap_or(scr_h - h as i32 - 60);

        let ex_style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | if on_top { WS_EX_TOPMOST } else { 0 };
        let title = to_wide(APP_NAME);
        let hwnd = CreateWindowExW(
            ex_style,
            cls_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            init_x,
            init_y,
            w as i32,
            h as i32,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );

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

        let state = Box::new(AppState {
            hwnd,
            surface: LayeredSurface::new(w, h),
            canvas: RgbaImage::new_transparent(w, h),
            tree,
            garland,
            stars,
            particles,
            rng_state,
            tick: 0,
            show_stars,
            show_garland,
            trans_idx,
            on_top,
            startup,
            dragging: false,
            drag_offset: POINT { x: 0, y: 0 },
        });

        let state_ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
        add_tray_icon(hwnd, hinstance, APP_NAME);
        (*state_ptr).render(Some((init_x, init_y)));
        ShowWindow(hwnd, SW_SHOW);
        SetTimer(hwnd, 1, 40, None);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = Box::from_raw(state_ptr);
    }
}
