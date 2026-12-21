//! Blocking work behind an async command: keychain, device, file and shell calls go to Tauri's
//! blocking pool, and work that panicked is reported to the operator like any other failure.

use std::fmt::Display;

use crate::errors::{AppError, id};

/// Run `work`, whose failures are all reported as `failure`, its own panic included.
pub async fn run_as<T, E>(
    failure: &'static str,
    work: impl FnOnce() -> Result<T, E> + Send + 'static,
) -> Result<T, AppError>
where
    T: Send + 'static,
    E: Display + Send + 'static,
{
    run_or(failure, work)
        .await?
        .map_err(|error| AppError::with(failure, error))
}

/// Run `work`, which names its own failures. Its panic is `error.taskFailed`: nothing the
/// operator did.
pub async fn run<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, AppError> {
    run_or(id::TASK_FAILED, work).await
}

/// Run `work`, whose panic is reported as `failure`.
pub async fn run_or<T: Send + 'static>(
    failure: &'static str,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, AppError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| AppError::with(failure, error))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_failure_keeps_its_id_and_every_cause() {
        let refused = || Err::<(), _>(anyhow::anyhow!("locked").context("no key"));
        assert_eq!(
            run_as(id::KEYCHAIN, refused).await,
            Err(AppError::with(id::KEYCHAIN, "no key: locked"))
        );
        assert_eq!(run_as(id::KEYCHAIN, || Ok::<_, String>(3)).await, Ok(3));
    }

    #[tokio::test]
    async fn a_panic_is_reported_rather_than_passed_on() {
        let panics = || -> Result<(), String> { panic!("in the pool") };
        assert_eq!(
            run_as(id::KEYCHAIN, panics).await.unwrap_err().id,
            id::KEYCHAIN
        );
        assert_eq!(run(panics).await.unwrap_err().id, id::TASK_FAILED);
    }
}
