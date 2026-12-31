//! The caption overlay's window on Linux: where its clicks go (`set_click_through`), and, on X11,
//! whose it is (`set_unmanaged`).
//!
//! A window manager may put a focused full-screen window, which is what slides are, in front of
//! every window that is only "always on top": KDE's KWin, Openbox and Metacity do. No window type
//! gets past that on all of them. What does is a window they are told to leave alone
//! (`override-redirect`), as menus are. So while it shows captions the overlay is unmanaged: in
//! front, on every workspace, never focused. In move mode it is an ordinary window again, which
//! the window manager can drag and resize and give the keyboard to.
//!
//! The window manager reads that mark only when a window comes on the screen, so each change takes
//! the overlay off it for a few milliseconds. The order matters. Put back before the window
//! manager has let go of it, the overlay is taken off again and stays off (KWin, Openbox, Xfwm).
//! Marked before that, it would lose a move made meanwhile, and GTK would take its place in the
//! window manager's frame for its place on the screen (Openbox). So the app waits for the window
//! manager, marks the window and puts it back, looks whether that held, tries once more if not,
//! and at last returns to the managed window rather than lose the captions. `Stage::next` decides
//! each step from what was seen, apart from the X11 calls. GTK's signals and timers bring it what
//! it needs, so nothing here blocks the main loop.
//!
//! At launch there is no such change: the overlay is created hidden (`tauri.linux.conf.json`) and
//! marked before it is shown. tao shows a new window with a title bar for a moment, and a window
//! manager that saw it is left with the wrong idea: MATE's Marco may then draw the overlay no
//! more once it has let go of it, and Metacity goes on counting the title bar in its position.
//!
//! Nothing raises the overlay again later. No window manager tried puts a managed window in front
//! of an unmanaged one, and on X11 a locked screen is a window too: a repeated raise would lift
//! the captions over it.
//!
//! Wayland has no such window and gives an application no say in the matter. So on a Wayland
//! desktop the app runs under XWayland (`launch_env.rs`); without one, only the clicks are seen to.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{cairo, gdk, glib};
use tauri::WebviewWindow;

/// How long the window manager has to let go of the window, or to take it, before the app goes on
/// without its answer. Those tried took 1 to 20 ms, and at most 82 ms on a busy machine.
const ANSWER: Duration = Duration::from_millis(300);
/// How long after the overlay was put on the screen the app looks whether it is still there.
const LOOK: Duration = Duration::from_millis(300);

/// Where the overlay's window stands. `again`: this is the second try.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// In the window manager's hands, or never shown: as created, in move mode, or because nothing
    /// else worked.
    Managed,
    /// Lent to the window manager for a moment, for a compositor that has just started.
    Lent,
    /// Off the screen until the window manager has let go.
    Leaving { again: bool },
    /// Marked as unmanaged and put back on the screen; still to be looked at.
    Returned { again: bool },
    /// Unmanaged, as it is for the captions.
    Unmanaged,
}

/// What is asked of the window, or was seen of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Seen {
    /// It is to show captions.
    Captions,
    /// It is to be moved.
    MoveMode,
    /// The window manager has taken it.
    Adopted,
    /// The window manager does not have it, or no longer.
    Released,
    /// It went off the screen, and this module did not take it off.
    Gone,
    /// A compositor has started.
    Compositor,
    /// The time this stage may last is over. `held`: the window is on the screen, and not the
    /// window manager's.
    TimeUp { held: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Nothing,
    /// Take the window off the screen, so that the window manager lets go of it.
    Withdraw,
    /// Mark it as unmanaged and put it on the screen.
    Show,
    /// Only mark it: the operator has hidden it.
    Mark,
    /// Unmark it and put it on the screen, unless the operator has hidden it.
    Manage,
    /// The same, because the captions could be lost otherwise.
    GiveUp,
}

impl Stage {
    /// The next stage and what to do for it. `wanted`: the operator has not hidden the overlay.
    const fn next(self, seen: Seen, wanted: bool) -> (Self, Act) {
        const LEAVE: (Stage, Act) = (Stage::Leaving { again: false }, Act::Withdraw);
        match (self, seen) {
            (Self::Managed, Seen::Captions) | (Self::Lent, Seen::Adopted | Seen::TimeUp { .. }) => {
                LEAVE
            }
            (Self::Managed, _) => (self, Act::Nothing),
            (_, Seen::MoveMode) => (Self::Managed, Act::Manage),

            (Self::Leaving { again }, Seen::Released | Seen::TimeUp { .. }) => {
                if wanted {
                    (Self::Returned { again }, Act::Show)
                } else {
                    (Self::Unmanaged, Act::Mark)
                }
            }
            (Self::Returned { again }, Seen::TimeUp { held }) => {
                if held || !wanted {
                    (Self::Unmanaged, Act::Nothing)
                } else if again {
                    (Self::Managed, Act::GiveUp)
                } else {
                    (Self::Leaving { again: true }, Act::Withdraw)
                }
            }
            // A window manager that let go only after the look.
            (Self::Unmanaged, Seen::Gone) if wanted => LEAVE,

            // Xfce's compositor draws no unmanaged window that was there before it started, as
            // after a crash, until the window has been managed once.
            (Self::Unmanaged, Seen::Compositor) if wanted => (Self::Lent, Act::Manage),

            _ => (self, Act::Nothing),
        }
    }

    /// How long this stage may last; `None` for one that may last for good.
    const fn patience(self) -> Option<Duration> {
        match self {
            Self::Managed | Self::Unmanaged => None,
            Self::Lent | Self::Leaving { .. } => Some(ANSWER),
            Self::Returned { .. } => Some(LOOK),
        }
    }
}

/// One overlay's window.
struct Overlay {
    stage: Cell<Stage>,
    /// What X11 last said of it.
    on_screen: Cell<bool>,
    /// Counts the stages, so that a timer of an earlier one does nothing.
    turn: Cell<u32>,
}

thread_local! {
    /// The overlays by label, while their windows exist. GTK is only used from the main thread.
    static OVERLAYS: RefCell<HashMap<String, Rc<Overlay>>> = RefCell::default();
    /// Whether clicks go through each, by label, while its window exists.
    static CLICK_THROUGH: RefCell<HashMap<String, bool>> = RefCell::default();
}

/// Let clicks through the overlay to the window behind it, or take them, in move mode. Main
/// thread.
///
/// Not with tao's `set_ignore_cursor_events`: that marks the window's surface without telling
/// GTK. Under Wayland GTK draws the frame of tao's windows, even of one without a title bar, and
/// each time it lays the window out it says anew which part of the surface takes clicks: all of
/// it. It does so before the window is first shown, so the captions caught every click meant for
/// the slides, and with some themes again whenever the focus moved (issue #314). GTK keeps what
/// it is asked of the widget, whatever it lays out.
pub(super) fn set_click_through(target: &WebviewWindow, through: bool) {
    let Ok(window) = target.gtk_window() else {
        return;
    };
    let label = target.label().to_owned();
    let before = CLICK_THROUGH.with_borrow_mut(|all| all.insert(label.clone(), through));
    if before.is_none() {
        // Hidden, a window loses its surface under Wayland, and GDK does not tell the next one.
        let shown = label.clone();
        window.connect_map(move |window| {
            if let Some(through) = CLICK_THROUGH.with_borrow(|all| all.get(&shown).copied()) {
                shape_input(window, through);
            }
        });
        window.connect_destroy(move |_| {
            CLICK_THROUGH.with_borrow_mut(|all| all.remove(&label));
        });
    }
    shape_input(&window, through);
}

fn shape_input(window: &gtk::ApplicationWindow, through: bool) {
    let nowhere = cairo::Region::create();
    window.input_shape_combine_region(through.then_some(&nowhere));
    // Under Wayland it holds from the next frame on, and an overlay without captions draws none.
    window.queue_draw();
}

/// Take the overlay out of the window manager's hands for the captions, or give it back for move
/// mode. Main thread. Returns `true` when entering move mode on X11 while the window is visible,
/// in which case this module focuses it once the window manager has taken it back.
pub(super) fn set_unmanaged(target: &WebviewWindow, unmanaged: bool) -> bool {
    let Ok(window) = target.gtk_window() else {
        return false;
    };
    if !window.display().backend().is_x11() {
        return false;
    }
    // A window that was never shown has no surface yet.
    window.realize();
    let known = OVERLAYS.with_borrow(|overlays| overlays.get(target.label()).cloned());
    let overlay = known.unwrap_or_else(|| watch(&window, target.label()));
    let asked = if unmanaged {
        Seen::Captions
    } else {
        Seen::MoveMode
    };
    if window.is_visible() {
        // After the moves that still wait in tao's queue: Escape in move mode puts the overlay
        // back and then locks it.
        let focus_after = (!unmanaged).then(|| target.clone());
        glib::idle_add_local_once(move || {
            see(&overlay, &window, asked);
            if let Some(target) = focus_after {
                super::focus_window(&target);
            }
        });
        !unmanaged
    } else {
        // Before it is shown.
        see(&overlay, &window, asked);
        false
    }
}

/// Bring what happens to the window to `see`, for as long as there is one.
fn watch(window: &gtk::ApplicationWindow, label: &str) -> Rc<Overlay> {
    let overlay = Rc::new(Overlay {
        stage: Cell::new(Stage::Managed),
        on_screen: Cell::new(false),
        turn: Cell::new(0),
    });
    OVERLAYS.with_borrow_mut(|overlays| overlays.insert(label.to_owned(), overlay.clone()));
    // Each time the window manager gets it, it is a new window, and most give that the keyboard.
    window.set_focus_on_map(false);
    window.add_events(gdk::EventMask::PROPERTY_CHANGE_MASK);
    let mapped = overlay.clone();
    window.connect_map_event(move |_, _| {
        mapped.on_screen.set(true);
        glib::Propagation::Proceed
    });
    let unmapped = overlay.clone();
    window.connect_unmap_event(move |window, _| {
        unmapped.on_screen.set(false);
        see(&unmapped, window, Seen::Gone);
        glib::Propagation::Proceed
    });
    let wm_state = gdk::Atom::intern(WM_STATE);
    let noted = overlay.clone();
    window.connect_property_notify_event(move |window, event| {
        if event.atom() == wm_state {
            let managed = window.window().is_some_and(|surface| is_managed(&surface));
            see(
                &noted,
                window,
                if managed {
                    Seen::Adopted
                } else {
                    Seen::Released
                },
            );
        }
        glib::Propagation::Proceed
    });
    let compositor = GtkWindowExt::screen(window).map(|screen| {
        let (overlay, window) = (overlay.clone(), window.clone());
        let handler = screen.connect_composited_changed(move |screen| {
            if screen.is_composited() {
                see(&overlay, &window, Seen::Compositor);
            }
        });
        (screen, handler)
    });
    // The second overlay's window goes when it is switched off. The screen stays, and with it all
    // that its handler holds, the window included.
    let (label, compositor) = (label.to_owned(), Cell::new(compositor));
    window.connect_destroy(move |_| {
        OVERLAYS.with_borrow_mut(|overlays| overlays.remove(&label));
        if let Some((screen, handler)) = compositor.take() {
            screen.disconnect(handler);
        }
    });
    overlay
}

/// The window manager's note on each window it has.
const WM_STATE: &str = "WM_STATE";

/// Whether the window manager has the window. Letting go of it, it deletes the note or sets its
/// first number to 0; what follows means nothing then (Xfwm leaves it as it was).
fn is_managed(surface: &gdk::Window) -> bool {
    gdk::property_get(
        surface,
        &gdk::Atom::intern(WM_STATE),
        &gdk::ATOM_NONE,
        0,
        4,
        0,
    )
    .is_some_and(|(_, _, first)| first.iter().any(|byte| *byte != 0))
}

fn see(overlay: &Rc<Overlay>, window: &gtk::ApplicationWindow, seen: Seen) {
    // Without one, the window is being destroyed.
    let Some(surface) = window.window() else {
        return;
    };
    let stage = overlay.stage.get();
    let (next, act) = stage.next(seen, window.is_visible());
    if next == stage {
        return;
    }
    let turn = overlay.turn.get().wrapping_add(1);
    overlay.stage.set(next);
    overlay.turn.set(turn);
    tracing::debug!("overlay window: {seen:?}, {act:?}, now {next:?}");
    perform(act, window, &surface);
    if act == Act::Withdraw && !is_managed(&surface) {
        // Nothing to wait for: hidden before, or no window manager.
        see(overlay, window, Seen::Released);
        return;
    }
    if let Some(patience) = next.patience() {
        let (overlay, window) = (overlay.clone(), window.clone());
        glib::timeout_add_local_once(patience, move || {
            if overlay.turn.get() == turn {
                let held = overlay.on_screen.get() && !is_managed(&surface);
                see(&overlay, &window, Seen::TimeUp { held });
            }
        });
    }
}

/// On the window's own surface, below GTK: the page never learns that it was off the screen, and
/// Hide overlay in the meantime still counts.
fn perform(act: Act, window: &gtk::ApplicationWindow, surface: &gdk::Window) {
    match act {
        Act::Nothing => {}
        Act::Withdraw => {
            surface.withdraw();
            surface.set_override_redirect(false);
        }
        Act::Mark => surface.set_override_redirect(true),
        Act::Show => {
            surface.set_override_redirect(true);
            // In front of everything else, as each window put on the screen is.
            surface.show();
        }
        Act::Manage | Act::GiveUp => {
            if act == Act::GiveUp {
                tracing::warn!(
                    "the overlay did not stay on the screen unmanaged; it is always on top as \
                     before, which may be behind a full-screen window"
                );
            }
            let (_, x, y) = surface.origin();
            let (width, height) = window.size();
            surface.withdraw();
            surface.set_override_redirect(false);
            if window.is_visible() {
                surface.show();
                // A window manager may have its own idea of where a new window goes.
                window.move_(x, y);
                window.resize(width, height);
            }
            // It cleared these when it let go of the window.
            window.set_keep_above(true);
            surface.set_skip_taskbar_hint(true);
            surface.set_skip_pager_hint(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOST: Seen = Seen::TimeUp { held: false };
    const HELD: Seen = Seen::TimeUp { held: true };
    const LEAVING: Stage = Stage::Leaving { again: false };
    const RETURNED: Stage = Stage::Returned { again: false };
    const STAGES: [Stage; 7] = [
        Stage::Managed,
        Stage::Lent,
        LEAVING,
        RETURNED,
        Stage::Leaving { again: true },
        Stage::Returned { again: true },
        Stage::Unmanaged,
    ];

    /// What is done, and where it ends, when `seen` happens one after the other.
    fn run(mut stage: Stage, seen: &[Seen]) -> (Vec<Act>, Stage) {
        let mut acts = Vec::new();
        for &seen in seen {
            let (next, act) = stage.next(seen, true);
            stage = next;
            acts.push(act);
        }
        (acts, stage)
    }

    /// Shown before the window manager has let go, the overlay would be taken off again for good.
    #[test]
    fn the_overlay_comes_back_once_the_window_manager_has_let_go() {
        assert_eq!(
            run(Stage::Managed, &[Seen::Captions, Seen::Released, HELD]),
            (
                vec![Act::Withdraw, Act::Show, Act::Nothing],
                Stage::Unmanaged
            )
        );
    }

    #[test]
    fn without_an_answer_it_comes_back_after_the_wait() {
        assert_eq!(
            run(Stage::Managed, &[Seen::Captions, LOST, HELD]),
            (
                vec![Act::Withdraw, Act::Show, Act::Nothing],
                Stage::Unmanaged
            )
        );
    }

    /// The window manager answered after the wait and took the overlay off the screen, or took it
    /// for its own.
    #[test]
    fn an_overlay_that_did_not_hold_is_taken_through_it_once_more() {
        assert_eq!(
            run(RETURNED, &[Seen::Gone, LOST, Seen::Released, HELD]),
            (
                vec![Act::Nothing, Act::Withdraw, Act::Show, Act::Nothing],
                Stage::Unmanaged
            )
        );
        // Later still, when all seemed well.
        assert_eq!(
            Stage::Unmanaged.next(Seen::Gone, true),
            (LEAVING, Act::Withdraw)
        );
    }

    /// Better behind a full-screen window than nowhere.
    #[test]
    fn an_overlay_that_never_holds_goes_back_to_the_window_manager() {
        assert_eq!(
            run(Stage::Managed, &[Seen::Captions, LOST, LOST, LOST, LOST]),
            (
                vec![
                    Act::Withdraw,
                    Act::Show,
                    Act::Withdraw,
                    Act::Show,
                    Act::GiveUp
                ],
                Stage::Managed
            )
        );
    }

    /// Hide overlay at any moment: nothing puts it back on the screen, and it is marked for when
    /// Show overlay does.
    #[test]
    fn a_hidden_overlay_stays_hidden() {
        for stage in STAGES {
            for seen in [
                Seen::Captions,
                Seen::Adopted,
                Seen::Released,
                Seen::Gone,
                Seen::Compositor,
                LOST,
            ] {
                let (_, act) = stage.next(seen, false);
                assert!(
                    matches!(act, Act::Nothing | Act::Withdraw | Act::Mark),
                    "{stage:?}, {seen:?}: {act:?}"
                );
            }
        }
        assert_eq!(
            LEAVING.next(Seen::Released, false),
            (Stage::Unmanaged, Act::Mark)
        );
    }

    #[test]
    fn move_mode_takes_effect_at_every_stage() {
        for stage in STAGES {
            let (next, act) = stage.next(Seen::MoveMode, true);
            assert_eq!(next, Stage::Managed, "{stage:?}");
            let expected = if stage == Stage::Managed {
                Act::Nothing
            } else {
                Act::Manage
            };
            assert_eq!(act, expected, "{stage:?}");
        }
    }

    /// While the overlay is being moved, only the end of move mode changes whose it is.
    #[test]
    fn a_managed_overlay_is_left_alone() {
        for seen in [
            Seen::MoveMode,
            Seen::Adopted,
            Seen::Released,
            Seen::Gone,
            Seen::Compositor,
            HELD,
            LOST,
        ] {
            assert_eq!(
                Stage::Managed.next(seen, true),
                (Stage::Managed, Act::Nothing),
                "{seen:?}"
            );
        }
    }

    #[test]
    fn a_new_compositor_gets_the_overlay_from_the_window_manager_once() {
        assert_eq!(
            run(
                Stage::Unmanaged,
                &[Seen::Compositor, Seen::Adopted, Seen::Released, HELD]
            ),
            (
                vec![Act::Manage, Act::Withdraw, Act::Show, Act::Nothing],
                Stage::Unmanaged
            )
        );
    }

    /// No stage that waits can last, whatever does not happen; one that lasts has no timer.
    #[test]
    fn every_wait_ends() {
        for stage in STAGES {
            let settled = matches!(stage, Stage::Managed | Stage::Unmanaged);
            assert_eq!(stage.patience().is_none(), settled, "{stage:?}");
            for wanted in [true, false] {
                for look in [HELD, LOST] {
                    let mut now = stage;
                    for _ in STAGES {
                        now = now.next(look, wanted).0;
                    }
                    assert_eq!(now.patience(), None, "from {stage:?}, {look:?}, {wanted}");
                }
            }
        }
    }
}
