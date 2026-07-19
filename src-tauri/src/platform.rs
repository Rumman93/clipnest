use serde_json::Value;
use std::{io::Write, process::{Command, Stdio}};

#[derive(Debug, Clone, Default)]
pub struct ActiveWindow {
    pub app: Option<String>,
    pub title: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SpecialClipboard {
    pub kind: String,
    pub content: String,
}

pub fn active_window() -> ActiveWindow {
    if let Some(window) = hyprland_window() {
        return window;
    }
    if let Some(window) = sway_window() {
        return window;
    }
    if let Some(window) = x11_window() {
        return window;
    }
    ActiveWindow {
        app: std::env::var("XDG_CURRENT_DESKTOP").ok(),
        title: None,
    }
}

pub fn backend_name() -> String {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Wayland".into());
        format!("Wayland ({desktop})")
    } else if std::env::var_os("DISPLAY").is_some() {
        "X11".into()
    } else {
        "Unknown display server".into()
    }
}

/// Best-effort rich clipboard access using standard Linux session tools.
/// The main text/image path uses Tauri's clipboard plugin; this supplements it
/// with file URI lists, HTML and RTF without requiring compositor-specific APIs.
pub fn read_special_clipboard(capture_files: bool, capture_rich_text: bool) -> Option<SpecialClipboard> {
    if !capture_files && !capture_rich_text {
        return None;
    }
    let targets = clipboard_targets()?;
    let candidates = [
        (capture_files, "file", ["text/uri-list", "x-special/gnome-copied-files"].as_slice()),
        (capture_rich_text, "html", ["text/html"].as_slice()),
        (capture_rich_text, "rtf", ["text/rtf", "application/rtf", "text/richtext"].as_slice()),
    ];
    for (enabled, kind, mimes) in candidates {
        if !enabled { continue; }
        for mime in mimes {
            if targets.iter().any(|value| value.eq_ignore_ascii_case(mime)) {
                if let Some(content) = read_clipboard_mime(mime) {
                    if !content.trim().is_empty() && content.len() <= 4 * 1024 * 1024 {
                        return Some(SpecialClipboard { kind: kind.into(), content });
                    }
                }
            }
        }
    }
    None
}

pub fn write_special_clipboard(kind: &str, content: &str) -> bool {
    let mime = match kind {
        "file" => "text/uri-list",
        "html" => "text/html",
        "rtf" => "text/rtf",
        _ => return false,
    };
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return pipe_to("wl-copy", &["--type", mime], content);
    }
    if std::env::var_os("DISPLAY").is_some() {
        return pipe_to("xclip", &["-selection", "clipboard", "-t", mime, "-i"], content);
    }
    false
}

fn clipboard_targets() -> Option<Vec<String>> {
    let raw = if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        output("wl-paste", &["--list-types"])?
    } else if std::env::var_os("DISPLAY").is_some() {
        output("xclip", &["-selection", "clipboard", "-t", "TARGETS", "-o"])?
    } else {
        return None;
    };
    Some(raw.lines().map(|line| line.trim().to_string()).filter(|line| !line.is_empty()).collect())
}

fn read_clipboard_mime(mime: &str) -> Option<String> {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        output("wl-paste", &["--no-newline", "--type", mime])
    } else if std::env::var_os("DISPLAY").is_some() {
        output("xclip", &["-selection", "clipboard", "-t", mime, "-o"])
    } else {
        None
    }
}

fn x11_window() -> Option<ActiveWindow> {
    let id = output("xdotool", &["getactivewindow"])?;
    let app = output("xdotool", &["getwindowclassname", id.trim()]);
    let title = output("xdotool", &["getwindowname", id.trim()]);
    Some(ActiveWindow { app, title })
}

fn hyprland_window() -> Option<ActiveWindow> {
    let raw = output("hyprctl", &["activewindow", "-j"])?;
    let value: Value = serde_json::from_str(&raw).ok()?;
    Some(ActiveWindow {
        app: value.get("class").and_then(Value::as_str).map(str::to_string),
        title: value.get("title").and_then(Value::as_str).map(str::to_string),
    })
}

fn sway_window() -> Option<ActiveWindow> {
    let raw = output("swaymsg", &["-t", "get_tree", "-r"])?;
    let value: Value = serde_json::from_str(&raw).ok()?;
    find_focused(&value)
}

fn find_focused(value: &Value) -> Option<ActiveWindow> {
    if value.get("focused").and_then(Value::as_bool).unwrap_or(false) {
        return Some(ActiveWindow {
            app: value
                .get("app_id")
                .and_then(Value::as_str)
                .or_else(|| value.pointer("/window_properties/class").and_then(Value::as_str))
                .map(str::to_string),
            title: value.get("name").and_then(Value::as_str).map(str::to_string),
        });
    }
    for key in ["nodes", "floating_nodes"] {
        if let Some(nodes) = value.get(key).and_then(Value::as_array) {
            for node in nodes {
                if let Some(found) = find_focused(node) {
                    return Some(found);
                }
            }
        }
    }
    None
}

fn output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() { return None; }
    String::from_utf8(output.stdout).ok()
}

fn pipe_to(program: &str, args: &[&str], content: &str) -> bool {
    let Ok(mut child) = Command::new(program).args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { return false };
    let wrote = child.stdin.as_mut().is_some_and(|stdin| stdin.write_all(content.as_bytes()).is_ok());
    wrote && child.wait().is_ok_and(|status| status.success())
}
