//! Where the caption overlay sits: read and set for meeting profiles and for the placement the
//! interface remembers per display layout, and brought back onto a connected display when the
//! one it was on goes away. Only the caption window is ever moved, never another application.
//!
//! Windows does not rescue the overlay on its own. Unplug the projector it sits on while the
//! app runs and the window keeps coordinates on a display that no longer exists: invisible to
//! the room, and still invisible after "Move overlay", because there is nothing on screen to
//! drag. So the core watches the displays (`spawn_display_watcher`), moves the overlay back
//! when its geometry no longer fits any of them, and tells the interface the layout changed so
//! it can restore the placement it remembers for the new one.
use std::time::Duration;

use crate::{
    errors::{AppError, id},
    overlay::{self, OVERLAY_LABEL},
    textscale::page_scale,
    types::events,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

pub mod second;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// The smallest overlay a placement is ever given, in physical pixels: room for a short line.
const MIN_WIDTH: u32 = 320;
const MIN_HEIGHT: u32 = 160;
/// The largest side a placement is ever given, in physical pixels.
const MAX_SIDE: u32 = 16384;

/// `placement` with its size held between the floor and `MAX_SIDE`, where it already is.
fn sized(placement: &Placement) -> Placement {
    Placement {
        width: placement.width.clamp(MIN_WIDTH, MAX_SIDE),
        height: placement.height.clamp(MIN_HEIGHT, MAX_SIDE),
        ..*placement
    }
}

fn fit(saved: &Placement, bounds: &Placement) -> Placement {
    let Placement { width, height, .. } = sized(saved);
    let width = width.min(bounds.width);
    let height = height.min(bounds.height);
    // The far edge saturates: no position lies past `i32::MAX`, however far the area reaches.
    Placement {
        x: saved.x.clamp(
            bounds.x,
            bounds.x.saturating_add_unsigned(bounds.width - width),
        ),
        y: saved.y.clamp(
            bounds.y,
            bounds.y.saturating_add_unsigned(bounds.height - height),
        ),
        width,
        height,
    }
}

/// One display as a layout signature sees it: where it sits on the desktop, how many physical
/// pixels it has, and how large the system has pages drawn on it (`textscale::page_scale`).
#[derive(Clone, Copy, Debug)]
struct Display {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    scale: f64,
}

impl Display {
    fn of(monitor: &Monitor) -> Self {
        Self {
            x: monitor.position().x,
            y: monitor.position().y,
            width: monitor.size().width,
            height: monitor.size().height,
            scale: page_scale(monitor.scale_factor()),
        }
    }

    /// The whole display, taskbar included.
    fn bounds(&self) -> Placement {
        Placement {
            x: self.x,
            y: self.y,
            width: self.width,
            height: self.height,
        }
    }

    /// The display as `layout_signature` names it.
    fn signature(&self) -> String {
        let (x, y, width, height) = (self.x, self.y, self.width, self.height);
        let percent = self.scale * 100.0;
        format!("{x},{y} {width}x{height} {percent:.0}%")
    }
}

/// One display as the rescue sees it: the display itself, the part of it Windows leaves to
/// windows (the work area, without the taskbar), and whether it is the primary one.
#[derive(Clone, Copy, Debug)]
struct Screen {
    display: Display,
    work_area: Placement,
    primary: bool,
}

impl Screen {
    fn of(monitor: &Monitor, primary: Option<&Monitor>) -> Self {
        let area = monitor.work_area();
        Self {
            display: Display::of(monitor),
            work_area: Placement {
                x: area.position.x,
                y: area.position.y,
                width: area.size.width,
                height: area.size.height,
            },
            // A monitor handle carries no identity to compare, but two displays never share
            // both an origin and a size on one desktop.
            primary: primary
                .is_some_and(|p| p.position() == monitor.position() && p.size() == monitor.size()),
        }
    }
}

/// A name for the arrangement of displays, so a remembered overlay placement belongs to the
/// layout it was made on: plugging the projector back in brings back the projector placement,
/// and the laptop on its own keeps its own.
///
/// Sorted, because the order the system lists monitors in is not part of the layout. The
/// scale is a whole percentage, as Windows offers it, so a factor that arrives a rounding
/// error away still names the same layout. The work area is left out: moving the taskbar does
/// not make it a different room, and a restore is clamped to the work area anyway.
fn layout_signature(displays: &[Display]) -> String {
    let mut parts: Vec<String> = displays.iter().map(Display::signature).collect();
    parts.sort_unstable();
    parts.join("; ")
}

/// What the display watcher compares from one poll to the next: everything in
/// `layout_signature` and the work area as well. Unlike a remembered placement, a rescue does
/// care about the taskbar: a work area that shrank or moved can leave the overlay where it no
/// longer fits, and switching Windows' projection mode or a display's resolution shows up here
/// whether or not it names a new layout.
fn change_signature(screens: &[Screen]) -> String {
    let mut parts: Vec<String> = screens
        .iter()
        .map(|s| {
            let area = &s.work_area;
            let (x, y, width, height) = (area.x, area.y, area.width, area.height);
            format!("{} work {x},{y} {width}x{height}", s.display.signature())
        })
        .collect();
    parts.sort_unstable();
    parts.join("; ")
}

/// The centre of a rectangle, in `i64` so no width or position can overflow it.
fn centre(rect: &Placement) -> (i64, i64) {
    (
        i64::from(rect.x) + i64::from(rect.width) / 2,
        i64::from(rect.y) + i64::from(rect.height) / 2,
    )
}

/// How far a point lies from a rectangle, squared: zero inside it, otherwise the distance to
/// its nearest edge. Squared to stay in whole numbers; `i128` because the square of a distance
/// across the whole `i32` desktop does not fit in an `i64`.
fn distance_squared((x, y): (i64, i64), rect: &Placement) -> i128 {
    // Half-open, like a monitor's pixels: the last column is `x + width - 1`.
    let axis = |point: i64, start: i32, length: u32| {
        let start = i64::from(start);
        let end = start + i64::from(length);
        if point < start {
            start - point
        } else if point >= end {
            point - end + 1
        } else {
            0
        }
    };
    let dx = i128::from(axis(x, rect.x, rect.width));
    let dy = i128::from(axis(y, rect.y, rect.height));
    dx * dx + dy * dy
}

/// Whether the middle of `window` is on one of the displays. The centre rather than any overlap:
/// a window with a sliver on a screen is not one an operator can see or take hold of.
fn on_a_display(window: &Placement, screens: &[Screen]) -> bool {
    let point = centre(window);
    screens
        .iter()
        .any(|s| distance_squared(point, &s.display.bounds()) == 0)
}

/// The most of a window that may lie on no display before it is rescued, in percent of its
/// area. Above the part a placement running off an edge on purpose leaves off (under two
/// fifths), below what a strip that half reached onto an unplugged projector leaves.
const OFF_DISPLAY_PERCENT: i128 = 40;

/// How much of `window` lies on a display, in square pixels: `i128`, because a window can be
/// `u32::MAX` pixels a side. Displays on one desktop do not overlap, so the parts add up.
fn area_on_displays(window: &Placement, screens: &[Screen]) -> i128 {
    let span = |start: i32, length: u32| (i64::from(start), i64::from(start) + i64::from(length));
    let overlap = |(a, b): (i64, i64), (c, d): (i64, i64)| i128::from((b.min(d) - a.max(c)).max(0));
    let (across, down) = (span(window.x, window.width), span(window.y, window.height));
    screens
        .iter()
        .map(|s| {
            let bounds = s.display.bounds();
            overlap(across, span(bounds.x, bounds.width))
                * overlap(down, span(bounds.y, bounds.height))
        })
        .sum()
}

/// Whether the room can see the overlay where it is: its centre lies on some display, the
/// displays together are large enough to hold it whole, and no more than
/// `OFF_DISPLAY_PERCENT` of it lies on none of them. Deliberately generous. A placement the
/// operator chose stays put even if it overlaps the taskbar, runs a little off an edge or is
/// stretched across two displays on purpose; the rescue is for a window nobody can see or
/// reach, not a second opinion on one they placed. What it does catch is a window from a
/// larger desktop than the one left: stretched across a projector that has gone, left hanging
/// far off the display that remains, or sized for a resolution the display no longer has.
fn usable(window: &Placement, screens: &[Screen]) -> bool {
    let on_a_display = on_a_display(window, screens);
    // The extent of the whole desktop, in i64 so displays far from the origin cannot overflow.
    let extent = |start: fn(&Placement) -> i64, end: fn(&Placement) -> i64| {
        let starts = screens.iter().map(|s| start(&s.display.bounds())).min();
        let ends = screens.iter().map(|s| end(&s.display.bounds())).max();
        starts.zip(ends).map_or(0, |(start, end)| end - start)
    };
    let desktop_width = extent(|b| i64::from(b.x), |b| i64::from(b.x) + i64::from(b.width));
    let desktop_height = extent(|b| i64::from(b.y), |b| i64::from(b.y) + i64::from(b.height));
    let area = i128::from(window.width) * i128::from(window.height);
    let off_display = area - area_on_displays(window, screens).min(area);
    on_a_display
        && i64::from(window.width) <= desktop_width
        && i64::from(window.height) <= desktop_height
        && off_display * 100 <= area * OFF_DISPLAY_PERCENT
}

/// Where the overlay has to go so the room can see it again, or `None` when it can stay where
/// it is (or there is no display to put it on).
///
/// The display that holds its centre if one does, as when a display shrank under a window that
/// no longer fits; otherwise the nearest one, so captions left of a vanished projector come
/// back on the left. Ties go to the primary display, then to the first listed. The window keeps
/// as much of its size and position as that display's work area allows.
fn rescue(window: &Placement, screens: &[Screen]) -> Option<Placement> {
    if usable(window, screens) {
        return None;
    }
    let point = centre(window);
    // `min_by_key` keeps the first of equal keys, which is the first listed.
    let target = screens
        .iter()
        .min_by_key(|s| (distance_squared(point, &s.display.bounds()), !s.primary))?;
    let safe = fit(window, &target.work_area);
    (safe != *window).then_some(safe)
}

/// The current display layout's signature; see `layout_signature`. The interface keeps the
/// remembered placements and asks for this when it saves one and when it restores at launch.
#[tauri::command]
pub async fn display_layout(app: AppHandle) -> Result<String, AppError> {
    let monitors = app
        .available_monitors()
        .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))?;
    let displays: Vec<Display> = monitors.iter().map(Display::of).collect();
    Ok(layout_signature(&displays))
}

fn overlay_window(app: &AppHandle) -> Result<WebviewWindow, AppError> {
    app.get_webview_window(OVERLAY_LABEL)
        .ok_or_else(|| AppError::with(id::OVERLAY_WINDOW, "Overlay unavailable"))
}

/// The overlay's geometry in physical pixels: the outer position, so a placement that is set
/// again lands where it was read, and the inner size, which is what `set_size` sets.
fn current_placement(win: &WebviewWindow) -> Result<Placement, AppError> {
    let pos = win
        .outer_position()
        .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))?;
    let size = win
        .inner_size()
        .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))?;
    Ok(Placement {
        x: pos.x,
        y: pos.y,
        width: size.width,
        height: size.height,
    })
}

/// Every connected display, with its work area and which one is primary.
fn screens(app: &AppHandle) -> Result<Vec<Screen>, AppError> {
    let monitors = app
        .available_monitors()
        .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))?;
    let primary = app
        .primary_monitor()
        .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))?;
    Ok(monitors
        .iter()
        .map(|m| Screen::of(m, primary.as_ref()))
        .collect())
}

/// Put the overlay at a placement that is already known to be safe.
fn apply(win: &WebviewWindow, safe: &Placement) -> Result<(), AppError> {
    // Moved before it is sized. A window that lands on a display with another scale factor is
    // rescaled by Windows to keep its logical size (WM_DPICHANGED), which would undo a size
    // set beforehand — and a laptop at 150% beside a projector at 100% is the usual room. The
    // rescale can shift the window as well, so it is placed again once it has its size.
    let position = PhysicalPosition::new(safe.x, safe.y);
    win.set_position(position)
        .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))?;
    win.set_size(PhysicalSize::new(safe.width, safe.height))
        .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))?;
    win.set_position(position)
        .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))?;
    Ok(())
}

/// Move the overlay onto one of `screens` if the room could not see it where it is; whether
/// it was moved. Only the geometry changes: a hidden overlay stays hidden, and click-through,
/// focus and the no-activate flag are left as they were.
fn recover(win: &WebviewWindow, screens: &[Screen]) -> Result<bool, AppError> {
    // A minimised window reports Windows' parking spot (-32000, -32000), not where it will
    // come back to, and moving that would be a rescue of nothing.
    if win.is_minimized().unwrap_or(false) {
        return Ok(false);
    }
    let current = current_placement(win)?;
    let Some(safe) = rescue(&current, screens) else {
        return Ok(false);
    };
    apply(win, &safe)?;
    Ok(true)
}

/// `second`: which overlay the operator window asks about. An overlay reads its own.
#[tauri::command]
pub async fn get_overlay_placement(
    window: WebviewWindow,
    second: Option<bool>,
) -> Result<Placement, AppError> {
    current_placement(&overlay::meant(&window, second)?)
}

/// Where a remembered or profile placement goes back to, or `None` with no display to put it on.
///
/// One the room can see where it is goes back exactly as it was made, by the same generous test
/// the display watcher applies (`usable`): a strip stretched across two projectors on purpose
/// stays stretched, where fitting it to the monitor under its corner shrank it to one on every
/// launch. Anything else gets the watcher's rescue, so a placement made for a projector that is
/// not plugged in comes back on the display nearest it. Never smaller than the floor `fit`
/// keeps, so a stored rectangle cannot shrink the captions to a speck, and never larger than
/// `MAX_SIDE`.
fn restored(placement: &Placement, screens: &[Screen]) -> Option<Placement> {
    if screens.is_empty() {
        return None;
    }
    let sized = sized(placement);
    Some(rescue(&sized, screens).unwrap_or(sized))
}

#[tauri::command]
pub async fn set_overlay_placement(app: AppHandle, placement: Placement) -> Result<(), AppError> {
    let win = overlay_window(&app)?;
    // A disconnected projector must not leave captions outside every display.
    let safe = restored(&placement, &screens(&app)?)
        .ok_or_else(|| AppError::with(id::OVERLAY_WINDOW, "No display available"))?;
    apply(&win, &safe)
}

/// Bring the overlay back onto a connected display if it is somewhere the room cannot see it;
/// whether it was moved. For the interface, when it needs the captions where the room can see
/// them without waiting for the display watcher — before "Move overlay", for one, which is no
/// use on a window nobody can find.
#[tauri::command]
pub async fn recover_overlay_placement(app: AppHandle) -> Result<bool, AppError> {
    let win = overlay_window(&app)?;
    recover(&win, &screens(&app)?)
}

// The overlays' own placement commands, used in move mode. Each acts on the overlay that calls
// it and nothing else: the core window setters they replace take any window's label, so an
// overlay granted them could move or resize the operator window too (B4).

/// Arrow-key nudge, in whole physical pixels: finer than a mouse drag can manage.
#[tauri::command]
pub async fn nudge_overlay(window: WebviewWindow, dx: i32, dy: i32) -> Result<(), AppError> {
    let win = overlay::itself(window)?;
    let at = current_placement(&win)?;
    win.set_position(PhysicalPosition::new(
        at.x.saturating_add(dx),
        at.y.saturating_add(dy),
    ))
    .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))
}

/// A whole number of physical pixels from a computed length, which is clamped first.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=16384, and NaN saturates to 0"
)]
fn pixels(length: f64) -> u32 {
    length.round().clamp(0.0, 16384.0) as u32
}

/// The shallow subtitle strip "Snap to bottom" makes on `display`: the display's width less a
/// 48-pixel margin each side, `strip_height` tall (logical pixels, as the overlay measures its
/// lines) but never taller than the display less 80, sitting 40 above its bottom edge. The
/// margins are logical too, so the strip looks the same on a laptop at 150% and a projector at
/// 100%. The whole display rather than its work area: the strip sits where subtitles do, and a
/// projector rarely has a taskbar.
fn bottom_strip(display: &Display, strip_height: f64) -> Placement {
    bottom_strip_in(&display.bounds(), display.scale, strip_height)
}

/// The same bottom strip fitted inside `area` — either the whole display for Snap to bottom, or
/// its usable work area for a brand-new overlay so it stays clear of the Dock and taskbar.
fn bottom_strip_in(area: &Placement, scale: f64, strip_height: f64) -> Placement {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let logical_width = f64::from(area.width) / scale;
    let logical_height = f64::from(area.height) / scale;
    let strip = if strip_height.is_finite() {
        strip_height
    } else {
        1.0
    };
    let height = strip.min((logical_height - 80.0).max(1.0)).max(1.0).round();
    let width = (logical_width - 96.0).max(1.0).round();
    let height = pixels(height * scale);
    let below = pixels(40.0 * scale);
    Placement {
        x: area.x.saturating_add_unsigned(pixels(48.0 * scale)),
        y: area
            .y
            .saturating_add_unsigned(area.height.saturating_sub(height.saturating_add(below))),
        width: pixels(width * scale),
        height,
    }
}

/// Where a new overlay window starts on `screen`: along the bottom of its usable work area so
/// captions stay clear of the macOS Dock and the Windows taskbar on first launch (#441). Falls
/// back to the whole display when the platform reports an empty work area.
fn default_overlay_placement(screen: &Screen, strip_height: f64) -> Placement {
    let area = if screen.work_area.width > 0 && screen.work_area.height > 0 {
        screen.work_area
    } else {
        screen.display.bounds()
    };
    bottom_strip_in(&area, screen.display.scale, strip_height)
}

/// Where a new overlay window starts: the bottom strip of the primary display's usable work area,
/// at the height it was created with (`tauri.conf.json`), where subtitles are read without
/// overlapping the Dock or taskbar. A placement remembered from an earlier launch replaces it as
/// the operator window mounts (`overlayController.svelte.ts`), so this is what a first launch, or
/// a cleared placement, shows. Centred, as the window is created, captions sat in the middle of
/// the slides and over the app's own dialogs.
pub fn place_new_overlay(app: &AppHandle) -> Result<(), AppError> {
    let win = overlay_window(app)?;
    let monitor = app
        .primary_monitor()
        .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))?;
    let Some(monitor) = monitor.or(win
        .current_monitor()
        .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))?)
    else {
        return Ok(());
    };
    let size = win
        .inner_size()
        .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))?;
    // What it was created at, so by the display's scale alone.
    let scale = monitor.scale_factor();
    let height = if scale.is_finite() && scale > 0.0 {
        f64::from(size.height) / scale
    } else {
        f64::from(size.height)
    };
    let screen = Screen::of(&monitor, Some(&monitor));
    apply(&win, &default_overlay_placement(&screen, height))
}

/// Stretch the overlay across the display it is on, as a strip along the bottom; see
/// `bottom_strip`.
#[tauri::command]
pub async fn snap_overlay_to_bottom(
    window: WebviewWindow,
    strip_height: f64,
) -> Result<(), AppError> {
    let win = overlay::itself(window)?;
    let Some(monitor) = win
        .current_monitor()
        .map_err(|e| AppError::with(id::OVERLAY_WINDOW, e))?
    else {
        return Ok(());
    };
    apply(&win, &bottom_strip(&Display::of(&monitor), strip_height))
}

/// Whether Escape may put the overlay back where move mode found it: only while that is still
/// on a display. A projector pulled out during move mode takes it away; the watcher has already
/// brought the window onto a screen that is there, and putting it back would strand it again.
/// When the displays cannot be read (`None`), it goes back, as it did before Escape looked.
fn may_return_to(entry: &Placement, screens: Option<&[Screen]>) -> bool {
    screens.is_none_or(|screens| on_a_display(entry, screens))
}

/// Where Escape puts the overlay back, or `None` to leave it where it is. `entry` comes from
/// the overlay, the less trusted window, so it gets no size a restore would not give it: held
/// between the floor and `MAX_SIDE`, then put back as `restored` puts a remembered placement
/// back, as it was if the room can see it there and rescued if not. Only while it is still on
/// a display (`may_return_to`); with displays that cannot be read, sized and nothing more.
fn undo_target(entry: &Placement, screens: Option<&[Screen]>) -> Option<Placement> {
    let entry = sized(entry);
    if !may_return_to(&entry, screens) {
        return None;
    }
    match screens {
        Some(screens) => restored(&entry, screens),
        None => Some(entry),
    }
}

/// Escape in move mode: put the overlay back at `entry`, where move mode found it, unless that
/// is on a display that has gone; whether it was moved. See `undo_target`.
#[tauri::command]
pub async fn undo_overlay_move(window: WebviewWindow, entry: Placement) -> Result<bool, AppError> {
    let win = overlay::itself(window)?;
    let screens = screens(win.app_handle())
        .inspect_err(|error| tracing::warn!("displays could not be read: {error}"))
        .ok();
    let Some(target) = undo_target(&entry, screens.as_deref()) else {
        return Ok(false);
    };
    apply(&win, &target)?;
    Ok(true)
}

/// How often the display watcher looks at the connected displays. Windows has no display-change
/// notification that reaches a Tauri app without a window procedure of its own, and once a
/// second is soon enough for an operator who has just pulled a cable and costs one monitor
/// enumeration.
const DISPLAY_POLL: Duration = Duration::from_secs(1);

/// Decides when a display change has settled enough to act on.
///
/// Plugging a display in or out, or switching Windows' projection mode, passes through
/// several arrangements in a second or two: displays appear before their work area does, a
/// resolution is tried and changed. Acting on each would move the overlay more than once and
/// tell the interface about layouts that never really existed. So a new signature has to be
/// seen on two polls in a row before it counts.
#[derive(Debug, Default)]
struct Settle {
    /// The arrangement last acted on; the first poll's, until something changes.
    acted: Option<String>,
    /// A different arrangement seen on the previous poll, waiting for a second sighting.
    candidate: Option<String>,
}

impl Settle {
    /// Record one poll; whether it completes a change worth acting on. The first poll only
    /// records where the app started: the interface restores its own placement at launch.
    fn observe(&mut self, signature: String) -> bool {
        let Some(acted) = &self.acted else {
            self.acted = Some(signature);
            return false;
        };
        if *acted == signature {
            // Back to where it was: whatever flickered past is forgotten.
            self.candidate = None;
            return false;
        }
        if self.candidate.as_ref() == Some(&signature) {
            self.acted = Some(signature);
            self.candidate = None;
            return true;
        }
        self.candidate = Some(signature);
        false
    }
}

/// Start the background loop that follows display changes for the lifetime of the app.
///
/// When the displays settle into a new arrangement, the overlay is first brought back onto
/// one of them if it was stranded, and then `events::DISPLAYS_CHANGED` carries the new layout
/// signature to the interface, which can restore the placement it remembers for that layout.
/// Stops if the overlay window is destroyed. A failed poll or rescue is logged and the loop
/// carries on: losing the watcher would only bring back the problem it exists for.
pub fn spawn_display_watcher(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(DISPLAY_POLL);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut settle = Settle::default();
        // A failure that repeats every second is reported once, not once a second.
        let mut failing = false;
        loop {
            ticker.tick().await;
            let Some(window) = app.get_webview_window(OVERLAY_LABEL) else {
                break;
            };
            // One hop to the main thread per poll, as `overlay::spawn_topmost_keeper` makes:
            // there the monitor and window calls are answered inline, where from this worker
            // each was a blocking round trip of its own. The settle state travels with it and
            // comes back with the answer, which is awaited rather than blocked on.
            let (answer, answered) = tokio::sync::oneshot::channel();
            let main = app.clone();
            let hop = app.run_on_main_thread(move || {
                let found = poll_displays(&main, &window, &mut settle);
                let _ = answer.send((settle, found));
            });
            let answer = match hop {
                Ok(()) => answered.await.ok(),
                Err(_) => None,
            };
            // The event loop has gone: the app is quitting.
            let Some((returned, found)) = answer else {
                break;
            };
            settle = returned;
            let layout = match found {
                Polled::Unreadable(error) => {
                    if failing {
                        tracing::debug!("displays could not be read: {error}");
                    } else {
                        tracing::warn!("displays could not be read: {error}");
                    }
                    failing = true;
                    continue;
                }
                Polled::Unchanged => {
                    failing = false;
                    continue;
                }
                Polled::Changed { moved, layout } => {
                    failing = false;
                    match moved {
                        Ok(true) => {
                            tracing::info!("displays changed; caption overlay moved back on screen")
                        }
                        Ok(false) => {
                            tracing::debug!("displays changed; caption overlay still on screen")
                        }
                        Err(error) => {
                            tracing::warn!("caption overlay could not be moved back: {error}")
                        }
                    }
                    layout
                }
            };
            // Broadcast, like every other core event; see the comment in `lib.rs`.
            if let Err(error) = app.emit(events::DISPLAYS_CHANGED, layout) {
                tracing::warn!("display change could not be announced: {error}");
            }
        }
    });
}

/// What one poll of the display watcher found.
enum Polled {
    Unreadable(AppError),
    /// No change worth acting on yet, or no display at all for a moment.
    Unchanged,
    /// The displays settled into a new arrangement: whether the overlay had to be moved back
    /// onto one, and the new layout signature for the interface.
    Changed {
        moved: Result<bool, AppError>,
        layout: String,
    },
}

/// One poll: read the displays and, once a change has settled, bring the overlay back onto
/// one. On the main thread, where each of these calls is answered without a round trip.
fn poll_displays(app: &AppHandle, window: &WebviewWindow, settle: &mut Settle) -> Polled {
    let screens = match screens(app) {
        Ok(screens) => screens,
        Err(error) => return Polled::Unreadable(error),
    };
    // Mid-switch, Windows can briefly report no display at all. That is not a layout anyone
    // can place captions on, so it is neither acted on nor remembered.
    if screens.is_empty() || !settle.observe(change_signature(&screens)) {
        return Polled::Unchanged;
    }
    let moved = recover(window, &screens);
    let displays: Vec<Display> = screens.iter().map(|s| s.display).collect();
    Polled::Changed {
        moved,
        layout: layout_signature(&displays),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_monitor_and_extreme_sizes_stay_in_work_area() {
        let bounds = Placement {
            x: -1920,
            y: 0,
            width: 1920,
            height: 1040,
        };
        let safe = fit(
            &Placement {
                x: i32::MAX,
                y: i32::MIN,
                width: u32::MAX,
                height: 0,
            },
            &bounds,
        );
        assert_eq!(
            (safe.x, safe.y, safe.width, safe.height),
            (-1920, 0, 1920, 160)
        );
    }

    const LAPTOP: Display = Display {
        x: 0,
        y: 0,
        width: 2560,
        height: 1600,
        scale: 1.5,
    };
    const PROJECTOR: Display = Display {
        x: 2560,
        y: 0,
        width: 1920,
        height: 1080,
        scale: 1.0,
    };

    #[test]
    fn the_layout_signature_ignores_the_order_monitors_are_listed_in() {
        assert_eq!(
            layout_signature(&[LAPTOP, PROJECTOR]),
            layout_signature(&[PROJECTOR, LAPTOP])
        );
        assert_eq!(
            layout_signature(&[PROJECTOR, LAPTOP]),
            "0,0 2560x1600 150%; 2560,0 1920x1080 100%"
        );
    }

    #[test]
    fn the_layout_signature_changes_with_a_display_position_size_or_scale() {
        let base = layout_signature(&[LAPTOP, PROJECTOR]);
        let moved = Display {
            x: -1920,
            ..PROJECTOR
        };
        let resized = Display {
            width: 1280,
            height: 720,
            ..PROJECTOR
        };
        let rescaled = Display {
            scale: 1.25,
            ..PROJECTOR
        };
        let variants = [
            layout_signature(&[LAPTOP]),
            layout_signature(&[LAPTOP, moved]),
            layout_signature(&[LAPTOP, resized]),
            layout_signature(&[LAPTOP, rescaled]),
        ];
        for variant in &variants {
            assert_ne!(variant, &base);
        }
        // …and from each other: no two of these layouts share a remembered placement.
        let mut distinct = variants.to_vec();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(distinct.len(), variants.len());
    }

    #[test]
    fn a_scale_factor_a_rounding_error_away_names_the_same_layout() {
        let drifted = Display {
            scale: 120.0 / 96.0 + 1e-9,
            ..PROJECTOR
        };
        let exact = Display {
            scale: 1.25,
            ..PROJECTOR
        };
        assert_eq!(layout_signature(&[drifted]), layout_signature(&[exact]));
    }

    /// The laptop on its own, as the room has it once the projector cable is out: primary,
    /// with an 80-pixel taskbar along the bottom.
    pub(super) const LAPTOP_SCREEN: Screen = Screen {
        display: LAPTOP,
        work_area: Placement {
            x: 0,
            y: 0,
            width: 2560,
            height: 1520,
        },
        primary: true,
    };
    pub(super) const PROJECTOR_SCREEN: Screen = Screen {
        display: PROJECTOR,
        work_area: Placement {
            x: 2560,
            y: 0,
            width: 1920,
            height: 1032,
        },
        primary: false,
    };

    /// A caption strip along the bottom of whichever display it was placed on.
    fn strip(x: i32, y: i32) -> Placement {
        Placement {
            x,
            y,
            width: 1600,
            height: 200,
        }
    }

    fn inside(rect: &Placement, area: &Placement) -> bool {
        i64::from(rect.x) >= i64::from(area.x)
            && i64::from(rect.y) >= i64::from(area.y)
            && i64::from(rect.x) + i64::from(rect.width)
                <= i64::from(area.x) + i64::from(area.width)
            && i64::from(rect.y) + i64::from(rect.height)
                <= i64::from(area.y) + i64::from(area.height)
    }

    #[test]
    fn an_overlay_left_on_a_removed_projector_comes_back_to_the_laptop() {
        let on_projector = strip(2720, 820);
        assert_eq!(
            rescue(&on_projector, &[LAPTOP_SCREEN, PROJECTOR_SCREEN]),
            None
        );

        let rescued = rescue(&on_projector, &[LAPTOP_SCREEN]).expect("reported as moved");
        assert!(inside(&rescued, &LAPTOP_SCREEN.work_area), "{rescued:?}");
        assert_eq!((rescued.width, rescued.height), (1600, 200));
        assert!(usable(&rescued, &[LAPTOP_SCREEN]));
    }

    #[test]
    fn an_overlay_already_on_the_laptop_is_left_alone() {
        assert_eq!(rescue(&strip(480, 1200), &[LAPTOP_SCREEN]), None);
        // Over the taskbar is the operator's choice, not a stranded window.
        assert_eq!(rescue(&strip(480, 1450), &[LAPTOP_SCREEN]), None);
        assert_eq!(
            rescue(&strip(480, 1200), &[PROJECTOR_SCREEN, LAPTOP_SCREEN]),
            None
        );
    }

    #[test]
    fn an_overlay_stretched_across_both_displays_on_purpose_is_left_alone() {
        // Centre on the laptop, wider than either display, inside the desktop both make.
        let across = Placement {
            x: 1280,
            y: 900,
            width: 2560,
            height: 160,
        };
        assert_eq!(rescue(&across, &[LAPTOP_SCREEN, PROJECTOR_SCREEN]), None);
        // …until the projector goes, and the desktop with it.
        assert!(rescue(&across, &[LAPTOP_SCREEN]).is_some());
    }

    /// #236: a strip reaching from the laptop onto the projector kept its centre on the laptop
    /// and its width under the laptop's once the projector went, so it stayed with 860 of its
    /// 1920 pixels on no display. More than two fifths off: it is rescued.
    #[test]
    fn a_strip_left_hanging_off_the_laptop_by_an_unplugged_projector_is_rescued() {
        let hanging = Placement {
            x: 1500,
            y: 800,
            width: 1920,
            height: 200,
        };
        // Stretched across both displays on purpose, with nothing off either: left alone.
        assert_eq!(rescue(&hanging, &[LAPTOP_SCREEN, PROJECTOR_SCREEN]), None);
        assert_eq!(
            restored(&hanging, &[LAPTOP_SCREEN, PROJECTOR_SCREEN]),
            Some(hanging)
        );
        // The projector gone: back on the laptop, its size kept.
        assert!(on_a_display(&hanging, &[LAPTOP_SCREEN]));
        assert_eq!(
            rescue(&hanging, &[LAPTOP_SCREEN]),
            Some(Placement { x: 640, ..hanging })
        );
        // Running a little off the laptop's edge, a third of it off, is still the operator's.
        assert_eq!(rescue(&strip(1500, 800), &[LAPTOP_SCREEN]), None);
    }

    #[test]
    fn projectors_left_of_and_above_the_laptop_are_rescued_from() {
        let left = Screen {
            display: Display {
                x: -1920,
                ..PROJECTOR
            },
            work_area: Placement {
                x: -1920,
                ..PROJECTOR_SCREEN.work_area
            },
            primary: false,
        };
        let above = Screen {
            display: Display {
                x: 0,
                y: -1080,
                ..PROJECTOR
            },
            work_area: Placement {
                x: 0,
                y: -1080,
                ..PROJECTOR_SCREEN.work_area
            },
            primary: false,
        };
        for (projector, window) in [(left, strip(-1760, 820)), (above, strip(160, -260))] {
            assert_eq!(rescue(&window, &[LAPTOP_SCREEN, projector]), None);
            let rescued = rescue(&window, &[LAPTOP_SCREEN]).expect("reported as moved");
            assert!(inside(&rescued, &LAPTOP_SCREEN.work_area), "{rescued:?}");
        }
    }

    #[test]
    fn an_overlay_bigger_than_the_remaining_display_is_shrunk_to_fit() {
        // Stretched across where both displays were, centre on the laptop, too wide for it.
        let wide = Placement {
            x: 0,
            y: 1300,
            width: 4480,
            height: 200,
        };
        let rescued = rescue(&wide, &[LAPTOP_SCREEN]).expect("reported as moved");
        assert_eq!(
            rescued,
            Placement {
                x: 0,
                y: 1300,
                width: 2560,
                height: 200,
            }
        );

        let huge = Placement {
            x: 0,
            y: 0,
            width: 3840,
            height: 2160,
        };
        let rescued = rescue(&huge, &[LAPTOP_SCREEN]).expect("reported as moved");
        assert_eq!(rescued, LAPTOP_SCREEN.work_area);
    }

    #[test]
    fn a_centre_on_no_display_goes_to_the_nearest_not_the_primary() {
        // Past the right edge of the projector: the projector is nearer than the laptop.
        let rescued = rescue(&strip(5200, 400), &[LAPTOP_SCREEN, PROJECTOR_SCREEN]).expect("moved");
        assert!(inside(&rescued, &PROJECTOR_SCREEN.work_area), "{rescued:?}");

        // Exactly between two displays: the primary wins, even listed second.
        let side = |x: i32, primary: bool| Screen {
            display: Display {
                x,
                y: 0,
                width: 1000,
                height: 1000,
                scale: 1.0,
            },
            work_area: Placement {
                x,
                y: 0,
                width: 1000,
                height: 1000,
            },
            primary,
        };
        let gap = Placement {
            x: 1300,
            y: 400,
            width: 400,
            height: 200,
        };
        let rescued = rescue(&gap, &[side(2001, false), side(0, true)]).expect("moved");
        assert!(inside(&rescued, &side(0, true).work_area), "{rescued:?}");
        // …and without a primary, the first listed.
        let rescued = rescue(&gap, &[side(2001, false), side(0, false)]).expect("moved");
        assert!(
            inside(&rescued, &side(2001, false).work_area),
            "{rescued:?}"
        );
    }

    #[test]
    fn extreme_coordinates_do_not_overflow() {
        let far = |x: i32, y: i32| Screen {
            display: Display {
                x,
                y,
                width: 1920,
                height: 1080,
                scale: 1.0,
            },
            work_area: Placement {
                x,
                y,
                width: 1920,
                height: 1040,
            },
            primary: false,
        };
        let corners = [
            far(i32::MIN, i32::MIN),
            far(i32::MAX - 1920, i32::MAX - 1080),
        ];
        for window in [
            Placement {
                x: i32::MAX,
                y: i32::MAX,
                width: u32::MAX,
                height: u32::MAX,
            },
            Placement {
                x: i32::MIN,
                y: i32::MIN,
                width: u32::MAX,
                height: 0,
            },
            Placement {
                x: i32::MIN,
                y: i32::MAX,
                width: u32::MAX,
                height: 1,
            },
        ] {
            let rescued = rescue(&window, &corners).expect("moved");
            assert!(
                corners.iter().any(|c| inside(&rescued, &c.work_area)),
                "{rescued:?}"
            );
        }
        assert_eq!(
            distance_squared((i64::MIN / 4, i64::MIN / 4), &corners[1].display.bounds()).signum(),
            1
        );
    }

    #[test]
    fn with_no_display_there_is_nothing_to_rescue_onto() {
        assert_eq!(rescue(&strip(2720, 820), &[]), None);
        assert_eq!(restored(&strip(2720, 820), &[]), None);
    }

    /// B10: restoring used to fit the rectangle to the monitor under its top-left corner.
    #[test]
    fn a_restored_strip_across_both_displays_keeps_its_width() {
        let across = Placement {
            x: 1280,
            y: 900,
            width: 2560,
            height: 160,
        };
        assert_eq!(
            restored(&across, &[LAPTOP_SCREEN, PROJECTOR_SCREEN]),
            Some(across)
        );
    }

    #[test]
    fn a_restored_placement_the_room_can_see_goes_back_as_it_was_made() {
        let screens = [LAPTOP_SCREEN, PROJECTOR_SCREEN];
        // Over the laptop's taskbar, and running a little off the projector's right edge: the
        // operator's choices, which a restore does not second-guess.
        for placement in [strip(480, 1450), strip(3500, 880)] {
            assert_eq!(restored(&placement, &screens), Some(placement));
        }
    }

    #[test]
    fn a_restored_placement_for_a_missing_projector_is_rescued_onto_the_laptop() {
        let on_projector = strip(2720, 820);
        let back = restored(&on_projector, &[LAPTOP_SCREEN]).expect("a display to go to");
        assert_eq!(Some(back), rescue(&on_projector, &[LAPTOP_SCREEN]));
        assert!(inside(&back, &LAPTOP_SCREEN.work_area), "{back:?}");
    }

    #[test]
    fn a_restored_placement_is_never_smaller_than_the_floor() {
        let speck = Placement {
            x: 100,
            y: 100,
            width: 1,
            height: 1,
        };
        assert_eq!(
            restored(&speck, &[LAPTOP_SCREEN]),
            Some(Placement {
                width: MIN_WIDTH,
                height: MIN_HEIGHT,
                ..speck
            })
        );
    }

    /// Escape's check, which the overlay made itself before it lost `available_monitors`.
    #[test]
    fn escape_returns_the_overlay_only_to_a_display_that_is_still_there() {
        let entry = Placement {
            x: 2608,
            y: 880,
            width: 1824,
            height: 160,
        };
        assert!(may_return_to(
            &entry,
            Some(&[LAPTOP_SCREEN, PROJECTOR_SCREEN])
        ));
        // The projector unplugged mid-move, and the moment Windows reports no display at all.
        assert!(!may_return_to(&entry, Some(&[LAPTOP_SCREEN])));
        assert!(!may_return_to(&entry, Some(&[])));
        // Displays that cannot be read: back it goes, as before.
        assert!(may_return_to(&entry, None));
    }

    /// #236: the overlay sends Escape's entry, and it used to be applied at whatever size it
    /// named. A zero-size one centred on a display gets the floor `restored` gives.
    #[test]
    fn escape_never_puts_the_overlay_back_smaller_than_the_floor() {
        let zero = Placement {
            x: 1280,
            y: 800,
            width: 0,
            height: 0,
        };
        let floored = Placement {
            width: MIN_WIDTH,
            height: MIN_HEIGHT,
            ..zero
        };
        assert_eq!(undo_target(&zero, Some(&[LAPTOP_SCREEN])), Some(floored));
        assert_eq!(undo_target(&zero, None), Some(floored));
    }

    /// …and an oversized one is capped, then fitted to the display like any placement the room
    /// could not see whole.
    #[test]
    fn escape_never_puts_the_overlay_back_larger_than_a_display_allows() {
        // Capped to 16384 a side, its centre is on the laptop.
        let huge = Placement {
            x: 1280 - 8192,
            y: 800 - 8192,
            width: 40_000,
            height: u32::MAX,
        };
        assert_eq!(
            undo_target(&huge, Some(&[LAPTOP_SCREEN])),
            Some(LAPTOP_SCREEN.work_area)
        );
        let capped = undo_target(&huge, None).expect("put back");
        assert_eq!((capped.width, capped.height), (MAX_SIDE, MAX_SIDE));
        // An entry the room can see goes back exactly as it was, and one on a display that has
        // gone stays where the watcher left the overlay.
        let entry = strip(480, 1200);
        assert_eq!(undo_target(&entry, Some(&[LAPTOP_SCREEN])), Some(entry));
        assert_eq!(undo_target(&strip(2720, 820), Some(&[LAPTOP_SCREEN])), None);
    }

    #[test]
    fn being_on_a_display_goes_by_the_centre_not_by_any_overlap() {
        let screens = [LAPTOP_SCREEN];
        // Mostly off the laptop's right edge: a sliver an operator cannot see or take hold of.
        let hanging = Placement {
            x: 2400,
            y: 700,
            width: 1000,
            height: 200,
        };
        assert!(!on_a_display(&hanging, &screens));
        // Mostly on it, with a corner hanging off.
        assert!(on_a_display(&Placement { x: 1800, ..hanging }, &screens));
        // The right and bottom edges are off the display.
        let point = |x: i32, y: i32| Placement {
            x,
            y,
            width: 0,
            height: 0,
        };
        assert!(on_a_display(&point(0, 0), &screens));
        assert!(on_a_display(&point(2559, 1599), &screens));
        assert!(!on_a_display(&point(2560, 800), &screens));
        assert!(!on_a_display(&point(1280, 1600), &screens));
    }

    #[test]
    fn snap_to_bottom_makes_a_strip_along_the_bottom_of_the_display() {
        // A projector at 100%: the margins are pixels as they are.
        assert_eq!(
            bottom_strip(&PROJECTOR, 120.0),
            Placement {
                x: 2560 + 48,
                y: 1080 - 120 - 40,
                width: 1920 - 96,
                height: 120,
            }
        );
        // The laptop at 150%: the same strip in logical pixels, so half as many again. The width
        // is whole in logical pixels first, as the overlay used to set it: 1611 of them.
        assert_eq!(
            bottom_strip(&LAPTOP, 120.0),
            Placement {
                x: 72,
                y: 1600 - 180 - 60,
                width: 2417,
                height: 180,
            }
        );
    }

    /// #441: default placement on startup stays inside the usable work area so captions do not
    /// overlap the macOS Dock or the Windows taskbar.
    #[test]
    fn default_overlay_placement_stays_clear_of_dock_and_taskbar() {
        // Mac Studio 1920x1080 with 30px menu bar and 90px Dock at the bottom.
        let mac = Screen {
            display: Display {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                scale: 1.0,
            },
            work_area: Placement {
                x: 0,
                y: 30,
                width: 1920,
                height: 960,
            },
            primary: true,
        };
        let placed = default_overlay_placement(&mac, 160.0);
        assert_eq!(
            placed,
            Placement {
                x: 48,
                y: 790,
                width: 1824,
                height: 160,
            }
        );
        assert!(inside(&placed, &mac.work_area), "{placed:?}");

        // Windows laptop at 150% with an 80px taskbar along the bottom.
        let win_placed = default_overlay_placement(&LAPTOP_SCREEN, 160.0);
        assert!(
            inside(&win_placed, &LAPTOP_SCREEN.work_area),
            "{win_placed:?}"
        );
        assert_eq!(
            win_placed,
            Placement {
                x: 72,
                y: 1520 - 240 - 60,
                width: 2417,
                height: 240,
            }
        );

        // An empty work area falls back to the full display bounds.
        let empty_work = Screen {
            work_area: Placement {
                x: 0,
                y: 0,
                width: 0,
                height: 0,
            },
            ..mac
        };
        assert_eq!(
            default_overlay_placement(&empty_work, 160.0),
            bottom_strip(&mac.display, 160.0)
        );
    }

    #[test]
    fn snap_to_bottom_never_runs_past_the_display() {
        let short = Display {
            height: 300,
            ..PROJECTOR
        };
        // Taller than the display allows: the display less 80, sitting 40 above its bottom.
        assert_eq!(bottom_strip(&short, 1000.0).height, 220);
        assert_eq!(bottom_strip(&short, 1000.0).y, 40);
        // Nonsense from the page gives a one-pixel strip rather than a panic or a giant.
        for height in [f64::NAN, f64::INFINITY, -50.0, 0.0] {
            let strip = bottom_strip(&PROJECTOR, height);
            assert_eq!(strip.height, 1, "{height}");
            assert!(strip.y < 1080, "{height}");
        }
        // A scale factor that cannot be one counts as 100%.
        let unscaled = Display {
            scale: 0.0,
            ..PROJECTOR
        };
        assert_eq!(
            bottom_strip(&unscaled, 120.0),
            bottom_strip(&PROJECTOR, 120.0)
        );
    }

    #[test]
    fn the_change_signature_sees_a_work_area_the_layout_signature_ignores() {
        let taskbar_moved = Screen {
            work_area: Placement {
                x: 80,
                y: 0,
                width: 2480,
                height: 1600,
            },
            ..LAPTOP_SCREEN
        };
        assert_eq!(
            layout_signature(&[LAPTOP_SCREEN.display]),
            layout_signature(&[taskbar_moved.display])
        );
        assert_ne!(
            change_signature(&[LAPTOP_SCREEN]),
            change_signature(&[taskbar_moved])
        );
        assert_eq!(
            change_signature(&[LAPTOP_SCREEN, PROJECTOR_SCREEN]),
            change_signature(&[PROJECTOR_SCREEN, LAPTOP_SCREEN])
        );
    }

    #[test]
    fn a_change_counts_once_it_holds_for_two_polls() {
        let mut settle = Settle::default();
        // The layout the app started on is a baseline, not a change.
        assert!(!settle.observe("a".into()));
        assert!(!settle.observe("a".into()));
        // A flicker that goes back is ignored.
        assert!(!settle.observe("b".into()));
        assert!(!settle.observe("a".into()));
        // Hot-plugging passes through an arrangement on its way to the one that stays.
        assert!(!settle.observe("b".into()));
        assert!(!settle.observe("c".into()));
        assert!(settle.observe("c".into()));
        // Acted on once, not on every poll after.
        assert!(!settle.observe("c".into()));
        assert!(!settle.observe("a".into()));
        assert!(settle.observe("a".into()));
    }
}
