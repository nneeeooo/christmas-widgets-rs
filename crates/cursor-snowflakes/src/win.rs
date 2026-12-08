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
    GetSystemMetrics, GetWindowLongPtrW, GWLP_USERDATA, HWND_NOTOPMOST, HWND_TOPMOST, IDC_ARROW,
    KillTimer, LoadCursorW, LoadIconW, MSG, PostQuitMessage, RegisterClassW, SM_CXSCREEN,
    SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    SW_SHOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetForegroundWindow, SetPropW, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, TPM_RIGHTBUTTON, TrackPopupMenu, TranslateMessage,
    WM_COMMAND, WM_DESTROY, WM_LBUTTONUP, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::{ABOUT_URL, APP_NAME, REG_KEY, SnowScene};

const ID_ABOUT: usize = 2001;
const ID_SPEED_BASE: usize = 2100;
const ID_CD_SHOW: usize = 2200;
const ID_CD_BASE: usize = 2210;
const ID_SNOW: usize = 2300;
const ID_TRANS_BASE: usize = 2400;
const ID_ONTOP: usize = 2501;
const ID_STARTUP: usize = 2502;
const ID_EXIT: usize = 2503;

struct AppState {
    hwnd: HWND,
    virt_x: i32,
    virt_y: i32,
    primary_w: i32,
    primary_h: i32,
    surface: LayeredSurface,
    canvas: RgbaImage,
    scene: SnowScene,
    last_cursor: POINT,
    speed_idx: u32,
    show_countdown: bool,
    countdown_mode: u32,
    show_snow: bool,
    trans_idx: u32,
    on_top: bool,
    startup: bool,
}

impl AppState {
    fn master_alpha(&self) -> u8 {
        let pct = (100 - (self.trans_idx.min(9) * 10)) as u32;
        ((pct * 255) / 100) as u8
    }

    fn timer_interval_ms(&self) -> u32 {
        match self.speed_idx {
            0 => 55,
            1 => 35,
            2 => 22,
            _ => 14,
        }
    }

    fn step_and_render(&mut self) {
        let mut cur = POINT { x: 0, y: 0 };
        unsafe {
            GetCursorPos(&mut cur);
        }
        let moved = (cur.x - self.last_cursor.x).abs() + (cur.y - self.last_cursor.y).abs() > 2;
        self.last_cursor = cur;

        let cx = (cur.x - self.virt_x) as f32;
        let cy = (cur.y - self.virt_y) as f32;

        let st = unsafe {
            let mut st = std::mem::zeroed();
            GetLocalTime(&mut st);
            st
        };

        let cd_right = self.primary_w - self.virt_x - 24;
        let cd_y = self.primary_h - self.virt_y - 56;

        self.scene.step(
            &mut self.canvas,
            cx,
            cy,
            moved,
            self.show_snow,
            self.show_countdown,
            self.countdown_mode,
            (st.wYear as i32, st.wMonth as i32, st.wDay as i32),
            cd_right,
            cd_y,
        );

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
        let insert_after = if self.on_top {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        unsafe {
            SetWindowPos(
                self.hwnd,
                insert_after,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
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

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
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

pub fn run() {
    enable_dpi_awareness();
    let scene = SnowScene::load();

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
            scene,
            last_cursor,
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
