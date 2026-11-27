#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
mod policy;
mod shell;
mod state;

use engine::{Engine, EngineEvent};
use shell::tray::{Tray, TrayCmd};
use state::WindowState;
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Icon, WindowBuilder},
};
use wry::WebContext;

#[derive(Debug, Clone)]
pub enum UserEvent {
    Engine(EngineEvent),
    Tray(TrayCmd),
}

/// "(3) Messages" → Some(3). Anything else → None.
pub fn unread_from_title(title: &str) -> Option<u32> {
    let rest = title.trim_start().strip_prefix('(')?;
    let (n, _) = rest.split_once(')')?;
    n.trim().parse().ok().filter(|&n| n > 0)
}

fn main() {
    let Some(_guard) = shell::single_instance() else { return };

    let state_path = state::window_state_path();
    let saved = WindowState::load(&state_path);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title(shell::WINDOW_TITLE)
        .with_inner_size(LogicalSize::new(saved.width, saved.height))
        .with_min_inner_size(LogicalSize::new(400, 300))
        .with_maximized(saved.maximized)
        .with_window_icon(Icon::from_rgba(shell::icon::rgba(64, false), 64, 64).ok());
    if let (Some(x), Some(y)) = (saved.x, saved.y) {
        wb = wb.with_position(PhysicalPosition::new(x, y));
    }
    let window = wb.build(&event_loop).expect("create window");

    let _ = std::fs::create_dir_all(state::webview_dir());
    let mut ctx = WebContext::new(Some(state::webview_dir()));
    let engine = engine::web::build(&window, &mut ctx, proxy.clone()).expect("create webview");
    let mut tray = Tray::new(proxy).ok();

    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        // Keep the web context alive as long as the loop.
        let _ = &ctx;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                if tray.is_some() {
                    window.set_visible(false);
                } else {
                    save_state(&window, &state_path);
                    *flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(UserEvent::Tray(cmd)) => match cmd {
                TrayCmd::Show => {
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_focus();
                }
                TrayCmd::Reload => engine.reload(),
                TrayCmd::Quit => {
                    save_state(&window, &state_path);
                    tray.take();
                    *flow = ControlFlow::Exit;
                }
            },
            Event::UserEvent(UserEvent::Engine(EngineEvent::Load(url))) => engine.load(&url),
            Event::UserEvent(UserEvent::Engine(EngineEvent::Title(t))) => {
                if let Some(tr) = tray.as_mut() {
                    tr.set_title(&t);
                }
            }
            _ => {}
        }
    });
}

fn save_state(window: &tao::window::Window, path: &std::path::Path) {
    let scale = window.scale_factor();
    let maximized = window.is_maximized();
    let mut s = WindowState::load(path);
    s.maximized = maximized;
    if !maximized && !window.is_minimized() {
        let size = window.inner_size().to_logical::<u32>(scale);
        s.width = size.width;
        s.height = size.height;
        if let Ok(p) = window.outer_position() {
            s.x = Some(p.x);
            s.y = Some(p.y);
        }
    }
    let _ = s.save(path);
}

#[cfg(test)]
mod tests {
    use super::unread_from_title;

    #[test]
    fn unread_parsing() {
        assert_eq!(unread_from_title("(3) Messages"), Some(3));
        assert_eq!(unread_from_title("(12) Messages for web"), Some(12));
        assert_eq!(unread_from_title("Messages"), None);
        assert_eq!(unread_from_title("(0) Messages"), None);
        assert_eq!(unread_from_title("(x) Messages"), None);
    }
}
