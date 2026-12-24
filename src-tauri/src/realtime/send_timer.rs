//! What the pump sends of its own accord while no audio arrives, as pure decisions: it is told
//! when audio went out, and answers when to look next and what is due then. The socket pump owns
//! the sleep and the sending; this owns the reasons, so they are unit-tested without a server.

use std::time::Duration;

use tokio::time::Instant;

use super::turn_timer::IDLE;
use crate::audio::CHUNK_MS;

/// How far apart live chunks are, and so the silence that stands in for them.
const CHUNK: Duration = Duration::from_millis(CHUNK_MS as u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Due {
    /// Nothing yet: look again at the next deadline.
    Nothing,
    /// Live audio has stopped arriving: `RealtimeProtocol::on_audio_idle`, once until it is back.
    AudioIdle,
    /// The keepalive's silence: the next of the chunks that follow live audio, or the one that
    /// keeps a quiet session open.
    Silence,
}

pub(super) struct SendTimer {
    /// The provider's `audio_idle_after`, `silence_after_audio` and its keepalive's `after`.
    idle_after: Option<Duration>,
    silence: Duration,
    keepalive_after: Option<Duration>,
    /// When anything last went out: a chunk, silence or a flush.
    last_sent: Instant,
    /// When live audio last went out. `None` before any has, and once its end was acted on.
    last_live: Option<Instant>,
    /// The silence that follows it: when the next chunk is due, and when it is over.
    trailing: Option<(Instant, Instant)>,
}

impl SendTimer {
    pub fn new(
        idle_after: Option<Duration>,
        silence: Duration,
        keepalive_after: Option<Duration>,
        now: Instant,
    ) -> Self {
        Self {
            idle_after,
            silence,
            keepalive_after,
            last_sent: now,
            last_live: None,
            trailing: None,
        }
    }

    /// A chunk of live audio went out, or one held through a handover.
    pub fn live(&mut self, now: Instant) {
        self.last_sent = now;
        self.last_live = Some(now);
        self.trailing = None;
    }

    /// Silence or a flush went out: it keeps the session open, and nothing follows it.
    pub fn filler(&mut self, now: Instant) {
        self.last_sent = now;
    }

    /// When to ask `due`.
    pub fn deadline(&self, now: Instant) -> Instant {
        let idle = self.idle_after.zip(self.last_live);
        let deadlines = [
            idle.map(|(after, live)| live + after),
            self.trailing.map(|(next, _)| next),
            self.keepalive_after.map(|after| self.last_sent + after),
        ];
        deadlines.into_iter().flatten().min().unwrap_or(now + IDLE)
    }

    /// What to send now. The caller reports it with `filler` once it is out.
    pub fn due(&mut self, now: Instant) -> Due {
        if let Some((after, live)) = self.idle_after.zip(self.last_live)
            && live + after <= now
        {
            self.last_live = None;
            self.trail(now, now + self.silence);
            return Due::AudioIdle;
        }
        if let Some((next, until)) = self.trailing
            && next <= now
        {
            // A send that was held up is not made up for: the pace is a live source's.
            self.trail((next + CHUNK).max(now), until);
            return Due::Silence;
        }
        match self.keepalive_after {
            Some(after) if self.last_sent + after <= now => Due::Silence,
            _ => Due::Nothing,
        }
    }

    fn trail(&mut self, next: Instant, until: Instant) {
        self.trailing = (next < until).then_some((next, until));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDLE_AFTER: Duration = Duration::from_millis(500);
    const KEEPALIVE: Duration = Duration::from_secs(10);

    fn timer(silence: Duration, now: Instant) -> SendTimer {
        SendTimer::new(Some(IDLE_AFTER), silence, Some(KEEPALIVE), now)
    }

    /// Run the timer as the pump does, with a send that takes no time: what was due by `until`,
    /// each with how long after `start`.
    fn run(timer: &mut SendTimer, start: Instant, until: Duration) -> Vec<(Duration, Due)> {
        let mut now = start;
        let mut sent = Vec::new();
        loop {
            now = timer.deadline(now).max(now);
            if now - start > until {
                return sent;
            }
            let due = timer.due(now);
            if due != Due::Nothing {
                timer.filler(now);
                sent.push((now - start, due));
            }
        }
    }

    #[test]
    fn the_end_of_live_audio_is_acted_on_once_and_again_after_more() {
        let start = Instant::now();
        let mut timer = timer(Duration::ZERO, start);
        assert_eq!(timer.deadline(start), start + KEEPALIVE, "no audio yet");

        timer.live(start);
        let quiet = Duration::from_secs(9);
        assert_eq!(timer.due(start + IDLE_AFTER / 2), Due::Nothing);
        assert_eq!(
            run(&mut timer, start, quiet),
            [(IDLE_AFTER, Due::AudioIdle)]
        );

        let back = start + quiet;
        timer.live(back);
        assert_eq!(run(&mut timer, back, quiet), [(IDLE_AFTER, Due::AudioIdle)]);
    }

    /// As on a microphone, whose silence is audio: chunks that keep arriving keep moving the
    /// deadline, however long they go on.
    #[test]
    fn nothing_is_due_while_live_audio_keeps_arriving() {
        let start = Instant::now();
        let mut timer = timer(Duration::from_secs(1), start);
        for chunk in 0..1_000 {
            let now = start + CHUNK * chunk;
            assert_eq!(timer.due(now), Due::Nothing);
            timer.live(now);
        }
    }

    /// Silence stands in for the live chunks, one at a time at their pace, and it ends.
    #[test]
    fn silence_follows_live_audio_at_its_pace_and_ends() {
        let start = Instant::now();
        let mut timer = timer(CHUNK * 3, start);
        timer.live(start);
        assert_eq!(
            run(&mut timer, start, KEEPALIVE),
            [
                (IDLE_AFTER, Due::AudioIdle),
                (IDLE_AFTER, Due::Silence),
                (IDLE_AFTER + CHUNK, Due::Silence),
                (IDLE_AFTER + CHUNK * 2, Due::Silence),
            ]
        );
    }

    #[test]
    fn live_audio_ends_the_silence() {
        let start = Instant::now();
        let mut timer = timer(CHUNK * 30, start);
        timer.live(start);
        let resumed = IDLE_AFTER + CHUNK * 2;
        assert_eq!(run(&mut timer, start, resumed).len(), 4);
        let back = start + resumed;
        timer.live(back);
        assert_eq!(timer.due(back + CHUNK), Due::Nothing);
        assert_eq!(timer.deadline(back), back + IDLE_AFTER);
    }

    /// A stalled send is not followed by a burst: some engines cap how fast audio may come.
    #[test]
    fn silence_that_was_held_up_goes_on_at_the_same_pace() {
        let start = Instant::now();
        let mut timer = timer(Duration::from_secs(3), start);
        timer.live(start);
        assert_eq!(timer.due(start + IDLE_AFTER), Due::AudioIdle);
        assert_eq!(timer.due(start + IDLE_AFTER), Due::Silence);
        let late = start + IDLE_AFTER + Duration::from_secs(1);
        assert_eq!(timer.due(late), Due::Silence);
        assert_eq!(timer.due(late), Due::Silence, "the one due by now");
        assert_eq!(timer.due(late), Due::Nothing);
        assert_eq!(timer.deadline(late), late + CHUNK);
    }

    #[test]
    fn a_quiet_source_is_kept_alive_from_whatever_went_out_last() {
        let start = Instant::now();
        let mut timer = timer(Duration::ZERO, start);
        timer.live(start);
        let flushed = IDLE_AFTER;
        assert_eq!(
            run(&mut timer, start, KEEPALIVE * 3),
            [
                (flushed, Due::AudioIdle),
                (flushed + KEEPALIVE, Due::Silence),
                (flushed + KEEPALIVE * 2, Due::Silence),
            ],
            "its own silence is not live audio"
        );
    }

    #[test]
    fn a_provider_that_asks_for_nothing_is_left_alone() {
        let start = Instant::now();
        let mut timer = SendTimer::new(None, Duration::ZERO, None, start);
        timer.live(start);
        let later = start + KEEPALIVE * 10;
        assert_eq!(timer.due(later), Due::Nothing);
        assert_eq!(timer.deadline(later), later + IDLE);
    }
}
