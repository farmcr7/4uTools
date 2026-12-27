//! A deadline bounds the caller's wait. The owning worker, never a cleanup
//! thread, releases handles, then its COM apartment, then the reservation.
use super::*;
use crate::engine::Request;
use std::{
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{self, RecvTimeoutError, SyncSender},
        Arc,
    },
    time::{Duration, Instant},
};
const POLL: Duration = Duration::from_millis(25);
const GRACE: Duration = Duration::from_millis(250);

#[derive(Default)]
pub(crate) struct Slot {
    active: AtomicBool,
}
impl Slot {
    pub(crate) fn occupied(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }
    fn acquire(self: &Arc<Self>) -> Result<Reservation> {
        self.active
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| "portablePending")?;
        Ok(Reservation(self.clone()))
    }
}
struct Reservation(Arc<Slot>);
impl Drop for Reservation {
    fn drop(&mut self) {
        self.0.active.store(false, Ordering::Release);
    }
}

#[derive(Default, Clone)]
pub(crate) struct Journal(Arc<Changes>);
#[derive(Default)]
struct Changes {
    attempted: AtomicBool,
    verified: AtomicUsize,
}
impl Journal {
    // Set BEFORE the first potentially durable call. A provider may perform
    // the mutation and lose its acknowledgement, including during cancellation.
    pub(super) fn writing(&self) {
        self.0.attempted.store(true, Ordering::Release);
    }
    pub(super) fn verified(&self) {
        self.0.verified.fetch_add(1, Ordering::Release);
    }
    pub(crate) fn partial_count(&self) -> Option<i64> {
        self.0
            .attempted
            .load(Ordering::Acquire)
            .then(|| self.0.verified.load(Ordering::Acquire) as i64)
    }
}

pub(super) struct Task {
    pub request: Request,
    pub words: Value,
    pub until: Instant,
    pub cancel: CancellationToken,
    pub journal: Journal,
    progress: SyncSender<(usize, usize)>,
}
impl Task {
    pub fn check(&self) -> Result<()> {
        if self.cancel.is_cancelled() {
            Err("cancelled")
        } else if Instant::now() >= self.until {
            Err("timeout")
        } else {
            Ok(())
        }
    }
    pub fn progress(&self, done: usize, total: usize) {
        let _ = self.progress.try_send((done, total));
    }
}

pub(super) fn supervise<T: Send + 'static>(
    slot: &Arc<Slot>,
    token: &CancellationToken,
    until: Instant,
    work: impl FnOnce() -> Result<T> + Send + 'static,
    mut tick: impl FnMut(),
) -> Result<T> {
    if token.is_cancelled() {
        return Err("cancelled");
    }
    if Instant::now() >= until {
        return Err("timeout");
    }
    let ownership = slot.acquire()?;
    let (send, recv) = mpsc::sync_channel(1);
    let worker_token = token.clone();
    std::thread::Builder::new()
        .name("portable-provider".into())
        .spawn(move || {
            let result = if worker_token.is_cancelled() {
                Err("cancelled")
            } else {
                work()
            };
            drop(ownership);
            let _ = send.send(result);
        })
        .map_err(|_| "internal")?;
    // Never join a blocked driver. After grace, reject conflicting operations
    // until the worker has actually unwound. No provider handle crosses threads.
    let mut stop = None;
    loop {
        let now = Instant::now();
        if stop.is_none() && (token.is_cancelled() || now >= until) {
            let reason = if token.is_cancelled() {
                "cancelled"
            } else {
                "timeout"
            };
            token.cancel();
            stop = Some((now + GRACE, reason));
        }
        let deadline = stop.map_or(until, |(limit, _)| limit);
        if now >= deadline {
            return Err("portablePending");
        }
        match recv.recv_timeout(POLL.min(deadline - now)) {
            Ok(result) => {
                if let Some((_, reason)) = stop {
                    return Err(reason);
                }
                if token.is_cancelled() {
                    return Err("cancelled");
                }
                if Instant::now() >= until {
                    return Err("timeout");
                }
                return result;
            }
            Err(RecvTimeoutError::Disconnected) => return Err("internal"),
            Err(RecvTimeoutError::Timeout) => {
                if stop.is_none() {
                    tick();
                }
            }
        }
    }
}

pub(crate) fn execute(job: &Job, journal: Journal) -> Result<Value> {
    let (progress, updates) = mpsc::sync_channel(8);
    let task = Task {
        request: job.request.clone(),
        words: crate::catalog(job.db)?,
        cancel: job.cancel.clone(),
        until: Instant::now()
            + Duration::from_secs(if job.request.kind == "portableBrowse" {
                30
            } else {
                3600
            }),
        journal,
        progress,
    };
    supervise(
        &job.queue.provider,
        &job.cancel,
        task.until,
        move || {
            task.check()?;
            if task.request.kind == "portableImport" {
                task.request.confirm()?;
                import(&task)
            } else {
                tree::workflow(&task)
            }
        },
        || {
            if let Some((done, total)) = updates.try_iter().take(8).last() {
                job.progress(done, total);
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Queue;
    #[test]
    fn blocked_provider_keeps_exclusive_ownership_after_bounded_cancel_and_timeout() {
        for explicit in [true, false] {
            let queue = Queue::default();
            let cancel = CancellationToken::default();
            let (started, begin) = mpsc::channel();
            let (release, unblock) = mpsc::channel();
            let (finished, finish) = mpsc::channel();
            let slot = queue.provider.clone();
            let stop = cancel.clone();
            let watcher = std::thread::spawn(move || {
                let until = Instant::now()
                    + if explicit {
                        Duration::from_secs(30)
                    } else {
                        Duration::from_millis(500)
                    };
                let c = stop.clone();
                let result = supervise(
                    &slot,
                    &stop,
                    until,
                    move || {
                        started.send(()).unwrap();
                        unblock.recv_timeout(Duration::from_secs(8)).unwrap();
                        assert!(c.is_cancelled());
                        Ok(())
                    },
                    || {},
                );
                finished.send(result).unwrap();
            });
            begin.recv_timeout(Duration::from_secs(3)).unwrap();
            if explicit {
                cancel.cancel();
            }
            // The call stays blocked until the test, independently, releases it.
            assert_eq!(
                finish.recv_timeout(Duration::from_secs(3)).unwrap(),
                Err("portablePending")
            );
            assert!(cancel.is_cancelled());
            assert!(queue.cancel_before_close());
            assert_eq!(queue.idle(|| Ok(())), Err("portablePending"));
            assert_eq!(
                supervise(
                    &queue.provider,
                    &Default::default(),
                    Instant::now() + Duration::from_secs(1),
                    || Ok(()),
                    || {}
                ),
                Err("portablePending")
            );
            release.send(()).unwrap();
            watcher.join().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while queue.provider.occupied() && Instant::now() < deadline {
                std::thread::sleep(POLL);
            }
            assert!(!queue.cancel_before_close());
            assert_eq!(queue.idle(|| Ok(())), Ok(()));
        }
    }
    #[test]
    fn cancellation_suppresses_late_success_and_releases_slot() {
        let slot = Arc::<Slot>::default();
        let token = CancellationToken::default();
        let cancel = token.clone();
        assert_eq!(
            supervise(
                &slot,
                &token,
                Instant::now() + Duration::from_secs(2),
                move || {
                    cancel.cancel();
                    Ok(1)
                },
                || {}
            ),
            Err("cancelled")
        );
        assert!(!slot.occupied());
        assert_eq!(
            supervise(
                &slot,
                &token,
                Instant::now() + Duration::from_secs(1),
                || -> Result<()> { panic!("queued work started") },
                || {}
            ),
            Err("cancelled")
        );
    }
}
