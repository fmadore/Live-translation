use std::sync::{Mutex, MutexGuard, TryLockError};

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

#[cfg(test)]
mod tests {
    use super::*;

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
