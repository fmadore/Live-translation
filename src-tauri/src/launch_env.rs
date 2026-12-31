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
use std::path::{Path, PathBuf};
use std::process::Command;

const WEBKIT_COMPOSITING: &str = "WEBKIT_DISABLE_COMPOSITING_MODE";
/// The display servers GTK tries, in order.
const GDK_BACKEND: &str = "GDK_BACKEND";
const X11_FIRST: &str = "x11,wayland";

/// Variables the AppImage runtime sets for itself that no external program should inherit.
const APPIMAGE_VARS: [&str; 4] = ["APPDIR", "APPIMAGE", "ARGV0", "OWD"];

/// Colon-separated path lists the AppImage launcher may prepend its mount directory to.
const APPIMAGE_PATH_LISTS: [&str; 8] = [
    "LD_LIBRARY_PATH",
    "GTK_PATH",
    "XDG_DATA_DIRS",
    "GST_PLUGIN_SYSTEM_PATH",
    "GST_PLUGIN_SYSTEM_PATH_1_0",
    "PATH",
    "QT_PLUGIN_PATH",
    "QML2_IMPORT_PATH",
];

/// Single-path variables the AppImage launcher may point into its mount directory.
const APPIMAGE_PATHS: [&str; 7] = [
    "GTK_DATA_PREFIX",
    "GTK_EXE_PREFIX",
    "GTK_IM_MODULE_FILE",
    "GDK_PIXBUF_MODULE_FILE",
    "GIO_MODULE_DIR",
    "GSETTINGS_SCHEMA_DIR",
    "PYTHONHOME",
];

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

/// What to remove or rewrite in a child process's environment.
#[derive(Debug, PartialEq, Eq)]
enum ChildEnv {
    Remove(&'static str),
    Set(&'static str, OsString),
}

/// Environment changes for an external program (`xdg-open`, `systemd-inhibit`), computed from
/// `get`: takes out what `complete` added, and when running from an AppImage strips the bundled
/// mount directory (`APPDIR`) so a host browser or system tool does not load the AppImage's
/// libraries or GTK/GIO modules.
fn scrubbed(get: impl Fn(&str) -> Option<OsString>) -> Vec<ChildEnv> {
    let mut changes = vec![ChildEnv::Remove(WEBKIT_COMPOSITING)];
    if get(GDK_BACKEND).is_some_and(|value| value == X11_FIRST) {
        changes.push(ChildEnv::Remove(GDK_BACKEND));
    }
    let Some(appdir) = get("APPDIR").filter(|value| !value.is_empty()) else {
        return changes;
    };
    let appdir = Path::new(&appdir);
    for var in APPIMAGE_VARS {
        changes.push(ChildEnv::Remove(var));
    }
    for var in APPIMAGE_PATH_LISTS {
        let Some(value) = get(var) else {
            continue;
        };
        let kept: Vec<PathBuf> = std::env::split_paths(&value)
            .filter(|path| !path.as_os_str().is_empty() && !path.starts_with(appdir))
            .collect();
        if kept.is_empty() {
            changes.push(ChildEnv::Remove(var));
        } else if let Ok(joined) = std::env::join_paths(&kept)
            && joined != value
        {
            changes.push(ChildEnv::Set(var, joined));
        }
    }
    for var in APPIMAGE_PATHS {
        if get(var).is_some_and(|value| Path::new(&value).starts_with(appdir)) {
            changes.push(ChildEnv::Remove(var));
        }
    }
    changes
}

/// Take our launch overrides and AppImage paths out again for another program: a browser or
/// system helper should use the host's own WebKit, GTK and shared libraries.
pub fn leave_out(command: &mut Command) {
    for change in scrubbed(|name| std::env::var_os(name)) {
        match change {
            ChildEnv::Remove(name) => {
                command.env_remove(name);
            }
            ChildEnv::Set(name, value) => {
                command.env(name, value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup<'a>(environment: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |name| {
            environment
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(value))
        }
    }

    fn added(environment: &[(&str, &str)]) -> Vec<(&'static str, &'static str)> {
        missing(lookup(environment))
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

    #[test]
    fn non_appimage_child_only_drops_our_launch_overrides() {
        assert_eq!(
            scrubbed(lookup(&[
                (WEBKIT_COMPOSITING, "1"),
                (GDK_BACKEND, X11_FIRST),
                ("LD_LIBRARY_PATH", "/opt/custom/lib"),
            ])),
            vec![
                ChildEnv::Remove(WEBKIT_COMPOSITING),
                ChildEnv::Remove(GDK_BACKEND),
            ]
        );
        // A user-set GDK_BACKEND is preserved.
        assert_eq!(
            scrubbed(lookup(&[(GDK_BACKEND, "wayland")])),
            vec![ChildEnv::Remove(WEBKIT_COMPOSITING)]
        );
    }

    #[test]
    fn appimage_child_strips_mount_paths_and_keeps_host_entries() {
        let mount = "/tmp/.mount_Live TGABFag";
        let env = [
            (WEBKIT_COMPOSITING, "1"),
            (GDK_BACKEND, X11_FIRST),
            ("APPDIR", mount),
            (
                "APPIMAGE",
                "/home/user/Live Translation_2.8.0_amd64.AppImage",
            ),
            (
                "LD_LIBRARY_PATH",
                "/tmp/.mount_Live TGABFag/usr/lib/:/tmp/.mount_Live TGABFag/lib/:",
            ),
            (
                "GTK_PATH",
                "/tmp/.mount_Live TGABFag//usr/lib/gtk-3.0:/usr/lib/gtk-3.0",
            ),
            (
                "XDG_DATA_DIRS",
                "/tmp/.mount_Live TGABFag/usr/share/:/usr/share:/var/lib/snapd/desktop",
            ),
            (
                "GST_PLUGIN_SYSTEM_PATH_1_0",
                "/tmp/.mount_Live TGABFag/usr/lib/gstreamer-1.0:",
            ),
            (
                "GIO_MODULE_DIR",
                "/tmp/.mount_Live TGABFag//usr/lib/gio/modules",
            ),
            ("GTK_DATA_PREFIX", mount),
            // A sibling directory with a matching string prefix is not inside APPDIR.
            (
                "GDK_PIXBUF_MODULE_FILE",
                "/tmp/.mount_Live TGABFag2/loaders.cache",
            ),
        ];
        let changes = scrubbed(lookup(&env));
        assert!(changes.contains(&ChildEnv::Remove(WEBKIT_COMPOSITING)));
        assert!(changes.contains(&ChildEnv::Remove(GDK_BACKEND)));
        assert!(changes.contains(&ChildEnv::Remove("APPDIR")));
        assert!(changes.contains(&ChildEnv::Remove("APPIMAGE")));
        assert!(changes.contains(&ChildEnv::Remove("LD_LIBRARY_PATH")));
        assert!(changes.contains(&ChildEnv::Set(
            "GTK_PATH",
            OsString::from("/usr/lib/gtk-3.0")
        )));
        assert!(changes.contains(&ChildEnv::Set(
            "XDG_DATA_DIRS",
            OsString::from("/usr/share:/var/lib/snapd/desktop"),
        )));
        assert!(changes.contains(&ChildEnv::Remove("GST_PLUGIN_SYSTEM_PATH_1_0")));
        assert!(changes.contains(&ChildEnv::Remove("GIO_MODULE_DIR")));
        assert!(changes.contains(&ChildEnv::Remove("GTK_DATA_PREFIX")));
        assert!(!changes.contains(&ChildEnv::Remove("GDK_PIXBUF_MODULE_FILE")));
    }
}
