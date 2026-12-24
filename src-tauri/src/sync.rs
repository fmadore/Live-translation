use std::future::Future;
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::Duration;

/// Lock a mutex, taking it over if a panicking holder poisoned it. Every lock in the crate
/// guards state that stays consistent between statements (a handle, a counter, a file the next
/// writer replaces whole), so a panic elsewhere is no reason to stop the app from using it.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// As [`lock`], for a real-time thread that may not wait: `None` only while another thread
/// holds the mutex, never because one panicked.
#[cfg_attr(
    not(target_os = "macos"),
    allow(dead_code, reason = "only the macOS tap's callback locks anything")
)]
pub(crate) fn try_lock<T>(mutex: &Mutex<T>) -> Option<MutexGuard<'_, T>> {
    match mutex.try_lock() {
        Ok(guard) => Some(guard),
        Err(TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    }
}

/// Do `work` on this thread, which is not one of the async runtime's, and wait for it no longer
/// than `limit`: `None` when that was not enough. The timer is made inside the runtime. Made
/// before it is entered, as in `block_on(timeout(…))`, tokio panics.
pub(crate) fn wait_at_most<T>(limit: Duration, work: impl Future<Output = T>) -> Option<T> {
    tauri::async_runtime::block_on(async { tokio::time::timeout(limit, work).await.ok() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The app crashed when it ended with a session still running.
    #[test]
    fn work_is_waited_for_outside_the_runtime_and_no_longer_than_allowed() {
        assert_eq!(wait_at_most(Duration::from_secs(20), async { 5 }), Some(5));
        let never = std::future::pending::<()>();
        assert_eq!(wait_at_most(Duration::from_millis(20), never), None);
    }

    /// A panic caught in the macOS tap's callback poisoned the lock it held, and every buffer
    /// after it was dropped while the source reported Running.
    #[test]
    fn a_panic_costs_the_next_try_lock_nothing_and_a_holder_is_not_waited_for() {
        let mutex = Mutex::new(1);
        let panicked = std::panic::catch_unwind(|| {
            let _held = mutex.lock();
            panic!("a bad buffer");
        });
        assert!(panicked.is_err() && mutex.is_poisoned());
        let held = try_lock(&mutex).expect("not held by anyone");
        assert!(try_lock(&mutex).is_none());
        assert_eq!(*held, 1);
    }
}
