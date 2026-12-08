#![windows_subsystem = "windows"]

use std::ptr::{null, null_mut};

use widget_core::{
    LayeredSurface, PopupMenu, RgbaImage, WM_TRAY, add_tray_icon, enable_dpi_awareness, open_url,
    reg, remove_tray_icon, to_wide,
};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, GWLP_USERDATA, HWND_NOTOPMOST, HWND_TOPMOST,
    IDC_ARROW, KillTimer, LoadCursorW, LoadIconW, MSG, PostQuitMessage,
    RegisterClassW, SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_CYVIRTUALSCREEN,
    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_SHOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SetForegroundWindow, SetPropW, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    TPM_RIGHTBUTTON, TrackPopupMenu, TranslateMessage, WM_COMMAND, WM_DESTROY, WM_LBUTTONUP,
    WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const REG_KEY: &str = "Software\\Cursor Snowflakes";
const APP_NAME: &str = "Cursor Snowflakes";
const ABOUT_URL: &str = "https://andriilytvyn.pp.ua";

const ID_ABOUT: usize = 2001;
const ID_SPEED_BASE: usize = 2100; // 0: Slow, 1: Normal, 2: Fast, 3: Quickly
const ID_CD_SHOW: usize = 2200;
const ID_CD_BASE: usize = 2210; // 0: Christmas, 1: New Year, 2: Julian
const ID_SNOW: usize = 2300;
const ID_TRANS_BASE: usize = 2400; // 0..=9
const ID_ONTOP: usize = 2501;
const ID_STARTUP: usize = 2502;
const ID_EXIT: usize = 2503;

struct Flake {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    alpha: f32,
    sprite_idx: usize,
}

struct AppState {
    hwnd: HWND,
    virt_x: i32,
    virt_y: i32,
    primary_w: i32,
    primary_h: i32,
    surface: LayeredSurface,
    canvas: RgbaImage,
    snow_sprites: [RgbaImage; 5],
    digits: [RgbaImage; 10],
    img_day: RgbaImage,
    img_days: RgbaImage,
    flakes: Vec<Flake>,
    last_cursor: POINT,
    rng_state: u32,
    speed_idx: u32, // 0..=3
    show_countdown: bool,
    countdown_mode: u32, // 0: Dec 25, 1: Jan 1, 2: Jan 7
    show_snow: bool,
    trans_idx: u32, // 0..=9
    on_top: bool,
    startup: bool,
}

impl AppState {
    fn next_rand(&mut self) -> u32 {
        self.rng_state = self.rng_state.wrapping_mul(1664525).wrapping_add(1013904223);
        self.rng_state
    }

    fn rand_f32(&mut self) -> f32 {
        (self.next_rand() >> 8) as f32 / 16_777_216.0
    }

    fn master_alpha(&self) -> u8 {
        let pct = (100 - (self.trans_idx.min(9) * 10)) as u32;
        ((pct * 255) / 100) as u8
    }

    fn timer_interval_ms(&self) -> u32 {
        match self.speed_idx {
            0 => 55, // Slow
            1 => 35, // Normal
            2 => 22, // Fast
            _ => 14, // Quickly
        }
    }

    fn days_until_target(&self) -> u32 {
        let st = unsafe {
            let mut st = std::mem::zeroed();
            GetLocalTime(&mut st);
            st
        };
        let (target_m, target_d) = match self.countdown_mode {
            0 => (12u16, 25u16), // Christmas
            1 => (1u16, 1u16),   // New Year
            _ => (1u16, 7u16),   // Julian Christmas
        };

        let y = st.wYear as i32;
        let today = days_from_civil(y, st.wMonth as i32, st.wDay as i32);
        let mut tgt = days_from_civil(y, target_m as i32, target_d as i32);
        if tgt < today {
            tgt = days_from_civil(y + 1, target_m as i32, target_d as i32);
        }
        (tgt - today) as u32
    }

    fn step_and_render(&mut self) {
        self.canvas.clear();

        if self.show_snow {
            let mut cur = POINT { x: 0, y: 0 };
            unsafe {
                GetCursorPos(&mut cur);
            }
            let dx = (cur.x - self.last_cursor.x).abs();
            let dy = (cur.y - self.last_cursor.y).abs();
            let spawn_count = if dx + dy > 2 { 2 } else { 0 };
            self.last_cursor = cur;

            for _ in 0..spawn_count {
                if self.flakes.len() < 140 {
                    let ox = (self.rand_f32() - 0.5) * 18.0;
                    let oy = (self.rand_f32() - 0.5) * 12.0;
                    let vx = (self.rand_f32() - 0.5) * 1.4;
                    let vy = 1.1 + self.rand_f32() * 1.8;
                    let sprite_idx = (self.next_rand() as usize) % self.snow_sprites.len();
                    self.flakes.push(Flake {
                        x: cur.x as f32 + ox,
                        y: cur.y as f32 + oy,
                        vx,
                        vy,
                        alpha: 255.0,
                        sprite_idx,
                    });
                }
            }

            let max_y = (self.virt_y + self.canvas.height as i32) as f32;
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
                    self.canvas.blit_over(
                        spr,
                        f.x as i32 - self.virt_x,
                        f.y as i32 - self.virt_y,
                        f.alpha as u8,
                    );
                    i += 1;
                }
            }
        } else {
            self.flakes.clear();
        }

        if self.show_countdown {
            let days = self.days_until_target();
            let s = days.to_string();
            let suffix = if days == 1 { &self.img_day } else { &self.img_days };
            let mut total_w = suffix.width as i32 + 4;
            for b in s.bytes() {
                let d = (b - b'0') as usize;
                total_w += self.digits[d].width as i32;
            }
            let mut x = (self.primary_w - self.virt_x) - total_w - 24;
            let y = (self.primary_h - self.virt_y) - 56;
            for b in s.bytes() {
                let d = (b - b'0') as usize;
                let spr = &self.digits[d];
                self.canvas.blit_over(spr, x, y, 255);
                x += spr.width as i32;
            }
            self.canvas.blit_over(suffix, x + 4, y, 255);
        }

        self.surface.present(
            self.hwnd,
            &self.canvas,
            Some((self.virt_x, self.virt_y)),
            self.master_alpha(),
        );
    }

    fn save_settings(&self) {
        reg::write_dword(REG_KEY, "OnTop", self.on_top as u32);
        reg::write_dword(REG_KEY, "iSpeed", self.speed_idx);
        reg::write_dword(REG_KEY, "TrVal", self.trans_idx);
        reg::write_dword(REG_KEY, "StartUp", self.startup as u32);
        reg::write_dword(REG_KEY, "ShowSnow", self.show_snow as u32);
        reg::write_dword(REG_KEY, "ShowCountdown", self.show_countdown as u32);
        reg::write_dword(REG_KEY, "CountdownMode", self.countdown_mode);
        reg::set_startup(APP_NAME, self.startup);
    }

    fn apply_topmost(&self) {
        let insert_after = if self.on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
        unsafe {
            SetWindowPos(self.hwnd, insert_after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }

    fn reset_timer(&self) {
        unsafe {
            SetTimer(self.hwnd, 1, self.timer_interval_ms(), None);
        }
    }

    fn show_context_menu(&self) {
        let menu = PopupMenu::new();
        menu.add_item(ID_ABOUT, "About...");
        menu.add_separator();

        let speed = PopupMenu::new();
        for (i, label) in ["Slow", "Normal", "Fast", "Quickly"].iter().enumerate() {
            speed.add_item(ID_SPEED_BASE + i, label);
        }
        speed.set_radio(
            ID_SPEED_BASE as u32,
            (ID_SPEED_BASE + 3) as u32,
            (ID_SPEED_BASE + self.speed_idx as usize) as u32,
        );
        menu.add_submenu("Speed of snowflakes", speed);

        let cd = PopupMenu::new();
        cd.add_item(ID_CD_SHOW, "Show");
        cd.set_checked(ID_CD_SHOW as u32, self.show_countdown);
        cd.add_separator();
        for (i, label) in ["Christmas", "New Year", "Julian"].iter().enumerate() {
            cd.add_item(ID_CD_BASE + i, label);
        }
        cd.set_radio(
            ID_CD_BASE as u32,
            (ID_CD_BASE + 2) as u32,
            (ID_CD_BASE + self.countdown_mode as usize) as u32,
        );
        menu.add_submenu("Countdown", cd);

        let opts = PopupMenu::new();
        opts.add_item(ID_SNOW, "Snow");
        opts.set_checked(ID_SNOW as u32, self.show_snow);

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

fn days_from_civil(y: i32, m: i32, d: i32) -> i32 {
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if !ptr.is_null() {
        let state = &mut *ptr;
        match msg {
            WM_TIMER => {
                state.step_and_render();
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
                    ID_CD_SHOW => {
                        state.show_countdown = !state.show_countdown;
                        state.step_and_render();
                        state.save_settings();
                    }
                    ID_SNOW => {
                        state.show_snow = !state.show_snow;
                        state.step_and_render();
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
                    id if (ID_SPEED_BASE..ID_SPEED_BASE + 4).contains(&id) => {
                        state.speed_idx = (id - ID_SPEED_BASE) as u32;
                        state.reset_timer();
                        state.save_settings();
                    }
                    id if (ID_CD_BASE..ID_CD_BASE + 3).contains(&id) => {
                        state.countdown_mode = (id - ID_CD_BASE) as u32;
                        state.step_and_render();
                        state.save_settings();
                    }
                    id if (ID_TRANS_BASE..ID_TRANS_BASE + 10).contains(&id) => {
                        state.trans_idx = (id - ID_TRANS_BASE) as u32;
                        state.step_and_render();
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
    let snow_sprites = [
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_01_3x3.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_02_1x1.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_03_3x3.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_04_7x7.png")),
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_05_7x7.png")),
    ];
    let digits = [
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_15_17x20.png")), // d0
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_06_11x20.png")), // d1
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_07_19x20.png")), // d2
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_08_18x20.png")), // d3
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_09_18x20.png")), // d4
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_10_17x20.png")), // d5
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_11_17x20.png")), // d6
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_12_16x20.png")), // d7
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_13_18x20.png")), // d8
        RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_14_18x20.png")), // d9
    ];
    let img_day = RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_16_41x20.png"));
    let img_days = RgbaImage::from_png_bytes(include_bytes!("../../../assets/snowflakes/sprite_17_53x20.png"));

    let on_top = reg::read_dword(REG_KEY, "OnTop").map_or(true, |v| v != 0);
    let speed_idx = reg::read_dword(REG_KEY, "iSpeed").unwrap_or(1).min(3);
    let trans_idx = reg::read_dword(REG_KEY, "TrVal").unwrap_or(0).min(9);
    let startup = reg::read_dword(REG_KEY, "StartUp").map_or(false, |v| v != 0);
    let show_snow = reg::read_dword(REG_KEY, "ShowSnow").map_or(true, |v| v != 0);
    let show_countdown = reg::read_dword(REG_KEY, "ShowCountdown").map_or(true, |v| v != 0);
    let countdown_mode = reg::read_dword(REG_KEY, "CountdownMode").unwrap_or(0).min(2);

    unsafe {
        let hinstance = GetModuleHandleW(null());
        let cls_name = to_wide("CursorSnowflakesRs");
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

        let virt_x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let virt_y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let virt_w = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1) as u32;
        let virt_h = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1) as u32;
        let primary_w = GetSystemMetrics(SM_CXSCREEN);
        let primary_h = GetSystemMetrics(SM_CYSCREEN);

        let ex_style = WS_EX_LAYERED
            | WS_EX_TRANSPARENT
            | WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE
            | if on_top { WS_EX_TOPMOST } else { 0 };
        let title = to_wide(APP_NAME);
        let hwnd = CreateWindowExW(
            ex_style,
            cls_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            virt_x,
            virt_y,
            virt_w as i32,
            virt_h as i32,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );

        let mut last_cursor = POINT { x: 0, y: 0 };
        GetCursorPos(&mut last_cursor);

        let state = Box::new(AppState {
            hwnd,
            virt_x,
            virt_y,
            primary_w,
            primary_h,
            surface: LayeredSurface::new(virt_w, virt_h),
            canvas: RgbaImage::new_transparent(virt_w, virt_h),
            snow_sprites,
            digits,
            img_day,
            img_days,
            flakes: Vec::with_capacity(140),
            last_cursor,
            rng_state: 0x1234_5678,
            speed_idx,
            show_countdown,
            countdown_mode,
            show_snow,
            trans_idx,
            on_top,
            startup,
        });

        let state_ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
        SetPropW(hwnd, to_wide("NonRudeHWND").as_ptr(), 1 as _);
        add_tray_icon(hwnd, hinstance, APP_NAME);
        (*state_ptr).step_and_render();
        ShowWindow(hwnd, SW_SHOW);
        (*state_ptr).reset_timer();

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = Box::from_raw(state_ptr);
    }
}
