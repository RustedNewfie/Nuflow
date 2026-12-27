#[cfg(target_os = "macos")]
use eframe::egui;
#[cfg(target_os = "macos")]
use std::sync::{
    mpsc::{self, Receiver, Sender},
    Arc, Mutex, OnceLock,
};

#[cfg(target_os = "macos")]
pub enum MenuAction {
    About,
    Settings,
}

#[cfg(target_os = "macos")]
pub struct NativeMenu {
    _menu: muda::Menu,
    about_id: muda::MenuId,
    settings_id: muda::MenuId,
    rx: Receiver<muda::MenuEvent>,
}

#[cfg(target_os = "macos")]
impl NativeMenu {
    pub fn poll_actions(&self) -> Vec<MenuAction> {
        let mut actions = Vec::new();
        while let Ok(event) = self.rx.try_recv() {
            if event.id == self.about_id {
                actions.push(MenuAction::About);
            } else if event.id == self.settings_id {
                actions.push(MenuAction::Settings);
            }
        }
        actions
    }
}

#[cfg(target_os = "macos")]
pub fn setup_macos_menu(ctx: &egui::Context, tr: &crate::i18n::Translations) -> Option<NativeMenu> {
    use muda::{
        accelerator::{Accelerator, Code, Modifiers},
        Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu,
    };

    let menu = Menu::new();
    let app_submenu = Submenu::new("Nuflow - EPUB Optimizer", true);
    let about_item = MenuItem::new(tr.menu_about, true, None);
    let about_id = about_item.id().clone();
    let settings_accel = Accelerator::new(Some(Modifiers::SUPER), Code::Comma);
    let settings_item = MenuItem::new(tr.menu_settings, true, Some(settings_accel));
    let settings_id = settings_item.id().clone();

    for (name, res) in [
        ("about", app_submenu.append(&about_item)),
        (
            "sep_about",
            app_submenu.append(&PredefinedMenuItem::separator()),
        ),
        ("settings", app_submenu.append(&settings_item)),
        (
            "sep_settings",
            app_submenu.append(&PredefinedMenuItem::separator()),
        ),
        (
            "services",
            app_submenu.append(&PredefinedMenuItem::services(None)),
        ),
        (
            "sep_services",
            app_submenu.append(&PredefinedMenuItem::separator()),
        ),
        (
            "hide",
            app_submenu.append(&PredefinedMenuItem::hide(Some(tr.menu_hide))),
        ),
        (
            "hide_others",
            app_submenu.append(&PredefinedMenuItem::hide_others(None)),
        ),
        (
            "show_all",
            app_submenu.append(&PredefinedMenuItem::show_all(None)),
        ),
        (
            "sep_quit",
            app_submenu.append(&PredefinedMenuItem::separator()),
        ),
        (
            "quit",
            app_submenu.append(&PredefinedMenuItem::quit(Some(tr.menu_quit))),
        ),
    ] {
        if let Err(err) = res {
            eprintln!("macOS menu: failed to append '{name}': {err}");
        }
    }

    let edit_submenu = Submenu::with_items(
        tr.menu_edit,
        true,
        &[
            &PredefinedMenuItem::cut(None),
            &PredefinedMenuItem::copy(None),
            &PredefinedMenuItem::paste(None),
            &PredefinedMenuItem::select_all(None),
        ],
    )
    .ok();

    let window_submenu = Submenu::with_items(
        tr.menu_window,
        true,
        &[
            &PredefinedMenuItem::minimize(None),
            &PredefinedMenuItem::close_window(None),
        ],
    )
    .ok();

    if let Err(err) = menu.append(&app_submenu) {
        eprintln!("macOS menu: failed to append app submenu: {err}");
    }
    if let Some(edit) = edit_submenu {
        if let Err(err) = menu.append(&edit) {
            eprintln!("macOS menu: failed to append edit submenu: {err}");
        }
    }
    if let Some(win) = window_submenu {
        if let Err(err) = menu.append(&win) {
            eprintln!("macOS menu: failed to append window submenu: {err}");
        }
    }

    menu.init_for_nsapp();

    static MENU_TARGET: OnceLock<Mutex<(Sender<muda::MenuEvent>, egui::Context)>> = OnceLock::new();
    let (tx, rx) = mpsc::channel();
    let egui_ctx = ctx.clone();
    if let Some(slot) = MENU_TARGET.get() {
        if let Ok(mut guard) = slot.lock() {
            *guard = (tx, egui_ctx);
        }
    } else {
        let slot = MENU_TARGET.get_or_init(|| Mutex::new((tx, egui_ctx)));
        // Safe if set_event_handler returns () or Result in muda 0.22 without assuming its error type.
        let _ = MenuEvent::set_event_handler(Some(Arc::new(move |event| {
            if let Ok(guard) = slot.lock() {
                let _ = guard.0.send(event);
                guard.1.request_repaint();
            }
        })));
    }

    Some(NativeMenu {
        _menu: menu,
        about_id,
        settings_id,
        rx,
    })
}
