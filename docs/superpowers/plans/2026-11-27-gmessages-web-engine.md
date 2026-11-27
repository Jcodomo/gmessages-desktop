# GMessages Desktop — Web Engine Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A lean Rust Windows app that shows Google Messages in an isolated, locked-down WebView2 window with tray, notifications and single-instance behaviour.

**Architecture:** `tao` event loop + one `wry` WebView. Pure logic (URL policy, paths, window state) lives in small modules with unit tests; `engine/web.rs` builds the webview; `shell/` owns window, tray and single-instance. An `Engine` trait boundary leaves room for a future native engine.

**Tech Stack:** Rust 1.100 (MSVC), wry 0.58, tao 0.38, tray-icon 0.27, webview2-com 0.39, windows 0.62, serde/serde_json, dirs 7.

**Spec:** `docs/design/2026-11-27-gmessages-web-engine-design.md`

## Global Constraints
- WebView2 user data dir: `%LOCALAPPDATA%\GMessagesDesktop\webview` — never a browser profile path.
- Start URL: `https://messages.google.com/web/conversations`.
- In-app hosts allowed: `messages.google.com`, `accounts.google.com`, plus `https` only.
- Other http(s) links the user clicks → system default browser; non-http(s) schemes → blocked.
- Notification permission auto-allowed only for origin `https://messages.google.com`.
- Windows subsystem binary (no console window in release).

## Review Focus
- Lookalike hosts (`messages.google.com.evil.com`, `evilmessages.google.com`) must be treated as external, not in-app.
- `http://messages.google.com` (no TLS) must not load in-app.
- Corrupt / missing `window.json` must fall back to default size, not crash.
- Launching a second copy must focus the first window and exit, not open a second profile (WebView2 locks the data dir).
- Closing the window hides to tray; Quit from tray actually exits.

---

### Task 1: Scaffold + URL policy
**Files:** Create `Cargo.toml`, `src/main.rs`, `src/policy.rs`
**Produces:** `enum NavDecision { InApp, External, Block }`; `fn decide(url: &str) -> NavDecision`; `const START_URL: &str`.
- [ ] Tests in `policy.rs`: messages/accounts https → InApp; `http://messages.google.com` → Block; `https://messages.google.com.evil.com/` → External; `https://example.com` → External; `javascript:alert(1)` / `file:///c:/` → Block; `about:blank` → InApp (WebView2 internal).
- [ ] `cargo test` fails, implement with `url` crate host compare (exact match), pass, commit.

### Task 2: Paths + window state
**Files:** Create `src/state.rs`
**Produces:** `fn app_dir() -> PathBuf`, `fn webview_dir() -> PathBuf`; `struct WindowState { width: u32, height: u32, x: Option<i32>, y: Option<i32>, maximized: bool }` with `Default` (1100×780), `fn load(path) -> WindowState`, `fn save(&self, path) -> io::Result<()>`.
- [ ] Tests: roundtrip save/load in temp dir; garbage file → Default; missing file → Default; webview_dir ends with `GMessagesDesktop\webview`.
- [ ] Implement, pass, commit.

### Task 3: Web engine
**Files:** Create `src/engine/mod.rs` (`trait Engine { fn reload(&self); }`), `src/engine/web.rs`
**Consumes:** `policy::decide`, `state::webview_dir`.
**Produces:** `fn build(window: &tao::window::Window) -> wry::Result<WebEngine>`.
- WebContext with `webview_dir()`; navigation handler uses `decide` (External → `open::that`-style ShellExecute, return false); new-window handler same policy (InApp → load in same view).
- WebView2 `PermissionRequested` handler via webview2-com: allow Notifications for messages origin, deny others.
- [ ] Verify: `cargo build` succeeds; app opens Messages pairing page.

### Task 4: Shell — tray, close-to-tray, single instance, state persistence
**Files:** Create `src/shell/tray.rs`, `src/shell/single.rs`; modify `src/main.rs`
- Tray menu: Show, Reload, Quit. Left-click tray → show/focus.
- Close request → hide window. Quit → save state, exit.
- Named mutex `Local\GMessagesDesktop.Single`; if held, find window by title "Google Messages", restore+focus, exit.
- Save WindowState on Quit and on move/resize debounce-free (on exit only is acceptable).
- [ ] Verify: second launch focuses first; close hides; Quit exits.

### Task 5: Release build + manual test
- [ ] `cargo build --release`; `#![windows_subsystem = "windows"]` for release; app icon embedded.
- [ ] Manual: launch, pairing QR visible, external link opens in default browser, profile folder exists under LOCALAPPDATA.
