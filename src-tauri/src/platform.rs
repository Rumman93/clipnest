use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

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

pub fn running_in_snap() -> bool {
    std::env::var_os("SNAP").is_some()
}

pub fn active_window() -> ActiveWindow {
    // The Snap build intentionally runs through XWayland. Calling compositor-
    // specific Wayland tools from a strict sandbox is unreliable and can invoke
    // portal APIs that are unavailable to background clipboard managers.
    if running_in_snap() {
        return x11_window().unwrap_or_else(fallback_window);
    }

    if let Some(window) = hyprland_window() {
        return window;
    }
    if let Some(window) = sway_window() {
        return window;
    }
    if let Some(window) = x11_window() {
        return window;
    }
    fallback_window()
}

fn fallback_window() -> ActiveWindow {
    ActiveWindow {
        app: std::env::var("XDG_CURRENT_DESKTOP").ok(),
        title: None,
    }
}

pub fn backend_name() -> String {
    if running_in_snap() {
        "X11 compatibility mode (Snap)".into()
    } else if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Wayland".into());
        format!("Wayland ({desktop})")
    } else if std::env::var_os("DISPLAY").is_some() {
        "X11".into()
    } else {
        "Unknown display server".into()
    }
}

/// Read plain text through X11 for the strictly confined Snap build.
pub fn read_text_clipboard() -> Option<String> {
    let bytes = output_bytes("xclip", &["-selection", "clipboard", "-o"])?;
    String::from_utf8(bytes).ok()
}

/// Write plain text through X11 for the strictly confined Snap build.
pub fn write_text_clipboard(content: &str) -> bool {
    pipe_bytes(
        "xclip",
        &["-selection", "clipboard", "-in"],
        content.as_bytes(),
    )
}

pub fn clear_clipboard() -> bool {
    pipe_bytes("xclip", &["-selection", "clipboard", "-in"], &[])
}

/// Read a PNG image from the X11 clipboard and convert it to RGBA pixels.
pub fn read_image_clipboard() -> Option<(Vec<u8>, u32, u32)> {
    let targets = clipboard_targets()?;
    if !targets.iter().any(|target| target.eq_ignore_ascii_case("image/png")) {
        return None;
    }

    let bytes = output_bytes(
        "xclip",
        &["-selection", "clipboard", "-target", "image/png", "-o"],
    )?;
    let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .ok()?
        .to_rgba8();
    let (width, height) = image.dimensions();
    Some((image.into_raw(), width, height))
}

pub fn write_image_path(path: &Path) -> bool {
    let Ok(bytes) = fs::read(path) else {
        return false;
    };
    pipe_bytes(
        "xclip",
        &["-selection", "clipboard", "-target", "image/png", "-in"],
        &bytes,
    )
}

/// Best-effort rich clipboard access using standard Linux session tools.
/// The Snap build always uses X11/XWayland to avoid unsupported background
/// Wayland clipboard and portal operations.
pub fn read_special_clipboard(
    capture_files: bool,
    capture_rich_text: bool,
) -> Option<SpecialClipboard> {
    if !capture_files && !capture_rich_text {
        return None;
    }
    let targets = clipboard_targets()?;
    let candidates = [
        (
            capture_files,
            "file",
            ["text/uri-list", "x-special/gnome-copied-files"].as_slice(),
        ),
        (capture_rich_text, "html", ["text/html"].as_slice()),
        (
            capture_rich_text,
            "rtf",
            ["text/rtf", "application/rtf", "text/richtext"].as_slice(),
        ),
    ];
    for (enabled, kind, mimes) in candidates {
        if !enabled {
            continue;
        }
        for mime in mimes {
            if targets.iter().any(|value| value.eq_ignore_ascii_case(mime)) {
                if let Some(content) = read_clipboard_mime(mime) {
                    if !content.trim().is_empty() && content.len() <= 4 * 1024 * 1024 {
                        return Some(SpecialClipboard {
                            kind: kind.into(),
                            content,
                        });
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

    if running_in_snap() || std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return pipe_bytes(
            "xclip",
            &["-selection", "clipboard", "-target", mime, "-in"],
            content.as_bytes(),
        );
    }

    pipe_bytes("wl-copy", &["--type", mime], content.as_bytes())
}

fn clipboard_targets() -> Option<Vec<String>> {
    let raw = if running_in_snap() || std::env::var_os("WAYLAND_DISPLAY").is_none() {
        output(
            "xclip",
            &["-selection", "clipboard", "-target", "TARGETS", "-o"],
        )?
    } else {
        output("wl-paste", &["--list-types"])?
    };
    Some(
        raw.lines()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect(),
    )
}

fn read_clipboard_mime(mime: &str) -> Option<String> {
    if running_in_snap() || std::env::var_os("WAYLAND_DISPLAY").is_none() {
        output(
            "xclip",
            &["-selection", "clipboard", "-target", mime, "-o"],
        )
    } else {
        output("wl-paste", &["--no-newline", "--type", mime])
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
        app: value
            .get("class")
            .and_then(Value::as_str)
            .map(str::to_string),
        title: value
            .get("title")
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}

fn sway_window() -> Option<ActiveWindow> {
    let raw = output("swaymsg", &["-t", "get_tree", "-r"])?;
    let value: Value = serde_json::from_str(&raw).ok()?;
    find_focused(&value)
}

fn find_focused(value: &Value) -> Option<ActiveWindow> {
    if value
        .get("focused")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return Some(ActiveWindow {
            app: value
                .get("app_id")
                .and_then(Value::as_str)
                .or_else(|| {
                    value
                        .pointer("/window_properties/class")
                        .and_then(Value::as_str)
                })
                .map(str::to_string),
            title: value
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_string),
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
    let bytes = output_bytes(program, args)?;
    String::from_utf8(bytes).ok()
}

fn output_bytes(program: &str, args: &[&str]) -> Option<Vec<u8>> {
    let output = Command::new(program)
        .args(args)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(output.stdout)
}

fn pipe_bytes(program: &str, args: &[&str], content: &[u8]) -> bool {
    let Ok(mut child) = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let wrote = child
        .stdin
        .as_mut()
        .is_some_and(|stdin| stdin.write_all(content).is_ok());
    wrote && child.wait().is_ok_and(|status| status.success())
}
