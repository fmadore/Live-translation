//! The second caption overlay: the first one's window once more, on another display. There is no
//! such window until the operator switches it on, and none again once it is switched off, or
//! while no display is free for it.
//!
//! The app never puts the two on one display. The second goes back to where it was, or else along
//! the bottom of a display the first is not on, the main one last: that is mostly the operator's
//! own. When a display is unplugged, an overlay that has lost its own goes with it rather than
//! turn up in front of the operator's work, and comes back with it. The interface asks for all of
//! this (`secondOverlay.svelte.ts`), once it has put the first overlay where it belongs.

use std::time::Duration;

use tauri::utils::config::{WebviewUrl, WindowConfig};
use tauri::{AppHandle, Manager, State, WebviewWindow, WebviewWindowBuilder};
use tokio::sync::Mutex;

use super::{
    Placement, Screen, apply, bottom_strip, centre, current_placement, distance_squared,
    overlay_window, restored, screens,
};
use crate::errors::{AppError, id};
use crate::overlay::{self, OVERLAY_LABEL, SECOND_OVERLAY_LABEL};

/// Locked for as long as a change takes, so that two never cross: a window takes a moment to be
/// made, and its label a moment to be free again.
#[derive(Default)]
pub struct SecondOverlay(Mutex<Standing>);

#[derive(Default)]
struct Standing {
    /// Where it was put last. Not read from the window: Windows and macOS move the windows of a
    /// display that is unplugged to another one.
    last: Option<Placement>,
    /// How many displays there were then. With fewer, one has been unplugged.
    displays: usize,
}

impl SecondOverlay {
    /// Show or hide it along with the first one, if there is one.
    pub async fn show(&self, app: &AppHandle, visible: bool) -> Result<(), AppError> {
        let _standing = self.0.lock().await;
        app.get_webview_window(SECOND_OVERLAY_LABEL)
            .map_or(Ok(()), |window| overlay::show(&window, visible))
    }
}

/// Whether the middle of `place` is within `area`.
fn holds(area: &Placement, place: &Placement) -> bool {
    distance_squared(centre(place), area) == 0
}

/// Where the second overlay goes while the first is at `first`; `None` while no display is free
/// for it. `chosen`: where the operator left it on these displays.
fn free_place(
    first: &Placement,
    chosen: Option<Placement>,
    before: &Standing,
    screens: &[Screen],
    strip_height: f64,
) -> Option<Placement> {
    let on = |screen: &Screen, place: &Placement| holds(&screen.display.bounds(), place);
    // By hand, the two may well share a display, one above the other. Not one on the other.
    let chosen = chosen.filter(|place| {
        let connected = screens.iter().any(|screen| on(screen, place));
        connected && !holds(first, place) && !holds(place, first)
    });
    let away = |screen: &Screen| distance_squared(centre(first), &screen.display.bounds());
    let nearest = screens.iter().map(away).min()?;
    let free: Vec<&Screen> = screens.iter().filter(|s| away(s) > nearest).collect();
    let last = before
        .last
        .filter(|place| free.iter().any(|screen| on(screen, place)));
    if let Some(place) = chosen.or(last) {
        return restored(&place, screens);
    }
    let unplugged = screens.len() < before.displays;
    free.into_iter()
        .filter(|screen| !(unplugged && screen.primary))
        .min_by_key(|screen| screen.primary)
        .map(|screen| bottom_strip(&screen.display, strip_height))
}

/// Switch the second overlay on or off, or find its place again: the displays have changed, or the
/// first overlay has moved. `left_at`: where the operator last left it on these displays. The
/// answer is where it is now, or `None` when there is none: off, or no display is free for it.
///
/// `async` for a reason: Tauri runs any other command on the main thread, and there making a
/// window with a web view waits for that same thread on Windows, for ever.
#[tauri::command]
pub async fn set_second_overlay(
    app: AppHandle,
    second: State<'_, SecondOverlay>,
    on: bool,
    left_at: Option<Placement>,
) -> Result<Option<Placement>, AppError> {
    let mut standing = second.0.lock().await;
    let open = app.get_webview_window(SECOND_OVERLAY_LABEL);
    if !on {
        *standing = Standing::default();
        if let Some(window) = open {
            destroy(&window).await?;
        }
        return Ok(None);
    }
    let first = overlay_window(&app)?;
    let config = config(&app)?;
    let screens = screens(&app)?;
    let place = free_place(
        &current_placement(&first)?,
        left_at,
        &standing,
        &screens,
        config.height,
    );
    let Some(place) = place else {
        // Not hidden to be shown again: on Windows that can take the keyboard from the slides.
        if let Some(window) = open {
            destroy(&window).await?;
        }
        return Ok(None);
    };
    (standing.last, standing.displays) = (Some(place), screens.len());
    let shown = first.is_visible().unwrap_or(true);
    let window = if let Some(window) = open {
        // Where the operator has just put it, mostly.
        if current_placement(&window)? != place {
            apply(&window, &place)?;
        }
        window
    } else {
        let window = create(&app, config, shown)?;
        apply(&window, &place)?;
        overlay::prepare(&window)?;
        window
    };
    if shown {
        overlay::show(&window, true)?;
    }
    Ok(Some(place))
}

/// The first overlay's window as `tauri.conf.json` describes it.
fn config(app: &AppHandle) -> Result<WindowConfig, AppError> {
    let windows = &app.config().app.windows;
    windows
        .iter()
        .find(|window| window.label == OVERLAY_LABEL)
        .cloned()
        .ok_or_else(|| AppError::with(id::OVERLAY_WINDOW, "Overlay not configured"))
}

/// The same window under the second one's names. Visible as soon as it is made, where the first one
/// is too: on Windows a window shown later can take the keyboard, a new one does not.
fn create(
    app: &AppHandle,
    mut config: WindowConfig,
    shown: bool,
) -> Result<WebviewWindow, AppError> {
    config.label = SECOND_OVERLAY_LABEL.to_owned();
    config.title += " 2";
    // Which of the two its page is: it shows its own language, and answers for itself.
    config.url = WebviewUrl::App("/overlay?second".into());
    config.visible &= shown;
    WebviewWindowBuilder::from_config(app, &config)
        .and_then(WebviewWindowBuilder::build)
        .map_err(|error| AppError::with(id::OVERLAY_WINDOW, error))
}

/// How long the window may take to go. It takes milliseconds.
const GONE: Duration = Duration::from_secs(5);

/// Close the window and give back what its page held. Not by `close`, which only hides an overlay
/// (`CloseGuard::on_close_requested`). Waits until it has gone: until then its label is taken.
async fn destroy(window: &WebviewWindow) -> Result<(), AppError> {
    window
        .destroy()
        .map_err(|error| AppError::with(id::OVERLAY_WINDOW, error))?;
    let gone = async {
        while window.get_webview_window(SECOND_OVERLAY_LABEL).is_some() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(GONE, gone)
        .await
        .map_err(|_| AppError::with(id::OVERLAY_WINDOW, "The second overlay did not close"))
}

#[cfg(test)]
mod tests {
    use super::super::tests::{LAPTOP_SCREEN, PROJECTOR_SCREEN};
    use super::*;

    /// A second projector, right of the first.
    const OTHER_PROJECTOR: Screen = {
        let mut screen = PROJECTOR_SCREEN;
        screen.display.x += 1920;
        screen.work_area.x += 1920;
        screen
    };
    const ROOM: [Screen; 3] = [LAPTOP_SCREEN, PROJECTOR_SCREEN, OTHER_PROJECTOR];

    fn strip(screen: &Screen) -> Placement {
        bottom_strip(&screen.display, 160.0)
    }

    /// With the first overlay along the bottom of `first`.
    fn place(
        first: &Screen,
        chosen: Option<Placement>,
        before: &Standing,
        screens: &[Screen],
    ) -> Option<Placement> {
        free_place(&strip(first), chosen, before, screens, 160.0)
    }

    /// Put at `last`, with `displays` displays.
    fn standing(last: Placement, displays: usize) -> Standing {
        Standing {
            last: Some(last),
            displays,
        }
    }

    #[test]
    fn it_opens_along_the_bottom_of_a_display_the_first_is_not_on() {
        let two = [LAPTOP_SCREEN, PROJECTOR_SCREEN];
        let new = Standing::default();
        assert_eq!(
            place(&LAPTOP_SCREEN, None, &new, &two),
            Some(strip(&PROJECTOR_SCREEN))
        );
        assert_eq!(
            place(&PROJECTOR_SCREEN, None, &new, &two),
            Some(strip(&LAPTOP_SCREEN))
        );
        // With a choice, not over the operator's own work.
        assert_eq!(
            place(&PROJECTOR_SCREEN, None, &new, &ROOM),
            Some(strip(&OTHER_PROJECTOR))
        );
    }

    #[test]
    fn it_goes_back_to_where_it_was_and_makes_way_for_the_first() {
        let chosen = strip(&OTHER_PROJECTOR);
        let before = standing(strip(&LAPTOP_SCREEN), 3);
        assert_eq!(
            place(&PROJECTOR_SCREEN, Some(chosen), &before, &ROOM),
            Some(chosen)
        );
        assert_eq!(
            place(&OTHER_PROJECTOR, Some(chosen), &before, &ROOM),
            Some(strip(&LAPTOP_SCREEN))
        );
        assert_eq!(
            place(&LAPTOP_SCREEN, None, &before, &ROOM),
            Some(strip(&PROJECTOR_SCREEN))
        );
    }

    #[test]
    fn the_operator_may_put_both_on_one_display() {
        let above = Placement {
            y: PROJECTOR_SCREEN.display.y,
            ..strip(&PROJECTOR_SCREEN)
        };
        let before = standing(strip(&LAPTOP_SCREEN), 2);
        let two = [LAPTOP_SCREEN, PROJECTOR_SCREEN];
        assert_eq!(
            place(&PROJECTOR_SCREEN, Some(above), &before, &two),
            Some(above)
        );
    }

    /// Never on top of the first one, and not in front of the operator's work either.
    #[test]
    fn it_waits_for_its_display_to_come_back() {
        let gone = strip(&OTHER_PROJECTOR);
        let before = standing(gone, 3);
        for chosen in [None, Some(gone)] {
            let left = [LAPTOP_SCREEN];
            assert_eq!(place(&LAPTOP_SCREEN, chosen, &before, &left), None);
        }
        let unplugged = [LAPTOP_SCREEN, PROJECTOR_SCREEN];
        assert_eq!(place(&PROJECTOR_SCREEN, None, &before, &unplugged), None);
        assert_eq!(place(&PROJECTOR_SCREEN, None, &before, &ROOM), Some(gone));
        // The first overlay's display went, and the first came to this one's.
        let rescued = [LAPTOP_SCREEN, OTHER_PROJECTOR];
        assert_eq!(place(&OTHER_PROJECTOR, None, &before, &rescued), None);
        // Another projector will do for the one unplugged.
        assert_eq!(
            place(&LAPTOP_SCREEN, None, &before, &unplugged),
            Some(strip(&PROJECTOR_SCREEN))
        );
    }

    /// Its display is still there, only smaller.
    #[test]
    fn it_follows_a_display_that_changed_size() {
        let mut smaller = LAPTOP_SCREEN;
        (smaller.display.width, smaller.display.height) = (1280, 800);
        let screens = [smaller, PROJECTOR_SCREEN];
        assert_eq!(
            place(
                &PROJECTOR_SCREEN,
                None,
                &standing(strip(&LAPTOP_SCREEN), 2),
                &screens
            ),
            Some(strip(&smaller))
        );
    }

    #[test]
    fn mirrored_displays_are_one() {
        let mirrored = [LAPTOP_SCREEN, LAPTOP_SCREEN];
        assert_eq!(
            place(&LAPTOP_SCREEN, None, &Standing::default(), &mirrored),
            None
        );
    }
}
