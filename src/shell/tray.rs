//! Tray icon with Show / Reload / Quit.

use tao::event_loop::EventLoopProxy;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Debug, Clone, Copy)]
pub enum TrayCmd {
    Show,
    Reload,
    Quit,
}

pub struct Tray {
    icon: TrayIcon,
    badged: bool,
}

fn make_icon(badge: bool) -> Icon {
    Icon::from_rgba(super::icon::rgba(32, badge), 32, 32).expect("valid icon")
}

impl Tray {
    pub fn new(proxy: EventLoopProxy<crate::UserEvent>) -> tray_icon::Result<Self> {
        let menu = Menu::new();
        let _ = menu.append_items(&[
            &MenuItem::with_id("show", "Show", true, None),
            &MenuItem::with_id("reload", "Reload", true, None),
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id("quit", "Quit", true, None),
        ]);

        let p = proxy.clone();
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
            let cmd = match e.id.as_ref() {
                "show" => TrayCmd::Show,
                "reload" => TrayCmd::Reload,
                "quit" => TrayCmd::Quit,
                _ => return,
            };
            let _ = p.send_event(crate::UserEvent::Tray(cmd));
        })));
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                let _ = proxy.send_event(crate::UserEvent::Tray(TrayCmd::Show));
            }
        }));

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip(super::WINDOW_TITLE)
            .with_icon(make_icon(false))
            .build()?;
        Ok(Self { icon, badged: false })
    }

    /// Reflect the page title (e.g. "(3) Messages") in tooltip + badge.
    pub fn set_title(&mut self, title: &str) {
        let unread = crate::unread_from_title(title);
        let tip = match unread {
            Some(n) => format!("{} — {n} unread", super::WINDOW_TITLE),
            None => super::WINDOW_TITLE.to_string(),
        };
        let _ = self.icon.set_tooltip(Some(tip));
        let badge = unread.is_some();
        if badge != self.badged {
            let _ = self.icon.set_icon(Some(make_icon(badge)));
            self.badged = badge;
        }
    }
}
