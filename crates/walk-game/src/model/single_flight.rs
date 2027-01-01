//! One run for a write that is asked for again before it has answered (a second click).

use std::future::Future;

use futures_util::future::{FutureExt, LocalBoxFuture, Shared, WeakShared};

/// A write's run: every clone resolves to the same answer.
pub type Run<T> = Shared<LocalBoxFuture<'static, T>>;

/// The latest write started. Only that one can be joined: in on, off, on, the last request must
/// reach the server even while the first is still unanswered.
///
/// The reference is weak, so a run whose callers are all gone is forgotten.
pub struct LatestWrite<K, T>(Option<(K, WeakShared<LocalBoxFuture<'static, T>>)>);

impl<K, T> Default for LatestWrite<K, T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<K: PartialEq, T: Clone + 'static> LatestWrite<K, T> {
    /// The unanswered run of `key`, when it is the latest write.
    pub fn running(&self, key: &K) -> Option<Run<T>> {
        let (latest, run) = self.0.as_ref()?;
        if latest != key {
            return None;
        }
        run.upgrade().filter(|run| run.peek().is_none())
    }

    /// Joins the unanswered run of `key`, dropping `write` unsent, or starts `write`.
    pub fn join(&mut self, key: K, write: impl Future<Output = T> + 'static) -> Run<T> {
        if let Some(run) = self.running(&key) {
            return run;
        }
        let run = write.boxed_local().shared();
        self.0 = run.downgrade().map(|weak| (key, weak));
        run
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::future::poll_fn;
    use std::rc::Rc;
    use std::task::Poll;

    #[derive(Clone, Default)]
    struct Server {
        received: Rc<Cell<u32>>,
        answer: Rc<Cell<Option<u32>>>,
    }

    impl Server {
        fn write(&self) -> impl Future<Output = u32> + 'static + use<> {
            let server = self.clone();
            let mut sent = false;
            poll_fn(move |_| {
                if !sent {
                    sent = true;
                    server.received.set(server.received.get() + 1);
                }
                server.answer.get().map_or(Poll::Pending, Poll::Ready)
            })
        }
    }

    fn poll(run: &mut Run<u32>) -> Option<u32> {
        run.now_or_never()
    }

    #[test]
    fn a_repeat_in_flight_shares_the_answer_and_a_later_one_is_sent() {
        let (server, mut writes) = (Server::default(), LatestWrite::default());
        let mut first = writes.join("post", server.write());
        assert_eq!(poll(&mut first), None);
        let mut second = writes.join("post", server.write());
        assert_eq!(poll(&mut second), None);
        assert_eq!(server.received.get(), 1);

        server.answer.set(Some(7));
        assert_eq!(poll(&mut first), Some(7));
        // Answered, though the second caller has not read it yet.
        assert!(writes.running(&"post").is_none());
        assert_eq!(poll(&mut second), Some(7));
        assert_eq!(server.received.get(), 1);

        assert_eq!(poll(&mut writes.join("post", server.write())), Some(7));
        assert_eq!(server.received.get(), 2);
    }

    #[test]
    fn a_dropped_caller_leaves_the_run_to_the_other_and_the_last_one_frees_it() {
        let (server, mut writes) = (Server::default(), LatestWrite::default());
        let mut first = writes.join("post", server.write());
        assert_eq!(poll(&mut first), None);
        let mut second = writes.join("post", server.write());
        drop(first);
        assert_eq!(poll(&mut second), None);
        assert_eq!(server.received.get(), 1);
        drop(second);
        assert!(writes.running(&"post").is_none());
        assert_eq!(poll(&mut writes.join("post", server.write())), None);
        assert_eq!(server.received.get(), 2);
    }

    #[test]
    fn a_different_write_is_sent_and_ends_the_joining() {
        let (server, mut writes) = (Server::default(), LatestWrite::default());
        let mut on = writes.join("on", server.write());
        let mut off = writes.join("off", server.write());
        let mut on_again = writes.join("on", server.write());
        for run in [&mut on, &mut off, &mut on_again] {
            assert_eq!(poll(run), None);
        }
        assert_eq!(server.received.get(), 3);
    }
}
