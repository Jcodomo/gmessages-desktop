# gmessages-desktop

A small, fast Windows app for Google Messages, written in Rust (`wry` + `tao`, WebView2).
It runs Messages in its own private profile and never touches Chrome, Edge or any other
browser profile you have installed.

## Features
- Opens `messages.google.com` in its own window (~1 MB program, starts in a fraction of a second)
- Private WebView2 profile, separate from all your browsers
- Locked down: only Google Messages and Google sign-in load inside the app.
  Links you click in a conversation open in your default browser; nothing else is
  allowed to navigate away or launch a browser on its own
- No passkeys: the app hides passkey support, so Google sign-in uses your password or phone prompt
- Notifications for new texts; tray icon with an unread dot and count
- Closing the window keeps it in the tray (right-click → Show / Reload / Quit)
- Only one copy runs; launching again brings the window back
- Window size and position remembered

## Portable mode
If a folder named `data` sits next to `GMessages.exe`, the app keeps its profile and
settings there instead of in `%LOCALAPPDATA%\GMessagesDesktop`. Copy the whole folder
to move it, sign-in included.

## Build
Needs Rust. The repo pins the GNU toolchain (`rust-toolchain.toml`), so the Visual
Studio build tools are not required.

```powershell
.\build.ps1
```

This writes `dist\GMessages.exe` and `dist\WebView2Loader.dll`; keep the DLL next to the exe.
Run the tests with `cargo test`.

## Reset
Delete `%LOCALAPPDATA%\GMessagesDesktop` (or the `data` folder in portable mode).

## Roadmap
A native protocol engine (no web page) is planned; the app's shell is already split from
the web engine so it can slot in, with the web engine kept as the fallback.
