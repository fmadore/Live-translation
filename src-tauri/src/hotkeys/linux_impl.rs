//! Linux: the two keys where the desktop has them.
//!
//! Under Wayland the switch asks the desktop for them (`portal.rs`). A desktop that gives none
//! (GNOME before 48, KDE Plasma 5, most window managers) still has keys of the user's own that
//! run a command. So a second launch with `--toggle-pause` or `--toggle-overlay` presses that key
//! of the app that is open, and Settings names the two commands. They work under X11 too, and
//! whatever the switch says: giving a key to the command was the user's own doing.
//!
//! Where the desktop gives none, the app also grabs the keys as it does under X11. XWayland hears
//! them while an app that runs there is in front, as many meeting apps do.

use std::path::Path;
use std::time::Instant;

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::ShortcutState;
use tokio_util::sync::CancellationToken;

use super::portal::{self, Introduction};
use super::{DesktopKeys, GlobalShortcut, GlobalShortcutStatus, Hotkeys, Os, PerKey};
use super::{on_key, should_hold};
use crate::sync::lock;
use crate::tray;
use crate::types::events;

impl GlobalShortcut {
    /// What the portal and the desktop's settings know it by. Never to change: the user's choice
    /// of keys is remembered under it.
    pub const fn id(self) -> &'static str {
        match self {
            Self::TogglePause => "toggle-pause",
            Self::ToggleOverlay => "toggle-overlay",
        }
    }

    pub fn called(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|key| key.id() == id)
    }

    /// `accelerator`, as the portal is asked for it. The desktop may give others.
    pub const fn suggestion(self) -> &'static str {
        match self {
            Self::TogglePause => "CTRL+ALT+SHIFT+p",
            Self::ToggleOverlay => "CTRL+ALT+SHIFT+o",
        }
    }

    const fn argument(self) -> &'static str {
        match self {
            Self::TogglePause => "--toggle-pause",
            Self::ToggleOverlay => "--toggle-overlay",
        }
    }
}

/// The key a launch with these arguments, the program's name first, is to press.
fn asked_to_press(args: &[String]) -> Option<GlobalShortcut> {
    let asked = args.get(1)?;
    GlobalShortcut::ALL
        .into_iter()
        .find(|key| key.argument() == asked)
}

/// Whether this launch is only to press a key of the app that is open.
pub fn is_a_press() -> bool {
    let args: Vec<_> = std::env::args_os()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    asked_to_press(&args).is_some()
}

/// A second launch: press the key it was started for. False if it was for none.
pub fn press_from_launch(app: &AppHandle, args: &[String]) -> bool {
    let Some(key) = asked_to_press(args) else {
        return false;
    };
    // Some desktops run the command again and again while the keys are down.
    if lock(&app.state::<Hotkeys>().debounce).allow(key, Instant::now()) {
        tray::emit(app, key.command());
    }
    true
}

impl DesktopKeys {
    pub fn missing() -> Self {
        // An AppImage's program is somewhere else each time it runs.
        let program = std::env::var_os("APPIMAGE")
            .map(Into::into)
            .or_else(|| std::env::current_exe().ok())
            .unwrap_or_else(|| "live-translation".into());
        let commands = GlobalShortcut::ALL
            .into_iter()
            .map(|key| (key, format!("{} {}", quoted(&program), key.argument())))
            .collect();
        Self::Missing { commands }
    }
}

/// A path as a shell takes it, and the desktops' settings with it.
fn quoted(path: &Path) -> String {
    let path = path.to_string_lossy();
    let plain = |c: char| c.is_alphanumeric() || "/._-+@".contains(c);
    if path.chars().all(plain) {
        path.into_owned()
    } else {
        format!("'{}'", path.replace('\'', r"'\''"))
    }
}

/// What the desktop has been asked for, and what it said.
#[derive(Default)]
pub struct Desktop {
    /// Ends the task that keeps the keys. `None` while the switch is off.
    task: Option<CancellationToken>,
    said: Option<DesktopKeys>,
    session_active: bool,
}

impl Desktop {
    /// Take in the switch and the session's state. Returns the token of a task to start, when
    /// the desktop is to be asked for the keys.
    pub fn switch(&mut self, enabled: bool, session_active: bool) -> Option<CancellationToken> {
        self.session_active = session_active;
        if enabled == self.task.is_some() {
            return None;
        }
        if let Some(task) = self.task.take() {
            task.cancel();
            // The window switches off when the user has refused, and goes on saying why.
            self.said.take_if(|said| *said != DesktopKeys::Refused);
            return None;
        }
        self.said = None;
        self.task = Some(CancellationToken::new());
        self.task.clone()
    }

    /// Whether the app is to take the keys itself, as well as it can.
    fn left_to_the_app(&self) -> bool {
        matches!(self.said, Some(DesktopKeys::Missing { .. }))
    }
}

impl Hotkeys {
    /// Act on presses, or not, whoever holds the keys.
    fn follow(&self, app: &AppHandle, desktop: &Desktop) -> GlobalShortcutStatus {
        let want = should_hold(desktop.task.is_some(), desktop.session_active);
        let status = self.apply(want && desktop.left_to_the_app(), &Os(app));
        if want && !desktop.left_to_the_app() {
            self.listen_to_all();
        }
        status
    }
}

/// `set_global_shortcuts` under Wayland.
pub fn set(
    app: &AppHandle,
    hotkeys: &Hotkeys,
    enabled: bool,
    session_active: bool,
    names: PerKey,
) -> GlobalShortcutStatus {
    let mut desktop = lock(&hotkeys.desktop);
    if let Some(task) = desktop.switch(enabled, session_active) {
        let app = app.clone();
        let introduction = Introduction {
            app: app.package_info().name.clone(),
            names,
        };
        tauri::async_runtime::spawn(async move {
            let say = |said| heard(&app, &task, said);
            let pressed = |key| on_key(&app, key, ShortcutState::Pressed);
            if portal::is_hollow(|name| std::env::var_os(name)) {
                return say(DesktopKeys::missing());
            }
            task.run_until_cancelled(portal::hold(&introduction, say, pressed))
                .await;
        });
    }
    // With every push, as the window may have been loaded again since.
    let _ = app.emit(events::DESKTOP_KEYS, &desktop.said);
    hotkeys.follow(app, &desktop)
}

/// The desktop said something about the keys to the task that `task` ends. Taken in on the main
/// thread, where the switch is too: neither can come in the middle of the other.
fn heard(app: &AppHandle, task: &CancellationToken, said: DesktopKeys) {
    tracing::info!("system-wide keys: {said:?}");
    let (main, task) = (app.clone(), task.clone());
    let _ = app.run_on_main_thread(move || {
        // Switched off meanwhile, and perhaps on again: this is no longer about the keys.
        if task.is_cancelled() {
            return;
        }
        let hotkeys = main.state::<Hotkeys>();
        let mut desktop = lock(&hotkeys.desktop);
        desktop.said = Some(said);
        let _ = main.emit(events::DESKTOP_KEYS, &desktop.said);
        hotkeys.follow(&main, &desktop);
    });
}

#[cfg(test)]
mod tests {
    use GlobalShortcut::{ToggleOverlay, TogglePause};

    use super::*;

    /// The names the interface, the portal and the user's settings have for a key are one.
    #[test]
    fn a_key_is_called_what_the_interface_calls_it() {
        for key in GlobalShortcut::ALL {
            assert_eq!(serde_json::to_value(key).unwrap(), key.id());
            assert_eq!(GlobalShortcut::called(key.id()), Some(key));
            // The combination of the other systems, in the portal's words.
            let accelerator = key
                .accelerator()
                .to_lowercase()
                .replace("control", "ctrl")
                .replace("key", "");
            assert_eq!(key.suggestion().to_lowercase(), accelerator);
        }
        assert_eq!(GlobalShortcut::called("quit"), None);
    }

    #[test]
    fn a_launch_presses_a_key_only_when_it_is_told_to() {
        let args = |args: &[&str]| args.iter().map(ToString::to_string).collect::<Vec<_>>();
        let pressed = |list| asked_to_press(&args(list));
        assert_eq!(
            pressed(&["live-translation", "--toggle-pause"]),
            Some(TogglePause)
        );
        assert_eq!(
            pressed(&["live-translation", "--toggle-overlay"]),
            Some(ToggleOverlay)
        );
        assert_eq!(pressed(&["live-translation"]), None);
        assert_eq!(pressed(&["--toggle-pause"]), None);
        assert_eq!(pressed(&["live-translation", "--stop"]), None);
        assert_eq!(pressed(&[]), None);
    }

    #[test]
    fn the_commands_run_wherever_the_app_is() {
        let path = |path: &str| quoted(Path::new(path));
        assert_eq!(
            path("/usr/bin/live-translation"),
            "/usr/bin/live-translation"
        );
        assert_eq!(
            path("/home/é/Live_2.8.0.AppImage"),
            "/home/é/Live_2.8.0.AppImage"
        );
        assert_eq!(path("/home/a b/L.AppImage"), "'/home/a b/L.AppImage'");
        assert_eq!(path("/home/it's/L$1"), r"'/home/it'\''s/L$1'");
        let DesktopKeys::Missing { commands } = DesktopKeys::missing() else {
            panic!("not missing");
        };
        assert!(commands[&TogglePause].ends_with(" --toggle-pause"));
        assert!(commands[&ToggleOverlay].ends_with(" --toggle-overlay"));
    }

    /// The desktop is asked when the switch goes on, whether or not a session runs: its question
    /// must not come in front of an audience.
    #[test]
    fn the_desktop_is_asked_once_for_each_time_the_switch_goes_on() {
        let mut desktop = Desktop::default();
        assert!(desktop.switch(false, true).is_none());
        let task = desktop.switch(true, false).expect("asked");
        for session_active in [true, false, true] {
            assert!(desktop.switch(true, session_active).is_none());
        }
        assert!(desktop.session_active);
        assert!(!task.is_cancelled());

        assert!(desktop.switch(false, true).is_none());
        assert!(task.is_cancelled());
        assert!(
            desktop
                .switch(true, true)
                .is_some_and(|task| !task.is_cancelled())
        );
    }

    #[test]
    fn what_the_desktop_said_goes_with_the_switch_except_a_no() {
        let mut desktop = Desktop::default();
        for (said, kept) in [
            (DesktopKeys::Asking, false),
            (DesktopKeys::missing(), false),
            (DesktopKeys::Refused, true),
        ] {
            desktop.switch(true, false);
            assert_eq!(desktop.said, None);
            desktop.said = Some(said);
            desktop.switch(false, false);
            assert_eq!(desktop.said.is_some(), kept);
            // And however often that is repeated.
            desktop.switch(false, true);
            assert_eq!(desktop.said.is_some(), kept);
        }
    }

    #[test]
    fn only_a_desktop_without_keys_leaves_them_to_the_app() {
        let mut desktop = Desktop::default();
        assert!(!desktop.left_to_the_app());
        desktop.said = Some(DesktopKeys::Asking);
        assert!(!desktop.left_to_the_app());
        desktop.said = Some(DesktopKeys::missing());
        assert!(desktop.left_to_the_app());
    }

    /// Presses of keys the desktop holds act only during a session, and stop with it.
    #[test]
    fn the_desktops_keys_act_only_while_they_are_wanted() {
        let hotkeys = Hotkeys::default();
        let press = |key| hotkeys.accept(key, ShortcutState::Pressed, Instant::now());
        assert!(!press(TogglePause));
        hotkeys.listen_to_all();
        assert!(press(TogglePause) && press(ToggleOverlay));
        hotkeys.live.store(0, std::sync::atomic::Ordering::Relaxed);
        assert!(!press(TogglePause));
    }
}
