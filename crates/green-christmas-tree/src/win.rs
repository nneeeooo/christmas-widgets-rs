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
    RegisterClassW, SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_CYVIRTUALSCREEN,
    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_SHOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    TPM_RIGHTBUTTON, TrackPopupMenu, TranslateMessage, WM_COMMAND, WM_DESTROY, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::{ABOUT_URL, APP_NAME, REG_KEY, TreeScene};

const ID_ABOUT: usize = 1001;
const ID_STARS: usize = 1002;
const ID_GARLAND: usize = 1003;
const ID_ONTOP: usize = 1004;
const ID_STARTUP: usize = 1005;
const ID_EXIT: usize = 1006;
const ID_TRANS_BASE: usize = 1100;

struct AppState {
    hwnd: HWND,
    surface: LayeredSurface,
    canvas: RgbaImage,
    scene: TreeScene,
    show_stars: bool,
    show_garland: bool,
    trans_idx: u32,
    on_top: bool,
    startup: bool,
    dragging: bool,
    drag_offset: POINT,
}

impl AppState {
    fn master_alpha(&self) -> u8 {
        let pct = (100 - (self.trans_idx.min(9) * 10)) as u32;
        ((pct * 255) / 100) as u8
    }

    fn render(&mut self, pos: Option<(i32, i32)>) {
        self.scene
            .step(&mut self.canvas, self.show_stars, self.show_garland);
        self.surface
            .present(self.hwnd, &self.canvas, pos, self.master_alpha());
    }

    fn save_settings(&self) {
        reg::write_dword(REG_KEY, "Stars", self.show_stars as u32);
        reg::write_dword(REG_KEY, "Garland", self.show_garland as u32);
        reg::write_dword(REG_KEY, "TrVal", self.trans_idx);
        reg::write_dword(REG_KEY, "OnTop", self.on_top as u32);
        reg::write_dword(REG_KEY, "StartUp", self.startup as u32);
        reg::set_startup(APP_NAME, self.startup);

        let mut rc = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        unsafe {
            if GetWindowRect(self.hwnd, &mut rc) != 0 {
                reg::write_dword(REG_KEY, "Left", rc.left as u32);
                reg::write_dword(REG_KEY, "Top", rc.top as u32);
            }
        }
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
                state.render(None);
                return 0;
            }
            WM_LBUTTONDOWN => {
                let mut cur = POINT { x: 0, y: 0 };
                let mut rc = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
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

pub fn run() {
    enable_dpi_awareness();
    let scene = TreeScene::load();
    let w = scene.tree.width;
    let h = scene.tree.height;

    let show_stars = reg::read_dword(REG_KEY, "Stars").map_or(true, |v| v != 0);
    let show_garland = reg::read_dword(REG_KEY, "Garland").map_or(true, |v| v != 0);
    let trans_idx = reg::read_dword(REG_KEY, "TrVal").unwrap_or(1).min(9);
    let on_top = reg::read_dword(REG_KEY, "OnTop").map_or(true, |v| v != 0);
    let startup = reg::read_dword(REG_KEY, "StartUp").map_or(false, |v| v != 0);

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

        let state = Box::new(AppState {
            hwnd,
            surface: LayeredSurface::new(w, h),
            canvas: RgbaImage::new_transparent(w, h),
            scene,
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
