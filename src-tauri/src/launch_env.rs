//! Linux: what GTK and WebKitGTK must find in the environment, before any code of this app runs.
//!
//! **No accelerated compositing.** With it, the overlay's captions are drawn on a composited layer
//! whose alpha comes out as zero, so a transparent window shows nothing at all: seen on Ubuntu
//! 24.04 (GNOME, X11, WebKitGTK 2.52) without a graphics processor (docs/linux.md). The operator
//! window loses nothing it needs: it has no animation heavy enough to want the GPU.
//!
//! **X11 first, also on a Wayland desktop**, where that is XWayland. An app that speaks Wayland
//! may not say where its window goes or what it stays in front of: KDE's compositor puts a focused
//! full-screen slide in front of the captions and GNOME's puts any window there, and both bring
//! them back in the middle of the screen, with the keyboard, each time they are shown (issue
//! #314). XWayland lets the overlay do all it does on X11 (`overlay/linux_impl.rs`). Without it,
//! GTK goes on to Wayland.
//!
//! Setting these from `run` is too late: WebKit has read its own by then, and the overlay stayed
//! blank although its web processes inherited it. So the app starts itself again, once, with them
//! in its environment: `exec` replaces this process, keeping its id and arguments, before any
//! window or thread exists. If that fails, the app carries on as it is. One the user has set is
//! left alone, so `GDK_BACKEND=wayland` still gives a Wayland window.

use std::ffi::OsString;
use std::os::unix::process::CommandExt;
use std::process::Command;

const WEBKIT_COMPOSITING: &str = "WEBKIT_DISABLE_COMPOSITING_MODE";
/// The display servers GTK tries, in order.
const GDK_BACKEND: &str = "GDK_BACKEND";
const X11_FIRST: &str = "x11,wayland";

/// Whether the desktop is a Wayland one, whatever this app's own windows use.
pub fn on_wayland() -> bool {
    is_wayland(|name| std::env::var_os(name))
}

fn is_wayland(get: impl Fn(&str) -> Option<OsString>) -> bool {
    get("WAYLAND_DISPLAY").is_some_and(|name| !name.is_empty())
}

/// What is to be added to an environment, read with `get`.
fn missing(get: impl Fn(&str) -> Option<OsString>) -> Vec<(&'static str, &'static str)> {
    let mut add = Vec::new();
    if get(WEBKIT_COMPOSITING).is_none() {
        add.push((WEBKIT_COMPOSITING, "1"));
    }
    // An empty one would leave GTK without any display server at all.
    if get(GDK_BACKEND).is_none_or(|value| value.is_empty()) && is_wayland(&get) {
        add.push((GDK_BACKEND, X11_FIRST));
    }
    add
}

/// Start the app again with what is missing, if anything is.
pub fn complete() {
    let add = missing(|name| std::env::var_os(name));
    if add.is_empty() {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let mut args = std::env::args_os();
    let mut command = Command::new(exe);
    if let Some(arg0) = args.next() {
        command.arg0(arg0);
    }
    let error = command.args(args).envs(add.iter().copied()).exec();
    eprintln!("could not restart with {add:?} in the environment: {error}");
}

/// Take them out again for another program: a browser may well use WebKit or GTK itself.
pub fn leave_out(command: &mut Command) {
    command.env_remove(WEBKIT_COMPOSITING);
    if std::env::var_os(GDK_BACKEND).is_some_and(|value| value == X11_FIRST) {
        command.env_remove(GDK_BACKEND);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn added(environment: &[(&str, &str)]) -> Vec<(&'static str, &'static str)> {
        missing(|name| {
            environment
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(value))
        })
    }

    #[test]
    fn an_x11_desktop_only_has_compositing_turned_off() {
        let webkit = [(WEBKIT_COMPOSITING, "1")];
        assert_eq!(added(&[("DISPLAY", ":0")]), webkit);
        assert_eq!(added(&[("WAYLAND_DISPLAY", "")]), webkit);
    }

    #[test]
    fn a_wayland_desktop_is_asked_for_x11_first() {
        assert_eq!(
            added(&[("WAYLAND_DISPLAY", "wayland-0")]),
            [(WEBKIT_COMPOSITING, "1"), (GDK_BACKEND, X11_FIRST)]
        );
    }

    /// The user's own choice stands, and the app that has started again adds nothing more.
    #[test]
    fn what_is_set_is_left_alone() {
        let wayland = ("WAYLAND_DISPLAY", "wayland-0");
        assert_eq!(
            added(&[wayland, (GDK_BACKEND, "wayland")]),
            [(WEBKIT_COMPOSITING, "1")]
        );
        assert_eq!(
            added(&[wayland, (WEBKIT_COMPOSITING, "0")]),
            [(GDK_BACKEND, X11_FIRST)]
        );
        assert_eq!(
            added(&[wayland, (WEBKIT_COMPOSITING, "1"), (GDK_BACKEND, "")]),
            [(GDK_BACKEND, X11_FIRST)]
        );
        let mut again = vec![wayland];
        again.extend(added(&again));
        assert!(added(&again).is_empty());
    }
}
