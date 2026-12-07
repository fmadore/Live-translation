//! The operator window, made to fit the display it opens on.
//!
//! `tauri.conf.json` opens it at 1200×820 with a 980×660 minimum, sized for the layout. A
//! smaller work area (a 1366×768 laptop, 125 % scaling on a 1080p one, or a 1024×768 projector
//! with Ubuntu's dock beside it) leaves the title bar and the right-hand column off the screen,
//! and no window manager can bring them back while the minimum is larger than the work area.
//! So at launch the window is shrunk to the work area, its minimum with it when need be, and
//! centred there. A window that already fits is left exactly as the system placed it.

use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::lifecycle::OPERATOR_LABEL;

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
    // Centred in the work area; what is left over is never negative, as the window now fits.
    let spare =
        |area: u32, window: u32| i32::try_from(area.saturating_sub(window) / 2).unwrap_or(0);
    Some(Fitted {
        inner,
        min,
        x: area.x + spare(area.size.width, inner.width + frame.width),
        y: area.y + spare(area.size.height, inner.height + frame.height),
    })
}

/// The minimum `tauri.conf.json` gives the operator window, in physical pixels at `scale`.
fn configured_min(app: &AppHandle, scale: f64) -> Size {
    let window = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == OPERATOR_LABEL);
    let physical = |logical: Option<f64>| {
        let pixels = (logical.unwrap_or(0.0) * scale).round();
        // A configured minimum is a few hundred pixels: the cast cannot truncate.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let pixels = pixels.max(0.0) as u32;
        pixels
    };
    Size {
        width: physical(window.and_then(|w| w.min_width)),
        height: physical(window.and_then(|w| w.min_height)),
    }
}

fn apply(window: &WebviewWindow) -> tauri::Result<()> {
    let Some(monitor) = window.current_monitor()?.or(window.primary_monitor()?) else {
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
    let inner = window.inner_size()?;
    let outer = window.outer_size()?;
    let frame = Size {
        width: outer.width.saturating_sub(inner.width),
        height: outer.height.saturating_sub(inner.height),
    };
    let inner = Size {
        width: inner.width,
        height: inner.height,
    };
    let min = configured_min(window.app_handle(), monitor.scale_factor());
    let Some(fitted) = fit(inner, frame, min, area) else {
        return Ok(());
    };
    // A work area smaller than the frame itself: nothing sensible to fit, so leave it alone.
    if fitted.inner.width == 0 || fitted.inner.height == 0 {
        return Ok(());
    }
    tracing::info!(
        "the operator window is larger than the work area ({}x{}): shrunk to {}x{}",
        area.size.width,
        area.size.height,
        fitted.inner.width,
        fitted.inner.height
    );
    // The minimum first: a size below the old minimum would be refused.
    window.set_min_size(Some(PhysicalSize::new(fitted.min.width, fitted.min.height)))?;
    window.set_size(PhysicalSize::new(fitted.inner.width, fitted.inner.height))?;
    window.set_position(PhysicalPosition::new(fitted.x, fitted.y))
}

/// Shrink the operator window to its display's work area if it does not fit. Called once at
/// launch; a failure leaves the window as it was and is only logged.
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
