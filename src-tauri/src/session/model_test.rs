//! The test of how fast this computer transcribes ("Test this computer"), one model at a time
//! (`whisper/speed.rs`). It shares the session's lifecycle lock, and gives way to everything else
//! that the operator asks for: a session waits no more than a second for it.

use std::time::Duration;

use anyhow::{Context, Result};
use tauri::AppHandle;
use tokio_util::sync::CancellationToken;

use super::{SessionManager, SourceSlot, lock};
use crate::whisper::models::ModelId;
use crate::whisper::speed::{self, Setup, Speed};

/// How long a test that was ended keeps the lifecycle lock when it is in the middle of something that
/// cannot be interrupted: loading a model, or reading a window, which can take a large model ten
/// seconds or more. Whoever waits goes ahead then, and the test ends when it can.
const LETS_GO_WITHIN: Duration = Duration::from_secs(1);

impl SessionManager {
    /// Time `model` on a recording that the app brings. `None` when it was ended before it was
    /// done, or not begun because a session is running.
    pub async fn test_model(
        &self,
        app: &AppHandle,
        model: ModelId,
        setup: Setup,
    ) -> Result<Option<Speed>> {
        let app = app.clone();
        self.while_nothing_runs(move |abort| speed::measure(&app, model, setup, abort))
            .await
    }

    /// Do `work` on the blocking pool unless a session is running. It is to end, with whatever it
    /// has, once the token it is given fires ([`Self::end_model_test`]).
    async fn while_nothing_runs<T: Send + 'static>(
        &self,
        work: impl FnOnce(&CancellationToken) -> Result<Option<T>> + Send + 'static,
    ) -> Result<Option<T>> {
        let abort = CancellationToken::new();
        // The page that asked for an earlier one has been loaded again since: this asks for one
        // at a time.
        std::mem::replace(&mut *lock(&self.model_test), abort.clone()).cancel();
        // Held to the very end, unlike the lifecycle lock: two models at once may be more than the
        // computer has memory for.
        let _testing = self.testing.lock().await;
        let lifecycle = self.lifecycle.lock().await;
        let running = lock(&self.active)
            .as_ref()
            .is_some_and(|session| session.slots.iter().any(SourceSlot::is_running));
        if running || abort.is_cancelled() {
            return Ok(None);
        }
        let overdue = {
            let abort = abort.clone();
            async move {
                abort.cancelled().await;
                tokio::time::sleep(LETS_GO_WITHIN).await;
            }
        };
        let mut work = tauri::async_runtime::spawn_blocking(move || work(&abort));
        let done = tokio::select! {
            done = &mut work => done,
            () = overdue => {
                drop(lifecycle);
                work.await
            }
        };
        done.context("The test of the model stopped unexpectedly")?
    }

    /// End the test under way, if there is one. Whatever needs the lifecycle lock asks for this
    /// first, and by the time it has the lock, the test has let go of its model or soon will
    /// ([`LETS_GO_WITHIN`]).
    pub fn end_model_test(&self) {
        lock(&self.model_test).cancel();
    }

    /// Wait until a test that was ended has let go of its model.
    pub async fn model_test_over(&self) {
        let _testing = self.testing.lock().await;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use super::super::tests::{Statuses, finished, session};
    use super::*;
    use crate::types::Origin;

    /// Work that says it has begun, and then goes on until it is told to end.
    fn endless(
        begun: tokio::sync::oneshot::Sender<()>,
    ) -> impl FnOnce(&CancellationToken) -> Result<Option<()>> + Send + 'static {
        move |abort| {
            begun.send(()).unwrap();
            while !abort.is_cancelled() {
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(None)
        }
    }

    #[tokio::test]
    async fn a_model_test_gives_way_to_stop_and_to_another_test() {
        let manager = Arc::new(SessionManager::default());
        let test = |begun| {
            let manager = manager.clone();
            tokio::spawn(async move { manager.while_nothing_runs(endless(begun)).await })
        };

        let (begun, has_begun) = tokio::sync::oneshot::channel();
        let first = test(begun);
        has_begun.await.unwrap();
        assert_eq!(manager.stop(&Statuses::default()).await, None);
        assert_eq!(first.await.unwrap().unwrap(), None);

        let (begun, has_begun) = tokio::sync::oneshot::channel();
        let second = test(begun);
        has_begun.await.unwrap();
        let third = manager.while_nothing_runs(|_| Ok(Some(3))).await;
        assert_eq!(third.unwrap(), Some(3));
        assert_eq!(second.await.unwrap().unwrap(), None);

        // As the button does that stops it. Discard is for what a session has left.
        let (begun, has_begun) = tokio::sync::oneshot::channel();
        let last = test(begun);
        has_begun.await.unwrap();
        manager.discard_local_pending();
        assert!(!lock(&manager.model_test).is_cancelled());
        manager.end_model_test();
        assert_eq!(last.await.unwrap().unwrap(), None);
    }

    /// A model that reads a window on a slow computer cannot be told to stop. Nobody waits for it:
    /// not a session, whose speakers have begun, and not Quit.
    #[tokio::test]
    async fn a_test_that_cannot_stop_yet_keeps_nobody_waiting() {
        let manager = Arc::new(SessionManager::default());
        let (begun, has_begun) = tokio::sync::oneshot::channel();
        let (finish, finished) = std::sync::mpsc::channel::<()>();
        let test = tokio::spawn({
            let manager = manager.clone();
            async move {
                let work = move |_: &CancellationToken| {
                    begun.send(()).unwrap();
                    finished.recv().unwrap();
                    Ok(None::<()>)
                };
                manager.while_nothing_runs(work).await
            }
        });
        has_begun.await.unwrap();
        let statuses = Statuses::default();
        let within = LETS_GO_WITHIN + Duration::from_secs(5);
        let stopped = tokio::time::timeout(within, manager.stop(&statuses));
        assert_eq!(stopped.await.unwrap(), None);

        // It still has its model, so it is not over, and no other test begins.
        assert!(!test.is_finished());
        let short = Duration::from_millis(50);
        let over = tokio::time::timeout(short, manager.model_test_over());
        assert!(over.await.is_err());
        let another = tokio::time::timeout(short, manager.while_nothing_runs(|_| Ok(Some(2))));
        assert!(another.await.is_err());
        finish.send(()).unwrap();
        assert_eq!(test.await.unwrap().unwrap(), None);
        manager.model_test_over().await;
    }

    #[tokio::test]
    async fn no_model_is_tested_while_a_session_runs() {
        let manager = SessionManager::default();
        *lock(&manager.active) = Some(session(true, &[Origin::System], finished));
        let begun = Arc::new(AtomicBool::new(false));
        let tested = manager
            .while_nothing_runs({
                let begun = begun.clone();
                move |_| {
                    begun.store(true, Ordering::Relaxed);
                    Ok(Some(()))
                }
            })
            .await;
        assert_eq!(tested.unwrap(), None);
        assert!(!begun.load(Ordering::Relaxed));
    }
}
