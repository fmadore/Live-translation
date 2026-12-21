//! The macOS application menu: Tauri's default one, in the interface's language.
//!
//! It gives text fields their Edit shortcuts (⌘C, ⌘V for pasting an API key, ⌘A…). Two entries
//! are the app's own: Quit, because the system's ends the process at once, and Settings… (⌘,),
//! where every Mac application has it. The labels are Tauri's in English whatever the language,
//! so all of them are given here; what macOS adds to a menu itself (the Services, Start
//! Dictation…, the window list) it also names itself.
//!
//! Like the tray's, the labels come from the interface, which has the catalogues: English until
//! the window has loaded, then again on each change of language. Windows and Linux have no such
//! menu, and there the push does nothing.

use serde::Deserialize;
use tauri::AppHandle;

/// The menu's labels, `appMenu` in the catalogues. `contract.test.ts` keeps the fields the same.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    not(target_os = "macos"),
    expect(dead_code, reason = "only macOS has the menu to write them on")
)]
pub struct AppMenuLabels {
    about: String,
    settings: String,
    services: String,
    hide: String,
    hide_others: String,
    quit: String,
    file: String,
    close_window: String,
    edit: String,
    undo: String,
    redo: String,
    cut: String,
    copy: String,
    paste: String,
    select_all: String,
    view: String,
    full_screen: String,
    window: String,
    minimize: String,
    zoom: String,
    help: String,
}

/// Put the menu in the interface's language.
///
/// Synchronous on purpose, as `tray::set_tray_state` is: menus live on the main thread.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]
pub fn set_app_menu_labels(app: AppHandle, labels: AppMenuLabels) {
    #[cfg(target_os = "macos")]
    if let Err(error) = macos_impl::show(&app, &labels) {
        tracing::warn!("could not translate the application menu: {error}");
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (&app, &labels);
}

#[cfg(target_os = "macos")]
pub use macos_impl::install;

#[cfg(target_os = "macos")]
mod macos_impl {
    use tauri::AppHandle;
    use tauri::menu::{
        AboutMetadata, HELP_SUBMENU_ID, Menu, MenuItem, PredefinedMenuItem, Submenu,
        WINDOW_SUBMENU_ID,
    };

    use super::AppMenuLabels;
    use crate::lifecycle::show_operator_window;
    use crate::tray::{self, TrayCommand};

    const ID_QUIT: &str = "app-quit";
    const ID_SETTINGS: &str = "app-settings";

    impl AppMenuLabels {
        /// What the menu says until the window has loaded and pushed its own.
        fn english() -> Self {
            Self {
                about: "About Live Translation".into(),
                settings: "Settings…".into(),
                services: "Services".into(),
                hide: "Hide Live Translation".into(),
                hide_others: "Hide Others".into(),
                quit: "Quit Live Translation".into(),
                file: "File".into(),
                close_window: "Close Window".into(),
                edit: "Edit".into(),
                undo: "Undo".into(),
                redo: "Redo".into(),
                cut: "Cut".into(),
                copy: "Copy".into(),
                paste: "Paste".into(),
                select_all: "Select All".into(),
                view: "View".into(),
                full_screen: "Toggle Full Screen".into(),
                window: "Window".into(),
                minimize: "Minimize".into(),
                zoom: "Zoom".into(),
                help: "Help".into(),
            }
        }
    }

    /// Show the menu and answer its two entries. Called once from `setup`.
    pub fn install(app: &tauri::App) -> tauri::Result<()> {
        show(app.handle(), &AppMenuLabels::english())?;
        app.on_menu_event(|app, event| {
            if event.id() == ID_QUIT {
                show_operator_window(app);
                tray::request_quit(app);
            } else if event.id() == ID_SETTINGS {
                show_operator_window(app);
                tray::emit(app, TrayCommand::OpenSettings);
            }
        });
        Ok(())
    }

    /// Build the menu with these labels and put it in place of the one shown.
    pub(super) fn show(app: &AppHandle, labels: &AppMenuLabels) -> tauri::Result<()> {
        app.set_menu(build(app, labels)?)?;
        Ok(())
    }

    /// `Menu::default` entry by entry, which has no way to name its entries, with this app's
    /// Quit and Settings… The Window and Help menus keep the ids by which Tauri finds them, so
    /// that macOS adds its window list to the one and its search field to the other.
    fn build(app: &AppHandle, labels: &AppMenuLabels) -> tauri::Result<Menu<tauri::Wry>> {
        let separator = || PredefinedMenuItem::separator(app);
        let about = AboutMetadata {
            name: Some(app.package_info().name.clone()),
            version: Some(app.package_info().version.to_string()),
            copyright: app.config().bundle.copyright.clone(),
            ..Default::default()
        };
        Menu::with_items(
            app,
            &[
                &Submenu::with_items(
                    app,
                    app.package_info().name.clone(),
                    true,
                    &[
                        &PredefinedMenuItem::about(app, Some(&labels.about), Some(about))?,
                        &separator()?,
                        &MenuItem::with_id(
                            app,
                            ID_SETTINGS,
                            &labels.settings,
                            true,
                            Some("CmdOrCtrl+,"),
                        )?,
                        &separator()?,
                        &PredefinedMenuItem::services(app, Some(&labels.services))?,
                        &separator()?,
                        &PredefinedMenuItem::hide(app, Some(&labels.hide))?,
                        &PredefinedMenuItem::hide_others(app, Some(&labels.hide_others))?,
                        &separator()?,
                        // Runs the same shutdown as Quit in the tray: stop the session, finalize,
                        // and ask about an unsaved transcript.
                        &MenuItem::with_id(app, ID_QUIT, &labels.quit, true, Some("CmdOrCtrl+Q"))?,
                    ],
                )?,
                &Submenu::with_items(
                    app,
                    &labels.file,
                    true,
                    &[&PredefinedMenuItem::close_window(
                        app,
                        Some(&labels.close_window),
                    )?],
                )?,
                &Submenu::with_items(
                    app,
                    &labels.edit,
                    true,
                    &[
                        &PredefinedMenuItem::undo(app, Some(&labels.undo))?,
                        &PredefinedMenuItem::redo(app, Some(&labels.redo))?,
                        &separator()?,
                        &PredefinedMenuItem::cut(app, Some(&labels.cut))?,
                        &PredefinedMenuItem::copy(app, Some(&labels.copy))?,
                        &PredefinedMenuItem::paste(app, Some(&labels.paste))?,
                        &PredefinedMenuItem::select_all(app, Some(&labels.select_all))?,
                    ],
                )?,
                &Submenu::with_items(
                    app,
                    &labels.view,
                    true,
                    &[&PredefinedMenuItem::fullscreen(
                        app,
                        Some(&labels.full_screen),
                    )?],
                )?,
                &Submenu::with_id_and_items(
                    app,
                    WINDOW_SUBMENU_ID,
                    &labels.window,
                    true,
                    &[
                        &PredefinedMenuItem::minimize(app, Some(&labels.minimize))?,
                        &PredefinedMenuItem::maximize(app, Some(&labels.zoom))?,
                        &separator()?,
                        &PredefinedMenuItem::close_window(app, Some(&labels.close_window))?,
                    ],
                )?,
                &Submenu::with_id_and_items(app, HELP_SUBMENU_ID, &labels.help, true, &[])?,
            ],
        )
    }
}
