use std::cell::RefCell;

use objc2::rc::{Allocated, Retained};
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSImageView, NSMenu, NSMenuItem, NSStatusItem, NSView, NSWindow,
};
use objc2_foundation::{
    NSDate, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSTimer,
};
use widget_core::RgbaImage;
use widget_core::macos::{
    add_menu_item, add_submenu, create_status_item, create_transparent_window, cursor_location,
    init_accessory_app, open_url, prefs, primary_screen_rect, rgba_to_nsimage, set_launch_agent,
    set_window_topmost, virtual_screen_rect,
};

use crate::{ABOUT_URL, APP_NAME, SnowScene};

const LAUNCH_LABEL: &str = "ua.pp.andriilytvyn.cursor-snowflakes";

const TAG_ABOUT: isize = 2001;
const TAG_SPEED_BASE: isize = 2100;
const TAG_CD_SHOW: isize = 2200;
const TAG_CD_BASE: isize = 2210;
const TAG_SNOW: isize = 2300;
const TAG_TRANS_BASE: isize = 2400;
const TAG_ONTOP: isize = 2501;
const TAG_STARTUP: isize = 2502;
const TAG_EXIT: isize = 2503;

struct Inner {
    scene: SnowScene,
    canvas: RgbaImage,
    window: Retained<NSWindow>,
    image_view: Retained<NSImageView>,
    _status_item: Retained<NSStatusItem>,
    timer: Option<Retained<NSTimer>>,
    virt: NSRect,
    primary: NSRect,
    last_cursor: NSPoint,
    speed_idx: u32,
    show_countdown: bool,
    countdown_mode: u32,
    show_snow: bool,
    trans_idx: u32,
    on_top: bool,
    startup: bool,
}

impl Inner {
    fn save(&self) {
        prefs::write_i32("snow.OnTop", self.on_top as i32);
        prefs::write_i32("snow.iSpeed", self.speed_idx as i32);
        prefs::write_i32("snow.TrVal", self.trans_idx as i32);
        prefs::write_i32("snow.StartUp", self.startup as i32);
        prefs::write_i32("snow.ShowSnow", self.show_snow as i32);
        prefs::write_i32("snow.ShowCountdown", self.show_countdown as i32);
        prefs::write_i32("snow.CountdownMode", self.countdown_mode as i32);
        set_launch_agent(LAUNCH_LABEL, self.startup);
    }

    fn interval_secs(&self) -> f64 {
        match self.speed_idx {
            0 => 0.055,
            1 => 0.035,
            2 => 0.022,
            _ => 0.014,
        }
    }

    fn step_and_render(&mut self) {
        let cur = cursor_location();
        let moved = (cur.x - self.last_cursor.x).abs() + (cur.y - self.last_cursor.y).abs() > 2.0;
        self.last_cursor = cur;

        let cx = (cur.x - self.virt.origin.x) as f32;
        let cy = ((self.virt.origin.y + self.virt.size.height) - cur.y) as f32;

        let (y, m, d) = local_ymd();
        let cd_right = (self.primary.origin.x - self.virt.origin.x + self.primary.size.width) as i32 - 24;
        let cd_y = ((self.virt.origin.y + self.virt.size.height) - self.primary.origin.y) as i32 - 56;

        self.scene.step(
            &mut self.canvas,
            cx,
            cy,
            moved,
            self.show_snow,
            self.show_countdown,
            self.countdown_mode,
            (y, m, d),
            cd_right,
            cd_y,
        );

        let ns_img = rgba_to_nsimage(&self.canvas);
        self.image_view.setImage(Some(&ns_img));
        let alpha = (100 - (self.trans_idx.min(9) * 10)) as f64 / 100.0;
        self.window.setAlphaValue(alpha);
    }
}

fn local_ymd() -> (i32, i32, i32) {
    // Days since 1970-01-01 using NSDate + local NSTimeZone offset? Simplest: NSDate::now().timeIntervalSince1970()
    let secs = NSDate::now().timeIntervalSince1970() as i64;
    let z = secs.div_euclid(86400) + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    (y as i32, m as i32, d as i32)
}

struct DelegateIvars {
    inner: RefCell<Option<Inner>>,
    mtm: MainThreadMarker,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = DelegateIvars]
    struct AppController;

    unsafe impl NSObjectProtocol for AppController {}

    impl AppController {
        #[unsafe(method_id(init))]
        fn init(this: Allocated<Self>) -> Option<Retained<Self>> {
            let mtm = MainThreadMarker::new().expect("main thread");
            let this = this.set_ivars(DelegateIvars {
                inner: RefCell::new(None),
                mtm,
            });
            unsafe { msg_send![super(this), init] }
        }

        #[unsafe(method(onTick:))]
        fn on_tick(&self, _timer: &NSTimer) {
            if let Some(inner) = self.ivars().inner.borrow_mut().as_mut() {
                inner.step_and_render();
            }
        }

        #[unsafe(method(onMenuAction:))]
        fn on_menu_action(&self, sender: &NSMenuItem) {
            let tag = sender.tag();
            let mut reset_timer = false;
            {
                let mut borrow = self.ivars().inner.borrow_mut();
                let Some(inner) = borrow.as_mut() else {
                    return;
                };
                match tag {
                    TAG_ABOUT => open_url(ABOUT_URL),
                    TAG_CD_SHOW => {
                        inner.show_countdown = !inner.show_countdown;
                        inner.save();
                        inner.step_and_render();
                    }
                    TAG_SNOW => {
                        inner.show_snow = !inner.show_snow;
                        inner.save();
                        inner.step_and_render();
                    }
                    TAG_ONTOP => {
                        inner.on_top = !inner.on_top;
                        set_window_topmost(&inner.window, inner.on_top);
                        inner.save();
                    }
                    TAG_STARTUP => {
                        inner.startup = !inner.startup;
                        inner.save();
                    }
                    TAG_EXIT => {
                        if let Some(t) = inner.timer.take() {
                            t.invalidate();
                        }
                        inner.save();
                        NSApplication::sharedApplication(self.ivars().mtm).terminate(None);
                    }
                    t if (TAG_SPEED_BASE..TAG_SPEED_BASE + 4).contains(&t) => {
                        inner.speed_idx = (t - TAG_SPEED_BASE) as u32;
                        inner.save();
                        reset_timer = true;
                    }
                    t if (TAG_CD_BASE..TAG_CD_BASE + 3).contains(&t) => {
                        inner.countdown_mode = (t - TAG_CD_BASE) as u32;
                        inner.save();
                        inner.step_and_render();
                    }
                    t if (TAG_TRANS_BASE..TAG_TRANS_BASE + 10).contains(&t) => {
                        inner.trans_idx = (t - TAG_TRANS_BASE) as u32;
                        inner.save();
                        inner.step_and_render();
                    }
                    _ => {}
                }
            }
            if reset_timer {
                self.schedule_timer();
            }
            self.rebuild_tray_menu();
        }
    }
);

impl AppController {
    fn schedule_timer(&self) {
        let mut borrow = self.ivars().inner.borrow_mut();
        let Some(inner) = borrow.as_mut() else {
            return;
        };
        if let Some(old) = inner.timer.take() {
            old.invalidate();
        }
        let interval = inner.interval_secs();
        let target: &AnyObject = self.as_ref();
        let timer = unsafe {
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                interval,
                target,
                sel!(onTick:),
                None,
                true,
            )
        };
        inner.timer = Some(timer);
    }

    fn rebuild_tray_menu(&self) {
        let mtm = self.ivars().mtm;
        let menu = NSMenu::new(mtm);
        let target: &AnyObject = self.as_ref();
        let borrow = self.ivars().inner.borrow();
        let Some(inner) = borrow.as_ref() else {
            return;
        };

        add_menu_item(mtm, &menu, "About...", TAG_ABOUT, target, false);
        menu.addItem(&NSMenuItem::separatorItem(mtm));

        let speed = NSMenu::new(mtm);
        for (i, label) in ["Slow", "Normal", "Fast", "Quickly"].iter().enumerate() {
            add_menu_item(
                mtm,
                &speed,
                label,
                TAG_SPEED_BASE + i as isize,
                target,
                inner.speed_idx == i as u32,
            );
        }
        add_submenu(mtm, &menu, "Speed of snowflakes", &speed);

        let cd = NSMenu::new(mtm);
        add_menu_item(mtm, &cd, "Show", TAG_CD_SHOW, target, inner.show_countdown);
        cd.addItem(&NSMenuItem::separatorItem(mtm));
        for (i, label) in ["Christmas", "New Year", "Julian"].iter().enumerate() {
            add_menu_item(
                mtm,
                &cd,
                label,
                TAG_CD_BASE + i as isize,
                target,
                inner.countdown_mode == i as u32,
            );
        }
        add_submenu(mtm, &menu, "Countdown", &cd);

        let opts = NSMenu::new(mtm);
        add_menu_item(mtm, &opts, "Snow", TAG_SNOW, target, inner.show_snow);

        let trans = NSMenu::new(mtm);
        for i in 0..10 {
            add_menu_item(
                mtm,
                &trans,
                &format!("{}%", i * 10),
                TAG_TRANS_BASE + i as isize,
                target,
                inner.trans_idx == i,
            );
        }
        add_submenu(mtm, &opts, "Transparent", &trans);

        add_menu_item(mtm, &opts, "Always OnTop", TAG_ONTOP, target, inner.on_top);
        add_menu_item(
            mtm,
            &opts,
            "Start when I start macOS",
            TAG_STARTUP,
            target,
            inner.startup,
        );
        add_submenu(mtm, &menu, "Options", &opts);

        menu.addItem(&NSMenuItem::separatorItem(mtm));
        add_menu_item(mtm, &menu, "Exit", TAG_EXIT, target, false);

        inner._status_item.setMenu(Some(&menu));
    }
}

pub fn run() {
    let mtm = MainThreadMarker::new().expect("main thread");
    let app = init_accessory_app(mtm);

    let scene = SnowScene::load();
    let on_top = prefs::read_i32("snow.OnTop").map_or(true, |v| v != 0);
    let speed_idx = prefs::read_i32("snow.iSpeed").unwrap_or(1).clamp(0, 3) as u32;
    let trans_idx = prefs::read_i32("snow.TrVal").unwrap_or(0).clamp(0, 9) as u32;
    let startup = prefs::read_i32("snow.StartUp").map_or(false, |v| v != 0);
    let show_snow = prefs::read_i32("snow.ShowSnow").map_or(true, |v| v != 0);
    let show_countdown = prefs::read_i32("snow.ShowCountdown").map_or(true, |v| v != 0);
    let countdown_mode = prefs::read_i32("snow.CountdownMode").unwrap_or(0).clamp(0, 2) as u32;

    let virt = virtual_screen_rect(mtm);
    let primary = primary_screen_rect(mtm);
    let vw = virt.size.width.max(1.0) as u32;
    let vh = virt.size.height.max(1.0) as u32;

    let window = create_transparent_window(
        mtm,
        virt.origin.x,
        virt.origin.y,
        virt.size.width,
        virt.size.height,
        on_top,
        true,
    );

    let status_item = create_status_item(&scene.snow_sprites[4], APP_NAME);
    let image_view = NSImageView::initWithFrame(
        NSImageView::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(vw as f64, vh as f64)),
    );
    let view_ref: &NSView = image_view.as_ref();
    window.setContentView(Some(view_ref));

    let controller: Retained<AppController> = unsafe { msg_send![AppController::alloc(mtm), init] };

    *controller.ivars().inner.borrow_mut() = Some(Inner {
        scene,
        canvas: RgbaImage::new_transparent(vw, vh),
        window: window.clone(),
        image_view,
        _status_item: status_item,
        timer: None,
        virt,
        primary,
        last_cursor: cursor_location(),
        speed_idx,
        show_countdown,
        countdown_mode,
        show_snow,
        trans_idx,
        on_top,
        startup,
    });

    if let Some(inner) = controller.ivars().inner.borrow_mut().as_mut() {
        inner.step_and_render();
    }
    controller.rebuild_tray_menu();
    controller.schedule_timer();
    window.orderFrontRegardless();

    app.run();
}
