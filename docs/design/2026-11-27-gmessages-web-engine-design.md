# GMessages desktop — web engine (design, approved 2026-11-27)

## Intent
A fast, lean Windows desktop app in Rust for Google Messages that never touches the
user's browsers (Chrome/Edge profiles, cookies, extensions). Long-term goal is a fully
native protocol client; this web engine ships first and stays as the fallback.

## Goals
- Opens messages.google.com in its own window, quick startup, small binary.
- Isolated WebView2 profile in `%LOCALAPPDATA%\GMessagesDesktop\webview`.
- Navigation locked to messages.google.com + Google sign-in hosts needed for pairing.
- Notifications, tray icon, close-to-tray, remembered window size, single instance.
- App shell (window/tray/settings) separate from the engine so a native engine can be added.

## Non-goals
Native protocol engine, installer, macOS/Linux builds.

## Anti-goals
Sharing any data with the user's installed browsers; loading arbitrary sites in-app.

## Approaches considered
- **wry + tao directly (chosen):** same engine as Tauri, minimal framework, smaller/faster.
- Full Tauri: extra bridge/installer machinery not needed here.
- Native protocol (libgm port / sidecar): deferred; this engine is the fallback.

## Builder's calls
- Clicked external links open in the system default browser (only on click); everything
  else non-allowlisted is blocked. (User may switch to block-only.)
- Notification permission is auto-granted only for the messages.google.com origin.
