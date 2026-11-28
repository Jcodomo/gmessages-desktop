//! Web engine: messages.google.com in a private, locked-down WebView2.

use super::{Engine, EngineEvent};
use crate::policy::{self, NavDecision};
use crate::shell::open_external;
use tao::{event_loop::EventLoopProxy, window::Window};
use wry::{NewWindowResponse, PermissionKind, PermissionResponse, WebContext, WebView, WebViewBuilder};

const NO_PASSKEY_JS: &str = include_str!("no_passkey.js");

pub struct WebEngine {
    view: WebView,
}

impl Engine for WebEngine {
    fn reload(&self) {
        let _ = self.view.reload();
    }
    fn load(&self, url: &str) {
        if policy::decide(url) == NavDecision::InApp {
            let _ = self.view.load_url(url);
        }
    }
}

pub fn build(
    window: &Window,
    ctx: &mut WebContext,
    proxy: EventLoopProxy<crate::UserEvent>,
) -> wry::Result<WebEngine> {
    let title_proxy = proxy.clone();
    let view = WebViewBuilder::new_with_web_context(ctx)
        .with_url(policy::START_URL)
        // No passkeys: Google sign-in falls back to password / phone prompt.
        .with_initialization_script(NO_PASSKEY_JS)
        // Page-driven navigation: only allowed hosts; never auto-open a browser.
        .with_navigation_handler(|url| policy::decide(&url) == NavDecision::InApp)
        // target=_blank / window.open — this is what a clicked link in a text does.
        .with_new_window_req_handler(move |url, _features| {
            match policy::decide(&url) {
                NavDecision::InApp => {
                    let _ = proxy.send_event(crate::UserEvent::Engine(EngineEvent::Load(url)));
                }
                NavDecision::External => open_external(&url),
                NavDecision::Block => {}
            }
            NewWindowResponse::Deny
        })
        .with_document_title_changed_handler(move |title| {
            let _ = title_proxy.send_event(crate::UserEvent::Engine(EngineEvent::Title(title)));
        })
        // Navigation is locked to Messages + Google sign-in, so this only ever
        // applies to those pages.
        .with_permission_handler(|kind| match kind {
            PermissionKind::Notifications | PermissionKind::ClipboardRead => PermissionResponse::Allow,
            // Voice messages / attachments: let WebView2 ask.
            PermissionKind::Microphone | PermissionKind::Camera => PermissionResponse::Default,
            _ => PermissionResponse::Deny,
        })
        .with_clipboard(true)
        .with_devtools(cfg!(debug_assertions))
        .build(window)?;
    Ok(WebEngine { view })
}
