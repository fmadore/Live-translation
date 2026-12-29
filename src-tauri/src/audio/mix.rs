//! One sound out of the streams an application plays at once: two tabs of a browser, or a call and
//! the bell of its chat.
//!
//! A single stream goes straight through. Several are added up as far as each has delivered, so
//! that what was heard together stays together. One that delivers nothing for a second, as when it
//! is paused, is not waited for.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// How long a stream that delivers nothing is waited for. A sound card without timer scheduling,
/// as in every virtual machine, has its recordings delivered in bursts most of a second apart.
pub(super) const PATIENCE: Duration = Duration::from_secs(1);

/// How many samples a stream may be ahead of the others: two seconds. Only the clocks of two
/// different outputs ever drift that far apart.
const MOST_AHEAD: usize = 96_000;

#[derive(Default)]
pub(super) struct Mixer {
    streams: HashMap<u32, Stream>,
    mixed: Vec<f32>,
}

#[derive(Default)]
struct Stream {
    waiting: VecDeque<f32>,
    /// When it last delivered something.
    heard: Option<Instant>,
    ended: bool,
}

impl Mixer {
    /// Expect the stream `id`, or expect it again after it had ended.
    pub(super) fn add(&mut self, id: u32) {
        let stream = self.streams.entry(id).or_default();
        stream.ended = false;
        stream.heard = None;
    }

    /// The stream is over, once what it has delivered is mixed.
    pub(super) fn end(&mut self, id: u32) {
        if let Some(stream) = self.streams.get_mut(&id) {
            stream.ended = true;
        }
    }

    /// What the stream `id` has delivered.
    pub(super) fn push(&mut self, id: u32, samples: impl Iterator<Item = f32>, now: Instant) {
        if let Some(stream) = self.streams.get_mut(&id) {
            stream.waiting.extend(samples);
            stream.heard = Some(now);
        }
    }

    /// What can be handed on now, if anything.
    pub(super) fn take(&mut self, now: Instant) -> Option<&[f32]> {
        let longest = self.waiting(|_| true).max().unwrap_or(0);
        let ready = if longest > MOST_AHEAD {
            longest
        } else {
            self.waiting(|stream| stream.expected(now))
                .min()
                .unwrap_or(longest)
        };
        self.mixed.clear();
        self.mixed.resize(ready, 0.0);
        for stream in self.streams.values_mut() {
            let part = ready.min(stream.waiting.len());
            for (sum, sample) in self.mixed.iter_mut().zip(stream.waiting.drain(..part)) {
                *sum = (*sum + sample).clamp(-1.0, 1.0);
            }
        }
        self.streams
            .retain(|_, stream| !stream.ended || !stream.waiting.is_empty());
        (ready > 0).then_some(self.mixed.as_slice())
    }

    /// How many samples each of those streams has waiting.
    fn waiting(&self, which: impl Fn(&Stream) -> bool) -> impl Iterator<Item = usize> {
        self.streams
            .values()
            .filter(move |stream| which(stream))
            .map(|stream| stream.waiting.len())
    }
}

impl Stream {
    /// Whether the others wait for more of it.
    fn expected(&self, now: Instant) -> bool {
        !self.ended
            && self
                .heard
                .is_some_and(|heard| now.duration_since(heard) < PATIENCE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CALL: u32 = 1;
    const BELL: u32 = 2;

    /// A mixer that is told the time in milliseconds.
    struct Clocked {
        mixer: Mixer,
        start: Instant,
    }

    impl Clocked {
        fn with(streams: &[u32]) -> Self {
            let mut mixer = Mixer::default();
            for &id in streams {
                mixer.add(id);
            }
            Self {
                mixer,
                start: Instant::now(),
            }
        }

        fn at(&self, ms: u64) -> Instant {
            self.start + Duration::from_millis(ms)
        }

        /// What comes out once `id` has delivered `samples`.
        fn push(&mut self, ms: u64, id: u32, samples: &[f32]) -> Vec<f32> {
            let now = self.at(ms);
            self.mixer.push(id, samples.iter().copied(), now);
            self.take(ms)
        }

        fn take(&mut self, ms: u64) -> Vec<f32> {
            let now = self.at(ms);
            self.mixer.take(now).unwrap_or_default().to_vec()
        }
    }

    #[test]
    fn one_stream_goes_straight_through() {
        let mut mix = Clocked::with(&[CALL]);
        assert_eq!(mix.push(0, CALL, &[0.25, -0.5]), [0.25, -0.5]);
        assert_eq!(mix.push(30, CALL, &[0.75]), [0.75]);
        assert!(mix.take(60).is_empty());
    }

    #[test]
    fn streams_that_play_at_once_are_added_up_as_far_as_each_has_come() {
        let mut mix = Clocked::with(&[CALL, BELL]);
        // The bell has not rung yet, so the call does not wait for it.
        assert_eq!(mix.push(0, CALL, &[0.25]), [0.25]);
        assert!(mix.push(10, BELL, &[0.5, 0.5]).is_empty());
        assert_eq!(mix.push(30, CALL, &[0.25, 0.25, 0.125]), [0.75, 0.75]);
        assert_eq!(mix.push(40, BELL, &[0.5]), [0.625]);
        // Together too loud: as loud as can be, not turned over.
        assert!(mix.push(60, CALL, &[-0.75]).is_empty());
        assert_eq!(mix.push(70, BELL, &[-0.75]), [-1.0]);
    }

    /// A virtual machine's sound card: 25 pieces of one recording, then 25 of the other.
    #[test]
    fn bursts_are_mixed_and_not_put_one_after_the_other() {
        let mut mix = Clocked::with(&[CALL, BELL]);
        mix.push(0, BELL, &[]);
        mix.push(0, CALL, &[]);
        let mut out = Vec::new();
        for burst in 1..5 {
            for id in [CALL, BELL] {
                for _ in 0..25 {
                    out.extend(mix.push(burst * 750, id, &[0.25]));
                }
            }
        }
        assert_eq!(out, [0.5; 100]);
    }

    #[test]
    fn a_stream_that_delivers_nothing_is_waited_for_a_second_and_no_longer() {
        let mut mix = Clocked::with(&[CALL, BELL]);
        assert_eq!(mix.push(0, BELL, &[0.5]), [0.5]);
        assert!(mix.push(30, CALL, &[0.25]).is_empty());
        assert!(mix.push(990, CALL, &[0.25]).is_empty());
        assert_eq!(mix.push(1_010, CALL, &[0.25]), [0.25; 3]);
        assert_eq!(mix.push(1_040, CALL, &[0.25]), [0.25]);
        // Until it plays again.
        assert!(mix.push(1_050, BELL, &[0.5]).is_empty());
        assert_eq!(mix.push(1_070, CALL, &[0.25]), [0.75]);
    }

    #[test]
    fn what_a_stream_delivered_last_is_heard_after_it_has_ended() {
        let mut mix = Clocked::with(&[CALL, BELL]);
        mix.push(0, CALL, &[0.25]);
        mix.push(10, BELL, &[0.5, 0.5]);
        mix.mixer.end(BELL);
        assert_eq!(mix.push(30, CALL, &[0.25]), [0.75]);
        mix.mixer.end(CALL);
        assert_eq!(mix.take(40), [0.5]);
        assert!(mix.mixer.streams.is_empty());
        // Opened again under the same number.
        mix.mixer.add(CALL);
        assert_eq!(mix.push(50, CALL, &[0.25]), [0.25]);
        // Not one of the application's any more.
        assert!(mix.push(60, BELL, &[0.5]).is_empty());
    }

    #[test]
    fn a_faster_clock_does_not_pile_up_sound_for_ever() {
        let mut mix = Clocked::with(&[CALL, BELL]);
        mix.push(0, CALL, &[0.0]);
        let mut held = 0usize;
        let mut most = 0;
        for piece in 0..2_000 {
            // The call's output runs a third faster than the bell's.
            held += 4_000;
            held -= mix.push(piece * 30, CALL, &[0.25; 4_000]).len();
            held = held.saturating_sub(mix.push(piece * 30, BELL, &[0.25; 3_000]).len());
            most = most.max(held);
        }
        assert!(most <= MOST_AHEAD + 4_000, "{most} samples held back");
    }
}
