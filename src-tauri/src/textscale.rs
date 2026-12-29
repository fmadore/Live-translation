//! Windows text scaling for the operator window.
//!
//! Windows' *Settings → Accessibility → Text size* slider does not reach web content inside
//! WebView2 — [WebView2Feedback#1662](https://github.com/MicrosoftEdge/WebView2Feedback/issues/1662).
//! Display scaling does, because that scales the whole window; the text-only factor is
//! invisible to the front end unless something reads it and hands it over. That is this
//! module: it reads `UISettings.TextScaleFactor`, gives it to the operator window at boot
//! through [`crate::commands::text_scale_factor`], and emits [`events::TEXT_SCALE`] whenever
//! the operator moves the slider while the app is running.
//!
//! The overlay is deliberately excluded. Its captions are projected content whose size the
//! operator sets for the room, the same reason it opts out of contrast themes — see
//! `docs/accessibility-checks.md`.
//!
//! Linux needs none of that: WebKitGTK draws the whole page larger by the desktop's text scale.
//! GTK does not make the windows larger with it, so what is measured in the page's pixels goes
//! by [`page_scale`] there.

use tauri::{AppHandle, Emitter};

use crate::types::events;

/// No scaling. Also the value every non-Windows build reports: see [`page_scale`] for Linux.
pub const DEFAULT: f64 = 1.0;

/// The Windows slider's own range. Reading past it would mean Windows changed, not that the
/// operator asked for something this window can lay out, so the factor is clamped rather
/// than trusted: a stray large value would push the rail off the screen.
pub const MIN: f64 = 1.0;
pub const MAX: f64 = 2.25;

/// Hold a reported factor to the range the layout is verified at, and refuse anything that is
/// not a real number.
pub fn clamp(factor: f64) -> f64 {
    if !factor.is_finite() {
        return DEFAULT;
    }
    factor.clamp(MIN, MAX)
}

/// The operator's current text scale, or [`DEFAULT`] if Windows will not say.
pub fn current() -> f64 {
    #[cfg(windows)]
    {
        clamp(platform::read().unwrap_or(DEFAULT))
    }
    #[cfg(not(windows))]
    {
        DEFAULT
    }
}

/// Start reporting changes to the front end for the rest of the process' life.
///
/// Best-effort by design: if the WinRT call fails the app keeps running at the factor the
/// window already applied, because an operator who cannot subscribe to a settings change is
/// still better served by a working window than by a failed launch.
pub fn watch(app: &AppHandle) {
    #[cfg(windows)]
    {
        if let Err(error) = platform::watch(app.clone()) {
            tracing::warn!("text scale changes will not be followed: {error}");
        }
    }
    #[cfg(not(windows))]
    {
        let _ = app;
    }
}

/// Announce a factor to whichever window is listening. Separate from [`watch`] so the
/// platform code has one place to send from and the tests have one thing to read.
#[cfg_attr(not(windows), allow(dead_code))]
fn announce(app: &AppHandle, factor: f64) {
    let factor = clamp(factor);
    tracing::debug!("text scale factor is now {factor}");
    let _ = app.emit(events::TEXT_SCALE, factor);
}

/// How many of the screen's pixels a page draws one of its own on, on a display that the system
/// scales by `display`. The same number, except on Linux, where the desktop's text scale comes on
/// top: that is how KDE hands a display at 150 % to an app that runs under X11 (its windows as
/// they are, its text half as large again), and how GNOME's *Large Text* arrives.
pub fn page_scale(display: f64) -> f64 {
    #[cfg(target_os = "linux")]
    {
        display * linux_impl::text_scale()
    }
    #[cfg(not(target_os = "linux"))]
    {
        display
    }
}

/// Linux: read the desktop's text scale for [`page_scale`], now and whenever it changes. Main
/// thread, before a window is sized. Elsewhere there is nothing to read.
pub fn follow_page_scale() {
    #[cfg(target_os = "linux")]
    linux_impl::follow();
}

#[cfg(target_os = "linux")]
mod linux_impl {
    use std::sync::atomic::{AtomicU64, Ordering};

    use gtk::gdk;

    /// The resolution that is no scaling at all.
    const DOTS_PER_INCH: f64 = 96.0;

    /// The text scale, as the bits of an `f64`: GTK may only be asked on the main thread, and the
    /// overlay is placed from others. Zero until it is known.
    static TEXT_SCALE: AtomicU64 = AtomicU64::new(0);

    /// The text scale for a resolution, as GTK gives it: below zero when none is set.
    pub(super) fn of_resolution(dots_per_inch: f64) -> f64 {
        if dots_per_inch.is_finite() && dots_per_inch > 0.0 {
            (dots_per_inch / DOTS_PER_INCH).clamp(0.5, 5.0)
        } else {
            1.0
        }
    }

    pub(super) fn text_scale() -> f64 {
        match TEXT_SCALE.load(Ordering::Relaxed) {
            0 => 1.0,
            bits => f64::from_bits(bits),
        }
    }

    pub(super) fn follow() {
        let Some(screen) = gdk::Screen::default() else {
            return;
        };
        let read = |screen: &gdk::Screen| {
            let scale = of_resolution(screen.resolution());
            tracing::debug!("the desktop's text scale is {scale}");
            TEXT_SCALE.store(scale.to_bits(), Ordering::Relaxed);
        };
        read(&screen);
        screen.connect_resolution_notify(read);
    }
}

#[cfg(windows)]
mod platform {
    use std::sync::OnceLock;

    use tauri::AppHandle;
    use windows::Foundation::TypedEventHandler;
    use windows::UI::ViewManagement::UISettings;
    use windows::core::Result;

    /// `TextScaleFactorChanged` unregisters when the `UISettings` that owns it is dropped, so
    /// the instance has to outlive the call that made it. There is exactly one process and
    /// exactly one subscription, which is what this is.
    static SETTINGS: OnceLock<UISettings> = OnceLock::new();

    pub fn read() -> Result<f64> {
        UISettings::new()?.TextScaleFactor()
    }

    pub fn watch(app: AppHandle) -> Result<()> {
        let settings = UISettings::new()?;

        // The handler is called on a Windows thread-pool thread, not the UI thread; `emit`
        // is safe from any thread and the front end applies the value itself.
        settings.TextScaleFactorChanged(&TypedEventHandler::new(
            move |sender: windows::core::Ref<'_, UISettings>, _| {
                let factor = sender
                    .as_ref()
                    .and_then(|settings| settings.TextScaleFactor().ok())
                    .unwrap_or(super::DEFAULT);
                super::announce(&app, factor);
                Ok(())
            },
        ))?;

        // A second call would drop the first subscription on the floor; there is only ever
        // one, from `setup`.
        let _ = SETTINGS.set(settings);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT, MAX, MIN, clamp};

    #[test]
    fn the_windows_range_passes_through_untouched() {
        for factor in [1.0, 1.25, 1.45, 1.75, 2.0, 2.25] {
            assert_eq!(clamp(factor), factor);
        }
    }

    #[test]
    fn anything_outside_the_range_is_held_at_its_edge() {
        assert_eq!(clamp(0.5), MIN);
        assert_eq!(clamp(-3.0), MIN);
        assert_eq!(clamp(4.0), MAX);
    }

    /// A factor is a number the front end multiplies every font size by, so anything that is
    /// not one would make every `calc()` in the stylesheet invalid and blank the window.
    /// These cannot come from the slider, only from a corrupt read, so they fall back to no
    /// scaling rather than to the far edge of a range nobody asked for.
    #[test]
    fn a_factor_that_is_not_a_real_number_falls_back_to_no_scaling() {
        assert_eq!(clamp(f64::NAN), DEFAULT);
        assert_eq!(clamp(f64::INFINITY), DEFAULT);
        assert_eq!(clamp(f64::NEG_INFINITY), DEFAULT);
    }

    /// 144 dots per inch is what KDE gives an X11 app on a display at 150 %.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_resolution_is_read_as_a_text_scale() {
        use super::linux_impl::of_resolution;
        assert_eq!(of_resolution(96.0), 1.0);
        assert_eq!(of_resolution(144.0), 1.5);
        assert_eq!(of_resolution(-1.0), 1.0);
        assert_eq!(of_resolution(f64::NAN), 1.0);
        assert_eq!(of_resolution(96_000.0), 5.0);
    }
}
