//! The operator window, made to fit the display it opens on.
//!
//! `tauri.conf.json` opens it at 1200×820 with a 980×660 minimum, sized for the layout. A
//! smaller work area (a 1366×768 laptop, 125 % scaling on a 1080p one, or a 1024×768 projector
//! with Ubuntu's dock beside it) leaves the title bar and the right-hand column off the screen,
//! and no window manager can bring them back while the minimum is larger than the work area.
//! So at launch the window is shrunk to the work area, its minimum with it when need be, and
//! centred there. A window that already fits is left exactly as the system placed it.
//!
//! On Linux it can also open too small for its page (`textscale::page_scale`). Then it is made
//! larger, as far as the work area goes.

use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::lifecycle::OPERATOR_LABEL;
use crate::textscale::page_scale;

/// A width and a height in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Size {
    width: u32,
    height: u32,
}

/// What the window becomes: its inner size, its minimum and its outer position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fitted {
    inner: Size,
    min: Size,
    x: i32,
    y: i32,
}

/// The work area: where windows may go, without the taskbar, dock or top bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Area {
    x: i32,
    y: i32,
    size: Size,
}

/// The fitted window, or `None` when it already fits. `frame` is what the window manager adds
/// around the inner size (title bar and borders); the inner size is what `set_size` sets.
fn fit(inner: Size, frame: Size, min: Size, area: Area) -> Option<Fitted> {
    let room = Size {
        width: area.size.width.saturating_sub(frame.width),
        height: area.size.height.saturating_sub(frame.height),
    };
    if inner.width <= room.width && inner.height <= room.height {
        return None;
    }
    let inner = Size {
        width: inner.width.min(room.width),
        height: inner.height.min(room.height),
    };
    let min = Size {
        width: min.width.min(inner.width),
        height: min.height.min(inner.height),
    };
    Some(centred(inner, frame, min, area))
}

/// A window that fits, in the middle of the work area.
fn centred(inner: Size, frame: Size, min: Size, area: Area) -> Fitted {
    // What is left over is never negative.
    let spare =
        |area: u32, window: u32| i32::try_from(area.saturating_sub(window) / 2).unwrap_or(0);
    Fitted {
        inner,
        min,
        x: area.x + spare(area.size.width, inner.width + frame.width),
        y: area.y + spare(area.size.height, inner.height + frame.height),
    }
}

/// What the window manager adds above a window whose frame it has not drawn yet, in logical
/// pixels: a little more than GNOME's 37 px title bar, so the fitted window is never taller
/// than the work area once it has one.
const UNDRAWN_TITLE_BAR: f64 = 48.0;

/// The size and minimum `tauri.conf.json` gives the operator window, in physical pixels at
/// `scale`. Read from the configuration rather than the window: at launch on Linux the window
/// has not been laid out yet, and reports a size it does not have.
fn configured(app: &AppHandle, scale: f64) -> (Size, Size) {
    let window = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == OPERATOR_LABEL);
    let physical = |logical: f64| {
        let pixels = (logical * scale).round();
        // A configured size is a few hundred pixels: the cast cannot truncate.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let pixels = pixels.max(0.0) as u32;
        pixels
    };
    let size = |w: Option<f64>, h: Option<f64>| Size {
        width: physical(w.unwrap_or(0.0)),
        height: physical(h.unwrap_or(0.0)),
    };
    (
        size(window.map(|w| w.width), window.map(|w| w.height)),
        size(
            window.and_then(|w| w.min_width),
            window.and_then(|w| w.min_height),
        ),
    )
}

/// What the window manager adds around the window, from its inner and outer sizes. Before the
/// window is mapped, GTK on X11 reports an outer size that has nothing to do with the window (a
/// frame of four billion pixels was seen), and no title bar at all: a frame larger than
/// `UNDRAWN_TITLE_BAR` on either side counts as unknown, and an unknown or missing title bar
/// is reserved at that height.
fn frame(inner: PhysicalSize<u32>, outer: PhysicalSize<u32>, scale: f64) -> Size {
    let title_bar = (UNDRAWN_TITLE_BAR * scale).round();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let title_bar = title_bar.max(0.0) as u32;
    let width = outer.width.saturating_sub(inner.width);
    let height = outer.height.saturating_sub(inner.height);
    Size {
        width: if width > title_bar { 0 } else { width },
        height: if height == 0 || height > title_bar * 2 {
            title_bar
        } else {
            height
        },
    }
}

fn apply(window: &WebviewWindow) -> tauri::Result<()> {
    let monitor = match window.current_monitor()? {
        Some(monitor) => Some(monitor),
        None => match window.primary_monitor()? {
            Some(monitor) => Some(monitor),
            None => window.available_monitors()?.into_iter().next(),
        },
    };
    let Some(monitor) = monitor else {
        tracing::info!("no display found to fit the operator window to");
        return Ok(());
    };
    let work = monitor.work_area();
    let area = Area {
        x: work.position.x,
        y: work.position.y,
        size: Size {
            width: work.size.width,
            height: work.size.height,
        },
    };
    let display = monitor.scale_factor();
    let scale = page_scale(display);
    let (opened, _) = configured(window.app_handle(), display);
    let (configured, min) = configured(window.app_handle(), scale);
    // The larger of the two, so a window the system already made bigger is measured as it is.
    let reported = window.inner_size()?;
    let inner = Size {
        width: configured.width.max(reported.width),
        height: configured.height.max(reported.height),
    };
    let outer = window.outer_size()?;
    let frame = frame(reported, outer, scale);
    tracing::info!(
        "operator window {}x{} (reported {}x{}, outer {}x{}, frame {}x{}) on a work area of {}x{} at {},{}",
        inner.width,
        inner.height,
        reported.width,
        reported.height,
        outer.width,
        outer.height,
        frame.width,
        frame.height,
        area.size.width,
        area.size.height,
        area.x,
        area.y
    );
    let grown = || (configured != opened).then(|| centred(inner, frame, min, area));
    let Some(fitted) = fit(inner, frame, min, area).or_else(grown) else {
        return Ok(());
    };
    // A work area smaller than the frame itself: nothing sensible to fit, so leave it alone.
    if fitted.inner.width == 0 || fitted.inner.height == 0 {
        return Ok(());
    }
    tracing::info!(
        "the operator window is made {}x{}, for its work area and a page scale of {scale}",
        fitted.inner.width,
        fitted.inner.height
    );
    // The minimum first: a size below the old minimum would be refused.
    window.set_min_size(Some(PhysicalSize::new(fitted.min.width, fitted.min.height)))?;
    window.set_size(PhysicalSize::new(fitted.inner.width, fitted.inner.height))?;
    window.set_position(PhysicalPosition::new(fitted.x, fitted.y))
}

/// Shrink the operator window to its display's work area if it does not fit, or make it as large
/// as its page is drawn. Called once at launch; a failure leaves the window as it was and is only
/// logged.
pub fn fit_operator_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window(OPERATOR_LABEL) else {
        return;
    };
    if let Err(error) = apply(&window) {
        tracing::warn!("could not fit the operator window to the display: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Size = Size {
        width: 1200,
        height: 820,
    };
    const MIN: Size = Size {
        width: 980,
        height: 660,
    };
    const TITLE_BAR: Size = Size {
        width: 0,
        height: 37,
    };

    fn area(x: i32, y: i32, width: u32, height: u32) -> Area {
        Area {
            x,
            y,
            size: Size { width, height },
        }
    }

    #[test]
    fn a_window_that_fits_is_left_where_the_system_put_it() {
        assert_eq!(fit(WINDOW, TITLE_BAR, MIN, area(0, 0, 1920, 1040)), None);
        // Exactly the work area, frame included, still fits.
        assert_eq!(fit(WINDOW, TITLE_BAR, MIN, area(0, 0, 1200, 857)), None);
    }

    #[test]
    fn a_short_laptop_screen_takes_the_height_and_keeps_the_width() {
        // 1366×768 with a 27 px top bar.
        let fitted = fit(WINDOW, TITLE_BAR, MIN, area(0, 27, 1366, 741)).unwrap();
        assert_eq!(
            fitted.inner,
            Size {
                width: 1200,
                height: 704
            }
        );
        assert_eq!(fitted.min, MIN);
        assert_eq!((fitted.x, fitted.y), (83, 27));
    }

    #[test]
    fn a_work_area_below_the_minimum_lowers_the_minimum() {
        // 1024×768 with Ubuntu's dock on the left and the top bar.
        let fitted = fit(WINDOW, TITLE_BAR, MIN, area(66, 32, 958, 736)).unwrap();
        assert_eq!(
            fitted.inner,
            Size {
                width: 958,
                height: 699
            }
        );
        assert_eq!(
            fitted.min,
            Size {
                width: 958,
                height: 660
            }
        );
        // Placed at the work area's own corner, clear of the dock and the top bar.
        assert_eq!((fitted.x, fitted.y), (66, 32));
    }

    /// KDE at 150 %: the window GTK opened at 1200×820, for a page drawn half as large again.
    #[test]
    fn a_window_made_larger_for_its_page_is_centred_where_it_fits() {
        let larger = Size {
            width: 1800,
            height: 1230,
        };
        let min = Size {
            width: 1470,
            height: 990,
        };
        let work = area(0, 0, 2560, 1396);
        assert_eq!(fit(larger, TITLE_BAR, min, work), None);
        assert_eq!(
            centred(larger, TITLE_BAR, min, work),
            Fitted {
                inner: larger,
                min,
                x: 380,
                y: 64
            }
        );
        // A 1080p display at the same scale has no room for that.
        let fitted = fit(larger, TITLE_BAR, min, area(0, 0, 1920, 1036)).unwrap();
        assert_eq!(
            fitted.inner,
            Size {
                width: 1800,
                height: 999
            }
        );
        assert_eq!(fitted.min, min);
    }

    #[test]
    fn a_frame_measured_before_the_window_is_mapped_is_not_believed() {
        let size = |width, height| PhysicalSize::new(width, height);
        // A real GNOME frame: kept.
        assert_eq!(
            frame(size(1200, 820), size(1200, 857), 1.0),
            Size {
                width: 0,
                height: 37
            }
        );
        // No title bar yet: one is reserved.
        assert_eq!(
            frame(size(1200, 820), size(1200, 820), 2.0),
            Size {
                width: 0,
                height: 96
            }
        );
        // An outer size from nowhere, as GTK reports before the window is mapped.
        assert_eq!(
            frame(size(1, 1), size(4_294_966_042, 4_294_966_467), 1.0),
            Size {
                width: 0,
                height: 48
            }
        );
    }

    #[test]
    fn a_frame_wider_than_the_work_area_gives_a_zero_size_not_a_panic() {
        let fitted = fit(
            WINDOW,
            Size {
                width: 2000,
                height: 2000,
            },
            MIN,
            area(0, 0, 800, 600),
        )
        .unwrap();
        assert_eq!(
            fitted.inner,
            Size {
                width: 0,
                height: 0
            }
        );
        assert_eq!(
            fitted.min,
            Size {
                width: 0,
                height: 0
            }
        );
    }
}
