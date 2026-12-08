use std::fs;
use std::path::PathBuf;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSBitmapImageRep,
    NSCalibratedRGBColorSpace, NSColor, NSEvent, NSMenu, NSMenuItem, NSScreen, NSStatusBar,
    NSStatusItem, NSVariableStatusItemLength, NSWindow, NSWindowCollectionBehavior,
    NSWindowLevel, NSWindowStyleMask, NSWorkspace,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString, NSURL, NSUserDefaults};

use crate::RgbaImage;

pub fn open_url(url: &str) {
    let s = NSString::from_str(url);
    if let Some(ns_url) = NSURL::URLWithString(&s) {
        NSWorkspace::sharedWorkspace().openURL(&ns_url);
    }
}

pub fn init_accessory_app(mtm: MainThreadMarker) -> Retained<NSApplication> {
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    app
}

pub fn rgba_to_nsimage(img: &RgbaImage) -> Retained<objc2_app_kit::NSImage> {
    let w = img.width as isize;
    let h = img.height as isize;
    let rep = unsafe {
        let mut planes = [img.data.as_ptr() as *mut u8];
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            planes.as_mut_ptr(),
            w,
            h,
            8,
            4,
            true,
            false,
            NSCalibratedRGBColorSpace,
            w * 4,
            32,
        )
        .expect("valid NSBitmapImageRep")
    };
    let ns_img = objc2_app_kit::NSImage::initWithSize(
        objc2_app_kit::NSImage::alloc(),
        NSSize::new(img.width as f64, img.height as f64),
    );
    ns_img.addRepresentation(&rep);
    ns_img
}

pub fn create_transparent_window(
    mtm: MainThreadMarker,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    on_top: bool,
    click_through: bool,
) -> Retained<NSWindow> {
    let rect = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
    let win = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            rect,
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    win.setOpaque(false);
    win.setHasShadow(false);
    win.setBackgroundColor(Some(&NSColor::clearColor()));
    win.setIgnoresMouseEvents(click_through);
    win.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    set_window_topmost(&win, on_top);
    win
}

pub fn set_window_topmost(win: &NSWindow, on_top: bool) {
    // NSFloatingWindowLevel = 3, NSNormalWindowLevel = 0
    let level: NSWindowLevel = if on_top { 3 } else { 0 };
    win.setLevel(level);
}

pub fn virtual_screen_rect(mtm: MainThreadMarker) -> NSRect {
    let screens = NSScreen::screens(mtm);
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for i in 0..screens.count() {
        let f = screens.objectAtIndex(i).frame();
        min_x = min_x.min(f.origin.x);
        min_y = min_y.min(f.origin.y);
        max_x = max_x.max(f.origin.x + f.size.width);
        max_y = max_y.max(f.origin.y + f.size.height);
    }
    if min_x.is_infinite() {
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1280.0, 800.0))
    } else {
        NSRect::new(
            NSPoint::new(min_x, min_y),
            NSSize::new((max_x - min_x).max(1.0), (max_y - min_y).max(1.0)),
        )
    }
}

pub fn primary_screen_rect(mtm: MainThreadMarker) -> NSRect {
    NSScreen::mainScreen(mtm)
        .map(|s| s.frame())
        .unwrap_or_else(|| NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1280.0, 800.0)))
}

pub fn cursor_location() -> NSPoint {
    NSEvent::mouseLocation()
}

pub fn create_status_item(icon: &RgbaImage, tip: &str) -> Retained<NSStatusItem> {
    let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    if let Some(mtm) = MainThreadMarker::new() {
        if let Some(btn) = item.button(mtm) {
            let ns_icon = rgba_to_nsimage(icon);
            ns_icon.setSize(NSSize::new(18.0, 18.0));
            btn.setImage(Some(&ns_icon));
            btn.setToolTip(Some(&NSString::from_str(tip)));
        }
    }
    item
}

pub fn add_menu_item(
    mtm: MainThreadMarker,
    menu: &NSMenu,
    title: &str,
    tag: isize,
    target: &AnyObject,
    checked: bool,
) {
    let title_s = NSString::from_str(title);
    let empty = NSString::from_str("");
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &title_s,
            Some(sel!(onMenuAction:)),
            &empty,
        )
    };
    item.setTag(tag);
    unsafe {
        item.setTarget(Some(target));
    }
    // NSControlStateValueOn = 1, NSControlStateValueOff = 0
    item.setState(if checked { 1 } else { 0 });
    menu.addItem(&item);
}

pub fn add_submenu(mtm: MainThreadMarker, parent: &NSMenu, title: &str, sub: &NSMenu) {
    let title_s = NSString::from_str(title);
    let empty = NSString::from_str("");
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &title_s,
            None,
            &empty,
        )
    };
    parent.addItem(&item);
    parent.setSubmenu_forItem(Some(sub), &item);
}

pub mod prefs {
    use super::*;

    pub fn read_i32(key: &str) -> Option<i32> {
        let ud = NSUserDefaults::standardUserDefaults();
        let k = NSString::from_str(key);
        ud.objectForKey(&k).map(|_| ud.integerForKey(&k) as i32)
    }

    pub fn write_i32(key: &str, val: i32) {
        let ud = NSUserDefaults::standardUserDefaults();
        let k = NSString::from_str(key);
        ud.setInteger_forKey(val as isize, &k);
    }
}

pub fn set_launch_agent(label: &str, enabled: bool) {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let dir = PathBuf::from(home).join("Library/LaunchAgents");
    let plist_path = dir.join(format!("{label}.plist"));
    if !enabled {
        let _ = fs::remove_file(plist_path);
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let _ = fs::create_dir_all(&dir);
    let exe_str = exe.to_string_lossy();
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>{label}</string>
  <key>ProgramArguments</key><array><string>{exe_str}</string></array>
  <key>RunAtLoad</key><true/>
</dict>
</plist>
"#
    );
    let _ = fs::write(plist_path, plist);
}
