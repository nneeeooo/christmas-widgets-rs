use std::cell::RefCell;

use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyObject, Bool};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSEvent, NSImageView, NSMenu, NSMenuItem, NSStatusItem, NSView, NSWindow,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSTimer};
use widget_core::RgbaImage;
use widget_core::macos::{
    add_menu_item, add_submenu, create_status_item, create_transparent_window, init_accessory_app,
    open_url, prefs, primary_screen_rect, rgba_to_nsimage, set_launch_agent, set_window_topmost,
};

use crate::{ABOUT_URL, APP_NAME, TreeScene};

const LAUNCH_LABEL: &str = "ua.pp.andriilytvyn.green-christmas-tree";

const TAG_ABOUT: isize = 1001;
const TAG_STARS: isize = 1002;
const TAG_GARLAND: isize = 1003;
const TAG_ONTOP: isize = 1004;
const TAG_STARTUP: isize = 1005;
const TAG_EXIT: isize = 1006;
const TAG_TRANS_BASE: isize = 1100;

struct Inner {
    scene: TreeScene,
    canvas: RgbaImage,
    window: Retained<NSWindow>,
    image_view: Retained<NSImageView>,
    _status_item: Retained<NSStatusItem>,
    show_stars: bool,
    show_garland: bool,
    trans_idx: u32,
    on_top: bool,
    startup: bool,
}

impl Inner {
    fn save(&self) {
        prefs::write_i32("tree.Stars", self.show_stars as i32);
        prefs::write_i32("tree.Garland", self.show_garland as i32);
        prefs::write_i32("tree.TrVal", self.trans_idx as i32);
        prefs::write_i32("tree.OnTop", self.on_top as i32);
        prefs::write_i32("tree.StartUp", self.startup as i32);
        set_launch_agent(LAUNCH_LABEL, self.startup);
        let frame = self.window.frame();
        prefs::write_i32("tree.Left", frame.origin.x as i32);
        prefs::write_i32("tree.Top", frame.origin.y as i32);
    }

    fn render(&mut self) {
        self.scene.step(&mut self.canvas, self.show_stars, self.show_garland);
        let ns_img = rgba_to_nsimage(&self.canvas);
        self.image_view.setImage(Some(&ns_img));
        let alpha = (100 - (self.trans_idx.min(9) * 10)) as f64 / 100.0;
        self.window.setAlphaValue(alpha);
    }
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
                inner.render();
            }
        }

        #[unsafe(method(onMenuAction:))]
        fn on_menu_action(&self, sender: &NSMenuItem) {
            let tag = sender.tag();
            let mut borrow = self.ivars().inner.borrow_mut();
            let Some(inner) = borrow.as_mut() else {
                return;
            };
            match tag {
                TAG_ABOUT => open_url(ABOUT_URL),
                TAG_STARS => {
                    inner.show_stars = !inner.show_stars;
                    inner.save();
                    inner.render();
                }
                TAG_GARLAND => {
                    inner.show_garland = !inner.show_garland;
                    inner.save();
                    inner.render();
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
                    inner.save();
                    NSApplication::sharedApplication(self.ivars().mtm).terminate(None);
                }
                t if (TAG_TRANS_BASE..TAG_TRANS_BASE + 10).contains(&t) => {
                    inner.trans_idx = (t - TAG_TRANS_BASE) as u32;
                    inner.save();
                    inner.render();
                }
                _ => {}
            }
            drop(borrow);
            self.rebuild_tray_menu();
        }
    }
);

impl AppController {
    fn build_menu(&self) -> Retained<NSMenu> {
        let mtm = self.ivars().mtm;
        let menu = NSMenu::new(mtm);
        let target: &AnyObject = self.as_ref();
        let borrow = self.ivars().inner.borrow();
        let Some(inner) = borrow.as_ref() else {
            return menu;
        };

        add_menu_item(mtm, &menu, "About...", TAG_ABOUT, target, false);
        menu.addItem(&NSMenuItem::separatorItem(mtm));

        let opts = NSMenu::new(mtm);
        add_menu_item(mtm, &opts, "Stars", TAG_STARS, target, inner.show_stars);
        add_menu_item(mtm, &opts, "Garland", TAG_GARLAND, target, inner.show_garland);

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
        menu
    }

    fn rebuild_tray_menu(&self) {
        let menu = self.build_menu();
        if let Some(inner) = self.ivars().inner.borrow().as_ref() {
            inner._status_item.setMenu(Some(&menu));
        }
    }
}

struct TreeViewIvars {
    controller: Retained<AppController>,
}

define_class!(
    #[unsafe(super(NSImageView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = TreeViewIvars]
    struct TreeImageView;

    impl TreeImageView {
        #[unsafe(method(mouseDownCanMoveWindow))]
        fn mouse_down_can_move_window(&self) -> Bool {
            Bool::YES
        }

        #[unsafe(method(rightMouseUp:))]
        fn right_mouse_up(&self, event: &NSEvent) {
            let menu = self.ivars().controller.build_menu();
            NSMenu::popUpContextMenu_withEvent_forView(&menu, event, self);
        }
    }
);

pub fn run() {
    let mtm = MainThreadMarker::new().expect("main thread");
    let app = init_accessory_app(mtm);

    let scene = TreeScene::load();
    let w = scene.tree.width;
    let h = scene.tree.height;

    let show_stars = prefs::read_i32("tree.Stars").map_or(true, |v| v != 0);
    let show_garland = prefs::read_i32("tree.Garland").map_or(true, |v| v != 0);
    let trans_idx = prefs::read_i32("tree.TrVal").unwrap_or(1).clamp(0, 9) as u32;
    let on_top = prefs::read_i32("tree.OnTop").map_or(true, |v| v != 0);
    let startup = prefs::read_i32("tree.StartUp").map_or(false, |v| v != 0);

    let scr = primary_screen_rect(mtm);
    let init_x = prefs::read_i32("tree.Left")
        .map(|v| v as f64)
        .unwrap_or(scr.origin.x + scr.size.width - w as f64 - 40.0);
    let init_y = prefs::read_i32("tree.Top")
        .map(|v| v as f64)
        .unwrap_or(scr.origin.y + 60.0);

    let window = create_transparent_window(mtm, init_x, init_y, w as f64, h as f64, on_top, false);
    window.setMovableByWindowBackground(true);

    let status_item = create_status_item(&scene.tree, APP_NAME);

    let controller: Retained<AppController> = unsafe { msg_send![AppController::alloc(mtm), init] };

    let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(w as f64, h as f64));
    let image_view: Retained<TreeImageView> = unsafe {
        let this = TreeImageView::alloc(mtm).set_ivars(TreeViewIvars {
            controller: controller.clone(),
        });
        let init_iv: Option<Retained<TreeImageView>> = msg_send![super(this), initWithFrame: frame];
        init_iv.expect("initWithFrame")
    };
    let iv_super: Retained<NSImageView> = Retained::into_super(image_view);
    let view_ref: &NSView = iv_super.as_ref();
    window.setContentView(Some(view_ref));

    *controller.ivars().inner.borrow_mut() = Some(Inner {
        scene,
        canvas: RgbaImage::new_transparent(w, h),
        window: window.clone(),
        image_view: iv_super,
        _status_item: status_item,
        show_stars,
        show_garland,
        trans_idx,
        on_top,
        startup,
    });

    if let Some(inner) = controller.ivars().inner.borrow_mut().as_mut() {
        inner.render();
    }
    controller.rebuild_tray_menu();
    window.orderFrontRegardless();

    unsafe {
        let target: &AnyObject = controller.as_ref();
        let _timer = NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
            0.04,
            target,
            sel!(onTick:),
            None,
            true,
        );
    }

    app.run();
}
