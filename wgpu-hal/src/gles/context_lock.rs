use wgpu_sync::{ReentrantMutex, ReentrantMutexGuard};

/// Locks the GL context that everything on an adapter shares.
///
/// This waits as long as it takes. A driver can block the thread that has the context while the
/// GPU works, as NVIDIA's does in a submit, so a long wait is no sign of a deadlock.
///
/// # Panics
///
/// If this thread has the lock already, as it would wait for itself.
#[track_caller]
pub(super) fn lock_context<T>(context: &ReentrantMutex<T>) -> ReentrantMutexGuard<'_, T> {
    assert!(
        !context.is_owned_by_current_thread(),
        "This thread has already locked the GL context"
    );
    context.lock()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, thread};

    #[test]
    #[should_panic = "This thread has already locked the GL context"]
    fn locking_twice_on_one_thread_panics() {
        let context = ReentrantMutex::new(());
        let _guard = lock_context(&context);
        let _second = lock_context(&context);
    }

    #[test]
    fn another_thread_waits_for_the_lock() {
        let context = ReentrantMutex::new(());
        let (sender, receiver) = mpsc::channel();
        let guard = lock_context(&context);
        thread::scope(|scope| {
            scope.spawn(|| {
                sender.send("waits").unwrap();
                let _guard = lock_context(&context);
                sender.send("has the lock").unwrap();
            });
            assert_eq!(receiver.recv(), Ok("waits"));
            assert_eq!(receiver.try_recv(), Err(mpsc::TryRecvError::Empty));
            drop(guard);
            assert_eq!(receiver.recv(), Ok("has the lock"));
        });
    }
}
