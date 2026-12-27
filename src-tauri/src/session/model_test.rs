//! The test of how fast this computer transcribes ("Test this computer"), one model at a time
//! (`whisper/speed.rs`). It shares the session's lifecycle lock, and gives way to everything else
//! that the operator asks for: a session is never kept waiting by it.

use anyhow::{Context, Result};
use tauri::AppHandle;
use tokio_util::sync::CancellationToken;

use super::{SessionManager, SourceSlot, lock};
use crate::whisper::models::ModelId;
use crate::whisper::speed::{self, Setup, Speed};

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
        let _lifecycle = self.lifecycle.lock().await;
        let running = lock(&self.active)
            .as_ref()
            .is_some_and(|session| session.slots.iter().any(SourceSlot::is_running));
        if running || abort.is_cancelled() {
            return Ok(None);
        }
        tauri::async_runtime::spawn_blocking(move || work(&abort))
            .await
            .context("The test of the model stopped unexpectedly")?
    }

    /// End the test under way, if there is one. Whatever needs the lifecycle lock asks for this
    /// first; by the time it has the lock, the test has let go of its model.
    pub(super) fn end_model_test(&self) {
        lock(&self.model_test).cancel();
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

        // As Quit does, and the button that stops the test.
        let (begun, has_begun) = tokio::sync::oneshot::channel();
        let last = test(begun);
        has_begun.await.unwrap();
        manager.discard_local_pending();
        assert_eq!(last.await.unwrap().unwrap(), None);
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
