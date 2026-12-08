use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HINSTANCE, HWND, POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC,
    HBITMAP, HDC, ReleaseDC, SelectObject,
};
use windows_sys::Win32::System::LibraryLoader::{
    GetModuleFileNameW, GetModuleHandleW, GetProcAddress,
};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, REG_DWORD, REG_SZ, RegCloseKey,
    RegCreateKeyW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, ShellExecuteW,
    Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CheckMenuItem, CheckMenuRadioItem, CreatePopupMenu, DestroyMenu, HMENU,
    LoadIconW, MF_BYCOMMAND, MF_CHECKED, MF_POPUP, MF_SEPARATOR, MF_STRING, MF_UNCHECKED,
    SW_SHOWNORMAL, SetProcessDPIAware, ULW_ALPHA, UpdateLayeredWindow, WM_APP,
};

pub const WM_TRAY: u32 = WM_APP + 1;

pub fn add_tray_icon(hwnd: HWND, hinstance: HINSTANCE, tip: &str) {
    let tip_w = to_wide(tip);
    unsafe {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY;
        nid.hIcon = LoadIconW(hinstance, 1 as *const u16);
        let len = tip_w.len().min(nid.szTip.len());
        nid.szTip[..len].copy_from_slice(&tip_w[..len]);
        Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

pub fn remove_tray_icon(hwnd: HWND) {
    unsafe {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

pub fn enable_dpi_awareness() {
    unsafe {
        let user32 = GetModuleHandleW(to_wide("user32.dll").as_ptr());
        if !user32.is_null() {
            let proc = GetProcAddress(user32, b"SetProcessDpiAwarenessContext\0".as_ptr());
            if let Some(f) = proc {
                let func: unsafe extern "system" fn(isize) -> i32 = std::mem::transmute(f);
                // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = -4
                if func(-4) != 0 {
                    return;
                }
            }
        }
        SetProcessDPIAware();
    }
}

pub fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn open_url(url: &str) {
    let verb = to_wide("open");
    let target = to_wide(url);
    unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
    }
}

#[derive(Clone)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    /// Straight RGBA bytes (width * height * 4)
    pub data: Vec<u8>,
}

impl RgbaImage {
    pub fn from_png_bytes(bytes: &[u8]) -> Self {
        let mut decoder = png::Decoder::new(bytes);
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().expect("valid PNG header");
        let mut buf = vec![0; reader.output_buffer_size()];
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

/// Top-down 32-bit DIB section for `UpdateLayeredWindow`.
pub struct LayeredSurface {
    pub width: u32,
    pub height: u32,
    hdc_mem: HDC,
    hbmp: HBITMAP,
    old_bmp: isize,
    bits: *mut u8,
}

impl LayeredSurface {
    pub fn new(width: u32, height: u32) -> Self {
        unsafe {
            let hdc_screen = GetDC(null_mut());
            let hdc_mem = CreateCompatibleDC(hdc_screen);
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width as i32,
                    biHeight: -(height as i32), // top-down
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [std::mem::zeroed()],
            };
            let mut bits: *mut std::ffi::c_void = null_mut();
            let hbmp = CreateDIBSection(hdc_screen, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let old_bmp = SelectObject(hdc_mem, hbmp) as isize;
            ReleaseDC(null_mut(), hdc_screen);
            Self {
                width,
                height,
                hdc_mem,
                hbmp,
                old_bmp,
                bits: bits as *mut u8,
            }
        }
    }

    /// Premultiply RGBA -> BGRA and call `UpdateLayeredWindow`.
    pub fn present(&self, hwnd: HWND, img: &RgbaImage, pos: Option<(i32, i32)>, master_alpha: u8) {
        assert_eq!(img.width, self.width);
        assert_eq!(img.height, self.height);
        let len = (self.width * self.height * 4) as usize;
        unsafe {
            let dst = std::slice::from_raw_parts_mut(self.bits, len);
            for (s, d) in img.data.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
                let a = s[3] as u32;
                d[0] = ((s[2] as u32 * a) / 255) as u8; // B
                d[1] = ((s[1] as u32 * a) / 255) as u8; // G
                d[2] = ((s[0] as u32 * a) / 255) as u8; // R
                d[3] = a as u8;
            }

            let hdc_screen = GetDC(null_mut());
            let pt_src = POINT { x: 0, y: 0 };
            let sz = SIZE {
                cx: self.width as i32,
                cy: self.height as i32,
            };
            let pt_dst = pos.map(|(x, y)| POINT { x, y });
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: master_alpha,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(
                hwnd,
                hdc_screen,
                pt_dst.as_ref().map_or(null(), |p| p as *const POINT),
                &sz,
                self.hdc_mem,
                &pt_src,
                0,
                &blend,
                ULW_ALPHA,
            );
            ReleaseDC(null_mut(), hdc_screen);
        }
    }
}

impl Drop for LayeredSurface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.hdc_mem, self.old_bmp as _);
            DeleteObject(self.hbmp as _);
            DeleteDC(self.hdc_mem);
        }
    }
}

pub mod reg {
    use super::*;

    const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

    pub fn read_dword(subkey: &str, name: &str) -> Option<u32> {
        let key_w = to_wide(subkey);
        let name_w = to_wide(name);
        let mut hkey: HKEY = null_mut();
        unsafe {
            if RegOpenKeyExW(HKEY_CURRENT_USER, key_w.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
                return None;
            }
            let mut val: u32 = 0;
            let mut size = std::mem::size_of::<u32>() as u32;
            let mut ty: u32 = 0;
            let ok = RegQueryValueExW(
                hkey,
                name_w.as_ptr(),
                null_mut(),
                &mut ty,
                &mut val as *mut u32 as *mut u8,
                &mut size,
            );
            RegCloseKey(hkey);
            if ok == 0 && ty == REG_DWORD {
                Some(val)
            } else {
                None
            }
        }
    }

    pub fn write_dword(subkey: &str, name: &str, value: u32) {
        let key_w = to_wide(subkey);
        let name_w = to_wide(name);
        let mut hkey: HKEY = null_mut();
        unsafe {
            if RegCreateKeyW(HKEY_CURRENT_USER, key_w.as_ptr(), &mut hkey) == 0 {
                RegSetValueExW(
                    hkey,
                    name_w.as_ptr(),
                    0,
                    REG_DWORD,
                    &value as *const u32 as *const u8,
                    std::mem::size_of::<u32>() as u32,
                );
                RegCloseKey(hkey);
            }
        }
    }

    pub fn set_startup(app_name: &str, enabled: bool) {
        let key_w = to_wide(RUN_KEY);
        let name_w = to_wide(app_name);
        let mut hkey: HKEY = null_mut();
        unsafe {
            if RegCreateKeyW(HKEY_CURRENT_USER, key_w.as_ptr(), &mut hkey) == 0 {
                if enabled {
                    let mut buf = [0u16; 1024];
                    let len = GetModuleFileNameW(null_mut(), buf.as_mut_ptr(), buf.len() as u32);
                    if len > 0 {
                        let byte_len = ((len + 1) * 2) as u32;
                        RegSetValueExW(
                            hkey,
                            name_w.as_ptr(),
                            0,
                            REG_SZ,
                            buf.as_ptr() as *const u8,
                            byte_len,
                        );
                    }
                } else {
                    RegDeleteValueW(hkey, name_w.as_ptr());
                }
                RegCloseKey(hkey);
            }
        }
    }
}

pub struct PopupMenu(pub HMENU);

impl PopupMenu {
    pub fn new() -> Self {
        unsafe { Self(CreatePopupMenu()) }
    }

    pub fn add_item(&self, id: usize, label: &str) {
        let w = to_wide(label);
        unsafe {
            AppendMenuW(self.0, MF_STRING, id, w.as_ptr());
        }
    }

    pub fn add_separator(&self) {
        unsafe {
            AppendMenuW(self.0, MF_SEPARATOR, 0, null());
        }
    }

    pub fn add_submenu(&self, label: &str, sub: PopupMenu) {
        let w = to_wide(label);
        unsafe {
            AppendMenuW(self.0, MF_POPUP, sub.0 as usize, w.as_ptr());
        }
        std::mem::forget(sub); // owned by parent menu
    }

    pub fn set_checked(&self, id: u32, checked: bool) {
        let flag = if checked { MF_CHECKED } else { MF_UNCHECKED };
        unsafe {
            CheckMenuItem(self.0, id, MF_BYCOMMAND | flag);
        }
    }

    pub fn set_radio(&self, first: u32, last: u32, selected: u32) {
        unsafe {
            CheckMenuRadioItem(self.0, first, last, selected, MF_BYCOMMAND);
        }
    }
}

impl Drop for PopupMenu {
    fn drop(&mut self) {
        unsafe {
            DestroyMenu(self.0);
        }
    }
}
