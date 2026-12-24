//! cpal's host, and the one way the rest of the app asks it anything.
//!
//! On Windows and macOS a host is only a handle. On Linux it is a connection to the PulseAudio
//! or PipeWire server, and the app keeps a single one. cpal opens another for each host it is
//! asked for, and dropping the host does not dependably close it: the client's thread sleeps
//! until the server has something to say, which to an idle client is never. A capture checks
//! its device every couple of seconds, so after about three minutes the 64 connections a server
//! accepts were used up, and neither the capture nor any other program got another. An
//! unoptimised build is slow enough for the thread to notice the drop, so this only ever showed
//! in a release. Clippy refuses a host made anywhere else (`clippy.toml`).
#![expect(clippy::disallowed_methods, reason = "the one place that makes a host")]

#[cfg(target_os = "linux")]
pub(super) use linux_impl::ask;

/// What `question` learns from cpal's host.
#[cfg(not(target_os = "linux"))]
pub(super) fn ask<T>(question: impl FnOnce(&cpal::Host) -> anyhow::Result<T>) -> anyhow::Result<T> {
    question(&cpal::default_host())
}

#[cfg(target_os = "linux")]
mod linux_impl {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::{OnceLock, mpsc};
    use std::time::Duration;

    use anyhow::{Error, Result};
    use cpal::traits::HostTrait;

    use crate::audio::devices::Inconclusive;

    /// How long an answer is waited for. Between the two seconds after which cpal gives up
    /// connecting and the three a stop waits for a capture's thread (`session::capture`).
    const ANSWER_WITHIN: Duration = Duration::from_millis(2_500);

    type Question<Host> = Box<dyn FnOnce(&Host) + Send>;

    /// The asking thread's queue; never closed, so the thread ends only with the process.
    static QUESTIONS: OnceLock<Option<mpsc::Sender<Question<cpal::Host>>>> = OnceLock::new();

    /// What `question` learns from the sound server, over the connection everything shares, or
    /// from ALSA where there is no server.
    ///
    /// One thread asks every question. cpal waits without limit for a server that has stopped
    /// answering, so such a server holds up that thread, and a caller only [`ANSWER_WITHIN`].
    pub fn ask<T: Send + 'static>(
        question: impl FnOnce(&cpal::Host) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let questions = QUESTIONS.get_or_init(|| {
            let (sender, questions) = mpsc::channel();
            std::thread::Builder::new()
                .name("sound-server".into())
                .spawn(move || serve(&questions, cpal::default_host, still_connected))
                .inspect_err(|error| tracing::warn!("no sound-server thread: {error}"))
                .ok()
                .map(|_| sender)
        });
        match questions {
            Some(questions) => ask_through(questions, ANSWER_WITHIN, question),
            None => question(&cpal::default_host()),
        }
    }

    /// Whether the host the last question went to can take the next. A client does not reconnect
    /// by itself once the server has gone; an error of any other kind is an answer. ALSA is
    /// never kept, so that a server that starts after the app is found.
    fn still_connected(host: &cpal::Host) -> bool {
        host.id() == cpal::HostId::PulseAudio
            && host
                .devices()
                .err()
                .is_none_or(|error| error.kind() != cpal::ErrorKind::StreamInvalidated)
    }

    fn ask_through<Host, T: Send + 'static>(
        questions: &mpsc::Sender<Question<Host>>,
        within: Duration,
        question: impl FnOnce(&Host) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let (answer, answered) = mpsc::channel();
        let _ = questions.send(Box::new(move |host: &Host| {
            let _ = answer.send(question(host));
        }));
        answered.recv_timeout(within).map_err(|error| {
            Inconclusive(Error::new(error).context("the sound server did not answer"))
        })?
    }

    /// Put `questions` one after the other to one host: the first that `connect` makes, for as
    /// long as it is `usable`.
    fn serve<Host>(
        questions: &mpsc::Receiver<Question<Host>>,
        connect: impl Fn() -> Host,
        usable: impl Fn(&Host) -> bool,
    ) {
        let mut kept: Option<Host> = None;
        for question in questions {
            let last = kept.take();
            // A panic in the client costs the question that met it, and the connection.
            kept = catch_unwind(AssertUnwindSafe(|| {
                let host = last.filter(&usable).unwrap_or_else(&connect);
                question(&host);
                host
            }))
            .ok();
        }
    }

    #[cfg(test)]
    mod tests {
        use std::sync::atomic::{AtomicU32, Ordering};
        use std::sync::{Arc, Mutex, MutexGuard};
        use std::time::Instant;

        use super::*;
        use crate::sync::lock;

        /// Long enough for any answer that comes at all, on a busy machine too.
        const PATIENT: Duration = Duration::from_secs(20);

        /// A sound server that can be restarted and can hang. A connection is the number of the
        /// run it was made to.
        #[derive(Default)]
        struct Server {
            run: AtomicU32,
            connections: AtomicU32,
            hung: Mutex<()>,
        }

        impl Server {
            /// The server, and the queue of a thread that asks it.
            fn start() -> (Arc<Self>, mpsc::Sender<Question<u32>>) {
                let server = Arc::new(Self::default());
                let (questions, queue) = mpsc::channel();
                let (connecting, checking) = (server.clone(), server.clone());
                std::thread::spawn(move || {
                    serve(
                        &queue,
                        move || {
                            connecting.connections.fetch_add(1, Ordering::SeqCst);
                            connecting.run.load(Ordering::SeqCst)
                        },
                        move |&run| {
                            drop(lock(&checking.hung));
                            run == checking.run.load(Ordering::SeqCst)
                        },
                    );
                });
                (server, questions)
            }

            fn connections(&self) -> u32 {
                self.connections.load(Ordering::SeqCst)
            }

            fn restart(&self) {
                self.run.fetch_add(1, Ordering::SeqCst);
            }

            /// Nothing is answered while the guard lives.
            fn hang(&self) -> MutexGuard<'_, ()> {
                lock(&self.hung)
            }
        }

        fn run_that_answers(questions: &mpsc::Sender<Question<u32>>) -> u32 {
            ask_through(questions, PATIENT, |&run| Ok(run)).unwrap()
        }

        /// Three minutes of system audio asked 90 times, over as many connections.
        #[test]
        fn every_question_goes_over_one_connection_until_the_server_restarts() {
            let (server, questions) = Server::start();
            std::thread::scope(|scope| {
                for _ in 0..4 {
                    scope.spawn(|| {
                        for _ in 0..50 {
                            assert_eq!(run_that_answers(&questions), 0);
                        }
                    });
                }
            });
            assert_eq!(server.connections(), 1);

            server.restart();
            assert_eq!(run_that_answers(&questions), 1);
            assert_eq!(run_that_answers(&questions), 1);
            assert_eq!(server.connections(), 2);
        }

        #[test]
        fn a_server_that_hangs_holds_up_nobody_and_is_asked_again_once_it_answers() {
            let (server, questions) = Server::start();
            run_that_answers(&questions);

            let hung = server.hang();
            for _ in 0..3 {
                let asked = Instant::now();
                let error =
                    ask_through(&questions, Duration::from_millis(50), |&run| Ok(run)).unwrap_err();
                assert!(
                    error.is::<Inconclusive>() && error.to_string().contains("did not answer"),
                    "unexpected: {error:#}"
                );
                assert!(asked.elapsed() < PATIENT);
            }
            drop(hung);

            assert_eq!(run_that_answers(&questions), 0);
            assert_eq!(server.connections(), 1, "the same connection as before");
        }

        #[test]
        fn a_question_that_panics_costs_only_its_own_answer() {
            let (server, questions) = Server::start();
            let panicked = ask_through(&questions, PATIENT, |_| -> Result<()> {
                panic!("in the client")
            });
            assert!(panicked.is_err());
            assert_eq!(run_that_answers(&questions), 0);
            assert_eq!(server.connections(), 2);
        }

        /// What a capture's check returns is read by its type (`Rebind`, `CaptureLost`).
        #[test]
        fn an_error_from_the_question_keeps_its_type() {
            let (_server, questions) = Server::start();
            let error = ask_through(&questions, PATIENT, |_| -> Result<()> {
                Err(crate::audio::CaptureLost::OutputDisconnected.into())
            })
            .unwrap_err();
            assert!(error.is::<crate::audio::CaptureLost>());
        }
    }
}
