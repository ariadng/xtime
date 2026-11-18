// OWNER: P0 (foundation; complete, change only through the orchestrator)
//! Small shared helpers: number formatting, the byte cursor, ASCII helpers,
//! poison-tolerant locking and the environment reader.

pub(crate) mod ascii;
pub(crate) mod cursor;
pub(crate) mod num;

use crate::limits::MAX_ENV_VALUE;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Read lock that recovers from poisoning.
pub(crate) fn read_lock<T>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    lock.read().unwrap_or_else(PoisonError::into_inner)
}

/// Write lock that recovers from poisoning.
pub(crate) fn write_lock<T>(lock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
    lock.write().unwrap_or_else(PoisonError::into_inner)
}

/// The only way the crate reads an environment variable.
///
/// Returns `None` when the variable is unset, empty, not UTF-8, longer than
/// [`MAX_ENV_VALUE`] bytes or contains a NUL byte.
pub(crate) fn env_var(name: &str) -> Option<String> {
    let value = std::env::var(name).ok()?;
    if value.is_empty() || value.len() > MAX_ENV_VALUE || value.contains('\0') {
        return None;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_recover_from_poison() {
        let lock = std::sync::Arc::new(RwLock::new(5));
        let l2 = lock.clone();
        let _ = std::thread::spawn(move || {
            let _g = l2.write().unwrap();
            panic!("poison");
        })
        .join();
        assert_eq!(*read_lock(&lock), 5);
        *write_lock(&lock) = 6;
        assert_eq!(*read_lock(&lock), 6);
    }

    #[test]
    fn env_var_missing() {
        assert_eq!(env_var("XTIME_SURELY_NOT_SET_12345"), None);
    }
}
