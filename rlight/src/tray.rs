use crate::win;
use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use rlight::{
    engine::Engine,
    i18n::{Lang, Text},
};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

pub fn window_handle(cc: &eframe::CreationContext<'_>) -> isize {
    match cc.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
        _ => 0,
    }
}

pub struct Tray {
    _icon: TrayIcon,
    open: MenuItem,
    quit: MenuItem,
}

impl Tray {
    pub fn set_language(&self, lang: Lang) {
        self.open.set_text(lang.tr(Text::Open));
        self.quit.set_text(lang.tr(Text::Quit));
    }
}

pub fn build(ctx: &egui::Context, hwnd: isize, engine: Engine, lang: Lang) -> Tray {
    let menu = Menu::new();
    let open = MenuItem::new(lang.tr(Text::Open), true, None);
    let quit = MenuItem::new(lang.tr(Text::Quit), true, None);
    menu.append(&open).expect("меню");
    menu.append(&quit).expect("меню");

    // Приховане вікно не викликає update(), тому події трею обробляємо тут.
    let (open_id, quit_id) = (open.id().clone(), quit.id().clone());
    let repaint = ctx.clone();
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        if e.id == open_id {
            win::show(hwnd);
            repaint.request_repaint();
        } else if e.id == quit_id {
            engine.shutdown();
            std::process::exit(0);
        }
    }));
    let repaint = ctx.clone();
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if let TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } = e {
            win::show(hwnd);
            repaint.request_repaint();
        }
    }));

    let icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip(win::TITLE)
        .with_icon(Icon::from_rgba(crate::app::LOGO.to_vec(), 64, 64).expect("іконка"))
        .build()
        .expect("не вдалося створити значок у треї");
    Tray { _icon: icon, open, quit }
}
