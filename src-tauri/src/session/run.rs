//! One run of the app, whatever its kind: a session, a rehearsal, a dictation, a recording or
//! the demonstration, from the moment its sources are built to the Idle that ends it.
//!
//! Every run has a number, and its captions, statuses and usage carry it. A window learns of a
//! run in two ways that keep no order between them: these events, and the answers to its own
//! Start and Stop. A caption can come after the failure that ended its source, a capture thread
//! that Stop gave up on can report after the next Start, and an answer can overtake the events
//! sent before it. The number says which run each belongs to, so a window never has to work that
//! out from what came first. It lasts as long as the app does and is written nowhere.
//!
//! The manager keeps the [`Run`]. Each source is given [`RunEvents`] as it is built, its one way
//! to send all of this.

use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{AppHandle, Emitter, Manager};

use crate::echo::EchoGuard;
use crate::lifecycle::OPERATOR_LABEL;
use crate::realtime::Events;
use crate::session::options::is_private;
use crate::timing::SessionClock;
use crate::types::{Caption, OfRun, SessionState, StartOptions, StatusUpdate, UsageUpdate, events};
use crate::zoom::ZoomCaptions;

/// Gives each run its number, one above the run before it. The first is 1.
#[derive(Debug, Default)]
pub struct Runs(AtomicU64);

impl Runs {
    /// The next run, with its clock started. Taken once the run before it has been drained, so
    /// the numbers follow the order in which the windows hear of the runs.
    pub fn start(&self, options: &StartOptions) -> Run {
        Run {
            number: self.0.fetch_add(1, Ordering::Relaxed) + 1,
            clock: SessionClock::start(),
            private: is_private(options),
        }
    }
}

/// A run's number and its clock.
#[derive(Debug, Clone)]
pub struct Run {
    number: u64,
    /// One clock for the run, copied into every source, so the microphone and system timelines
    /// agree in a transcript that interleaves them. See `timing::SessionClock`.
    clock: SessionClock,
    /// Only the operator window hears it.
    private: bool,
}

impl Run {
    pub fn number(&self) -> u64 {
        self.number
    }

    pub fn clock(&self) -> SessionClock {
        self.clock
    }

    /// This run's way out to the windows, for one of its sources.
    pub fn events(&self, app: &AppHandle) -> RunEvents {
        RunEvents {
            app: app.clone(),
            run: self.clone(),
        }
    }

    /// `event` as the windows get it.
    fn mark<T>(&self, event: T) -> OfRun<T> {
        OfRun {
            run: self.number,
            elapsed_ms: None,
            event,
        }
    }

    /// A status says how long the run has lasted too: the windows count on from there, so what
    /// they time themselves agrees with the times the captions carry.
    fn mark_status(&self, update: StatusUpdate) -> OfRun<StatusUpdate> {
        OfRun {
            elapsed_ms: Some(self.clock.elapsed_ms()),
            ..self.mark(update)
        }
    }
}

/// Where the manager reports what becomes of a run. The app; the manager's tests record it.
pub trait Reports {
    fn report(&self, run: &Run, update: StatusUpdate);
}

impl Reports for AppHandle {
    fn report(&self, run: &Run, update: StatusUpdate) {
        run.events(self).status(update);
    }
}

/// A run's captions, statuses and usage on their way to the windows, each with its number.
#[derive(Clone)]
pub struct RunEvents {
    /// For what a source sends that is not the run's to number: its level, Whisper's backlog.
    pub app: AppHandle,
    run: Run,
}

impl Events for RunEvents {
    fn caption(&self, caption: Caption<'_>) {
        // Every engine's captions pass here, so this is where room-microphone lines repeating
        // the system audio are dropped (`echo`), before anything sees them.
        match self.app.try_state::<EchoGuard>() {
            Some(guard) => guard.filter(self, &caption),
            None => self.deliver(&caption),
        }
    }

    fn status(&self, update: StatusUpdate) {
        // The run is over: the lines still held for comparison go out before its Idle.
        if update.state == SessionState::Idle
            && update.origin.is_none()
            && let Some(guard) = self.app.try_state::<EchoGuard>()
        {
            guard.finish(self);
        }
        let _ = self.app.emit(events::STATUS, self.run.mark_status(update));
    }

    fn usage(&self, update: UsageUpdate) {
        let _ = self.app.emit(events::USAGE, self.run.mark(update));
    }
}

impl RunEvents {
    /// A caption to the windows, and to a Zoom share. The Zoom tap only queues, so the windows
    /// never wait on Zoom; see `zoom::ZoomCaptions::offer`. A private run's captions go to the
    /// operator window alone, never to the presentation overlay or a Zoom meeting.
    pub fn deliver(&self, caption: &Caption<'_>) {
        let marked = self.run.mark(caption);
        if self.run.private {
            let _ = self.app.emit_to(OPERATOR_LABEL, events::CAPTION, marked);
            return;
        }
        if let Some(zoom) = self.app.try_state::<ZoomCaptions>() {
            zoom.offer(caption);
        }
        let _ = self.app.emit(events::CAPTION, marked);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::errors::{AppError, id};
    use crate::session::tests::options;
    use crate::types::Origin;

    fn sent(event: impl serde::Serialize) -> Value {
        serde_json::to_value(event).unwrap()
    }

    #[test]
    fn each_run_is_numbered_one_above_the_last() {
        let runs = Runs::default();
        let options = options("microphone", None);
        assert_eq!(runs.start(&options).number(), 1);
        assert_eq!(runs.start(&options).number(), 2);
    }

    /// Beside the event's own fields, which stay as they were: the overlay reads those alone.
    #[test]
    fn everything_a_run_sends_carries_its_number() {
        let run = Run {
            number: 7,
            clock: SessionClock::at(12_000),
            private: false,
        };
        let caption = Caption {
            turn_id: 3,
            text: "Bonjour",
            source_text: "",
            final_: true,
            origin: Origin::Microphone,
            lane: 0,
            start_ms: 1_000,
            end_ms: 2_000,
            detected_language: None,
        };
        assert_eq!(
            sent(run.mark(&caption)),
            json!({
                "run": 7,
                "turnId": 3,
                "text": "Bonjour",
                "sourceText": "",
                "final": true,
                "origin": "microphone",
                "lane": 0,
                "startMs": 1_000,
                "endMs": 2_000
            })
        );
        let usage = UsageUpdate {
            origin: Origin::System,
            lane: 1,
            cost_usd: 0.25,
            input_tokens: None,
            output_tokens: None,
            audio_seconds: Some(9.0),
        };
        assert_eq!(
            sent(run.mark(usage)),
            json!({
                "run": 7,
                "origin": "system",
                "lane": 1,
                "costUsd": 0.25,
                "audioSeconds": 9.0
            })
        );
    }

    #[test]
    fn a_status_also_says_how_long_its_run_has_lasted() {
        let run = Run {
            number: 2,
            clock: SessionClock::at(61_000),
            private: false,
        };
        let failure = AppError::complete(id::OUTPUT_DISCONNECTED);
        let mut status = sent(run.mark_status(StatusUpdate::source(
            Origin::System,
            SessionState::Error,
            Some(failure),
        )));
        let elapsed = status["elapsedMs"].take().as_u64().unwrap();
        assert!((61_000..62_000).contains(&elapsed), "{elapsed} ms");
        assert_eq!(
            status,
            json!({
                "run": 2,
                "elapsedMs": null,
                "state": "error",
                "message": { "id": "error.outputDisconnected" },
                "origin": "system"
            })
        );
    }
}
