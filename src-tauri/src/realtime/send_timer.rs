//! What the pump sends of its own accord while no audio arrives, as pure decisions: it is told
//! when audio went out, and answers when to look next and what is due then. The socket pump owns
//! the sleep and the sending; this owns the reasons, so they are unit-tested without a server.

use std::time::Duration;

use tokio::time::Instant;

use super::turn_timer::IDLE;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Due {
    /// Nothing yet: look again at the next deadline.
    Nothing,
    /// Live audio has stopped arriving: `RealtimeProtocol::on_audio_idle`, once until it is back.
    AudioIdle,
    /// Nothing at all has gone out for long enough to send `RealtimeProtocol::keepalive`'s silence.
    Keepalive,
}

pub(super) struct SendTimer {
    /// The provider's `audio_idle_after` and its keepalive's `after`.
    idle_after: Option<Duration>,
    keepalive_after: Option<Duration>,
    /// When anything last went out: a chunk, silence or a flush.
    last_sent: Instant,
    /// When live audio last went out. `None` before any has, and once its end was acted on.
    last_live: Option<Instant>,
}

impl SendTimer {
    pub fn new(
        idle_after: Option<Duration>,
        keepalive_after: Option<Duration>,
        now: Instant,
    ) -> Self {
        Self {
            idle_after,
            keepalive_after,
            last_sent: now,
            last_live: None,
        }
    }

    /// A chunk of live audio went out, or one held through a handover.
    pub fn live(&mut self, now: Instant) {
        self.last_sent = now;
        self.last_live = Some(now);
    }

    /// Silence or a flush went out: it keeps the session open, and nothing follows it.
    pub fn filler(&mut self, now: Instant) {
        self.last_sent = now;
    }

    /// When to ask `due`.
    pub fn deadline(&self, now: Instant) -> Instant {
        let idle = self.idle_after.zip(self.last_live);
        let keepalive = self.keepalive_after.map(|after| self.last_sent + after);
        idle.map(|(after, live)| live + after)
            .into_iter()
            .chain(keepalive)
            .min()
            .unwrap_or(now + IDLE)
    }

    /// What to send now. The caller reports it with `filler` once it is out.
    pub fn due(&mut self, now: Instant) -> Due {
        if let Some((after, live)) = self.idle_after.zip(self.last_live)
            && live + after <= now
        {
            self.last_live = None;
            return Due::AudioIdle;
        }
        match self.keepalive_after {
            Some(after) if self.last_sent + after <= now => Due::Keepalive,
            _ => Due::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDLE_AFTER: Duration = Duration::from_millis(500);
    const KEEPALIVE: Duration = Duration::from_secs(10);

    fn timer(now: Instant) -> SendTimer {
        SendTimer::new(Some(IDLE_AFTER), Some(KEEPALIVE), now)
    }

    #[test]
    fn the_end_of_live_audio_is_acted_on_once_and_again_after_more() {
        let start = Instant::now();
        let mut timer = timer(start);
        assert_eq!(timer.deadline(start), start + KEEPALIVE, "no audio yet");

        timer.live(start);
        assert_eq!(timer.deadline(start), start + IDLE_AFTER);
        assert_eq!(timer.due(start + IDLE_AFTER / 2), Due::Nothing);
        let stopped = start + IDLE_AFTER;
        assert_eq!(timer.due(stopped), Due::AudioIdle);
        assert_eq!(timer.due(stopped), Due::Nothing, "once");

        let back = stopped + Duration::from_secs(3);
        timer.live(back);
        assert_eq!(timer.deadline(back), back + IDLE_AFTER);
        assert_eq!(timer.due(back + IDLE_AFTER), Due::AudioIdle);
    }

    /// As on a microphone, whose silence is audio: chunks that keep arriving keep moving the
    /// deadline, however long they go on.
    #[test]
    fn nothing_is_due_while_live_audio_keeps_arriving() {
        let start = Instant::now();
        let mut timer = timer(start);
        for chunk in 0..1_000 {
            let now = start + Duration::from_millis(100) * chunk;
            assert_eq!(timer.due(now), Due::Nothing);
            timer.live(now);
        }
    }

    #[test]
    fn a_quiet_source_is_kept_alive_from_whatever_went_out_last() {
        let start = Instant::now();
        let mut timer = timer(start);
        timer.live(start);
        let stopped = start + IDLE_AFTER;
        assert_eq!(timer.due(stopped), Due::AudioIdle);
        assert_eq!(timer.deadline(stopped), start + KEEPALIVE);

        // A flush went out as the audio stopped: the wait starts there.
        timer.filler(stopped);
        assert_eq!(timer.deadline(stopped), stopped + KEEPALIVE);
        assert_eq!(timer.due(start + KEEPALIVE), Due::Nothing);
        let first = stopped + KEEPALIVE;
        assert_eq!(timer.due(first), Due::Keepalive);
        // Its silence is not live audio: only the next keepalive follows it.
        timer.filler(first);
        assert_eq!(timer.deadline(first), first + KEEPALIVE);
        assert_eq!(timer.due(first + KEEPALIVE), Due::Keepalive);
    }

    #[test]
    fn a_provider_that_asks_for_neither_is_left_alone() {
        let start = Instant::now();
        let mut timer = SendTimer::new(None, None, start);
        timer.live(start);
        let later = start + KEEPALIVE * 10;
        assert_eq!(timer.due(later), Due::Nothing);
        assert_eq!(timer.deadline(later), later + IDLE);
    }
}
