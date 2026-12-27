//! Cuts the spooled audio into the windows Whisper transcribes.
use std::ops::Range;

use super::spool::TimedChunk;

const RATE: usize = 16_000;
const SAMPLES_PER_MS: u64 = 16;
/// Captions arrive within a few seconds of speech at this length.
const WINDOW: usize = 10 * RATE;
/// Whisper encodes a 30-second frame whatever it is given, so a 10-second window pays for three
/// times the audio it carries. Once a backlog has built up, latency no longer matters and the
/// longest window that still fits in one frame clears it fastest: 28 seconds, plus at most one
/// chunk (a second) of overshoot. The same goes for a recording, which nobody waits to read.
const LONG_WINDOW: usize = 28 * RATE;
const OVERLAP: usize = RATE;
const SILENCE: usize = RATE * 8 / 10;
/// A chunk starting further than this beyond the end of what is held follows a pause or a
/// device gap, not capture jitter.
const GAP_MS: u64 = 250;
/// A recording's window is at least this full when it ends at a pause: a shorter one takes nearly
/// as long to decode.
const FULL: usize = 18 * RATE;
/// The same for a live source, whose captions should follow soon: the last words of a sentence that
/// ended before this wait for the next window.
const LIVE_FULL: usize = 6 * RATE;
/// Someone else may begin to speak after a pause this long, in another language. A second, less
/// what speech detection adds to the speech on either side of it (`vad::MARGIN`).
const TURN: usize = RATE * 6 / 10;
/// Less speech than this is too little to tell its language by.
const TOLD: usize = 5 * RATE;

pub struct Window {
    pub samples: Vec<f32>,
    pub start_ms: u64,
    /// How many of `samples` no later window has again, and the time they end at.
    pub consumed: usize,
    pub consumed_ms: u64,
    pub speech: bool,
    /// Cut with no pause to cut at, so perhaps in the middle of a sentence.
    pub mid_speech: bool,
}

/// The beginning of a window that is still being spoken.
pub struct SoFar<'a> {
    pub samples: &'a [f32],
    pub start_ms: u64,
}

/// Where nobody speaks in some samples, in order (`vad::Speech::pauses`).
pub type FindPauses<'a> = &'a dyn Fn(&[f32]) -> Vec<Range<usize>>;

/// How the windows of a recording are ended: where nobody speaks.
#[derive(Clone, Copy)]
pub struct AtPauses<'a> {
    pub find: FindPauses<'a>,
    /// The language of each window is detected, so two are best not in one: Whisper takes the
    /// whole window for one of them, and writes nonsense for what was said in the other.
    pub detecting: bool,
}

impl AtPauses<'_> {
    /// Where to end a window of `samples`: before what may be in another language, or else as
    /// late as it can be without cutting a word.
    fn cut(&self, samples: &[f32]) -> Option<usize> {
        let pauses = (self.find)(samples);
        self.turn(&pauses, samples.len())
            .or_else(|| late(&pauses, FULL))
    }

    /// Where someone else may begin to speak in what the end of the recording leaves.
    fn last_turn(&self, samples: &[f32]) -> Option<usize> {
        self.detecting
            .then(|| self.turn(&(self.find)(samples), samples.len()))
            .flatten()
    }

    fn turn(&self, pauses: &[Range<usize>], samples: usize) -> Option<usize> {
        let mut silence = 0;
        middle_of_longest(pauses.iter().filter(|pause| {
            let spoken = pause.start - silence;
            silence += pause.len();
            self.detecting && spoken >= TOLD && pause.len() >= TURN && pause.end < samples
        }))
    }
}

/// The best place to end a window at least `full`, among its pauses.
fn late(pauses: &[Range<usize>], full: usize) -> Option<usize> {
    middle_of_longest(pauses.iter().filter(|pause| pause.start >= full))
}

fn middle_of_longest<'a>(pauses: impl Iterator<Item = &'a Range<usize>>) -> Option<usize> {
    pauses
        .max_by_key(|pause| pause.len())
        .map(|pause| pause.start.midpoint(pause.end))
}

#[derive(Default)]
pub struct Segmenter<'a> {
    samples: Vec<f32>,
    start_ms: u64,
    /// Where each held chunk begins in `samples`, with its capture timestamp. Window times are
    /// read from these rather than counted in samples, so a capture clock that runs slightly
    /// fast or slow against the session clock cannot drift the captions over a long meeting.
    anchors: Vec<(usize, u64)>,
    /// Samples no window has covered yet. The overlap carried into the next window has been
    /// transcribed already, so a window made of nothing else needs no inference.
    fresh: usize,
    silent: usize,
    speech: bool,
    long: bool,
    pauses: Option<AtPauses<'a>>,
    /// For a live source, looked for once a window is full.
    find: Option<FindPauses<'a>>,
}

fn is_active(sample: f32) -> bool {
    // Conservative silence gate (~-80 dBFS). Quiet speech still reaches Whisper's own
    // no-speech classifier. Endpointing is an optimization, not an audio-loss policy.
    sample.abs() > 0.0001
}

impl<'a> Segmenter<'a> {
    /// For a recording, whose windows are always long.
    pub fn at_pauses(pauses: AtPauses<'a>) -> Self {
        Self {
            pauses: Some(pauses),
            ..Self::default()
        }
    }

    /// For a live source. A window ends at once where nothing at all is heard, which is free to
    /// tell but which few rooms have; a full one, where nobody speaks.
    pub fn live(find: FindPauses<'a>) -> Self {
        Self {
            find: Some(find),
            ..Self::default()
        }
    }

    /// Cut long windows while inference is behind; see `LONG_WINDOW`.
    pub fn set_long_windows(&mut self, long: bool) {
        self.long = long;
    }

    /// The capture time of the sample at `index` in `samples`.
    fn time_at(&self, index: usize) -> u64 {
        match self
            .anchors
            .iter()
            .rev()
            .find(|(offset, _)| *offset <= index)
        {
            Some(&(offset, ms)) => ms + (index - offset) as u64 / SAMPLES_PER_MS,
            None => self.start_ms + index as u64 / SAMPLES_PER_MS,
        }
    }

    pub fn push(&mut self, chunk: &TimedChunk) -> Vec<Window> {
        let mut ready = Vec::new();
        // A pause/device gap must not collapse the transcript's time axis. A chunk that starts
        // early (capture delivers in bursts) is jitter, not a gap.
        if !self.samples.is_empty()
            && chunk.start_ms > self.time_at(self.samples.len()) + GAP_MS
            && let Some(window) = self.finish()
        {
            ready.push(window);
        }
        if self.samples.is_empty() {
            self.start_ms = chunk.start_ms;
            self.anchors.clear();
        }
        let samples: Vec<f32> = chunk
            .pcm
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| f32::from(i16::from_le_bytes(*b)) / 32768.0)
            .collect();
        let active = samples.iter().copied().any(is_active);
        self.silent = if active {
            0
        } else {
            self.silent + samples.len()
        };
        self.speech |= active;
        self.anchors.push((self.samples.len(), chunk.start_ms));
        self.fresh += samples.len();
        self.samples.extend(samples);
        if let Some(pauses) = self.pauses {
            if self.samples.len() >= LONG_WINDOW {
                ready.push(match pauses.cut(&self.samples) {
                    Some(end) => self.take(end, 0),
                    None => self.take(self.samples.len(), OVERLAP),
                });
            }
            return ready;
        }
        // A pause is the best place to cut, and brings its caption sooner. With long windows it is
        // their number that counts, so there a pause only ends one that is half full.
        let (window, least, full) = if self.long {
            (LONG_WINDOW, LONG_WINDOW / 2, FULL)
        } else {
            (WINDOW, RATE, LIVE_FULL)
        };
        if self.silent >= SILENCE && self.samples.len() >= least {
            if let Some(window) = self.finish() {
                ready.push(window);
            }
        } else if self.samples.len() >= window {
            // Cut in the middle of a sentence, each half would be captioned as one of its own.
            let pause = self.find.and_then(|find| late(&find(&self.samples), full));
            ready.push(match pause {
                Some(end) => self.take(end, 0),
                None => self.take(self.samples.len(), OVERLAP),
            });
        }
        ready
    }

    /// What is held of the next window, once a second of it is new and not all of it silent.
    pub fn so_far(&self) -> Option<SoFar<'_>> {
        (self.speech && self.fresh >= RATE).then_some(SoFar {
            samples: &self.samples,
            start_ms: self.start_ms,
        })
    }

    /// The first `heard` samples, as a window. The next one hears the last `again` of them as well,
    /// for a word that may have been cut.
    fn take(&mut self, heard: usize, again: usize) -> Window {
        let consumed = heard - again;
        // Re-anchor on the timestamp of the chunk the cut falls in, but never move backwards:
        // captions stay in order even when capture timestamps jitter.
        let next_start = self.time_at(consumed).max(self.start_ms);
        let mut samples = std::mem::take(&mut self.samples);
        self.samples = samples[consumed..].to_vec();
        samples.truncate(heard);
        let start_ms = self.start_ms;
        self.start_ms = next_start;
        self.anchors = std::iter::once((0, next_start))
            .chain(
                self.anchors
                    .iter()
                    .filter(|(offset, _)| *offset > consumed)
                    .map(|&(offset, ms)| (offset - consumed, ms)),
            )
            .collect();
        let speech = self.speech && self.fresh > 0;
        self.speech = self.samples.iter().copied().any(is_active);
        self.fresh = self.samples.len() - again;
        self.silent = self.silent.min(self.fresh);
        Window {
            samples,
            start_ms,
            consumed,
            consumed_ms: next_start,
            speech,
            mid_speech: again > 0,
        }
    }

    /// Everything held, as one window: after a gap, or when input has gone quiet (Pause, or
    /// system audio with nothing playing) so the last words are not left waiting for more audio
    /// that may not come.
    pub fn finish(&mut self) -> Option<Window> {
        if self.samples.is_empty() {
            None
        } else {
            Some(self.take(self.samples.len(), 0))
        }
    }

    /// What is held at the end of input, which for a recording can be nearly a whole window.
    pub fn end(&mut self) -> Vec<Window> {
        let mut windows = Vec::new();
        while let Some(end) = self
            .pauses
            .and_then(|pauses| pauses.last_turn(&self.samples))
        {
            windows.push(self.take(end, 0));
        }
        windows.extend(self.finish());
        windows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(start_ms: u64, sample: i16) -> TimedChunk {
        TimedChunk {
            start_ms,
            pcm: sample.to_le_bytes().repeat(1600),
        }
    }
    #[test]
    fn windows_preserve_every_sample_including_short_final_tail() {
        let mut segmenter = Segmenter::default();
        let mut consumed = 0;
        let mut starts = Vec::new();
        for i in 0..205 {
            for window in segmenter.push(&frame(i * 100, 100)) {
                consumed += window.consumed;
                starts.push(window.start_ms);
            }
        }
        consumed += segmenter.finish().unwrap().consumed;
        assert_eq!(consumed, 205 * 1600);
        assert_eq!(starts, vec![0, 9000]);
    }

    /// Cut a recording of `length` tenths of a second in which nobody speaks from the first to
    /// the second of each of `pauses`, in tenths as well: where each window starts and ends.
    fn recording(length: u64, pauses: &[(u64, u64)], detecting: bool) -> Vec<(u64, u64)> {
        // The room's own noise, which is never the silence a live source is cut at.
        let find = |samples: &[f32]| {
            let mut found: Vec<Range<usize>> = Vec::new();
            for (at, _) in samples.iter().enumerate().filter(|(_, s)| **s < 0.001) {
                match found.last_mut() {
                    Some(last) if last.end == at => last.end += 1,
                    _ => found.push(at..at + 1),
                }
            }
            found
        };
        let mut segmenter = Segmenter::at_pauses(AtPauses {
            find: &find,
            detecting,
        });
        let mut windows = Vec::new();
        for i in 0..length {
            let quiet = pauses.iter().any(|&(from, to)| (from..to).contains(&i));
            windows.extend(segmenter.push(&frame(i * 100, if quiet { 10 } else { 100 })));
        }
        windows.extend(segmenter.end());
        let mut read = 0;
        for window in &windows {
            assert_eq!(window.start_ms * SAMPLES_PER_MS, read);
            read += window.consumed as u64;
        }
        assert_eq!(read, length * 1600, "a sample was lost");
        windows
            .iter()
            .map(|window| {
                let length = window.samples.len() as u64 / SAMPLES_PER_MS;
                (window.start_ms, window.start_ms + length)
            })
            .collect()
    }

    #[test]
    fn a_recording_is_cut_where_nobody_speaks_late_in_each_window() {
        // Of the two that are late enough, the longer; the longest of all is too soon.
        assert_eq!(
            recording(500, &[(90, 100), (200, 204), (240, 246)], false),
            [(0, 24_300), (24_300, 50_000)]
        );
        // The window can end in a pause.
        assert_eq!(
            recording(400, &[(270, 300)], false),
            [(0, 27_500), (27_500, 40_000)]
        );
    }

    #[test]
    fn where_somebody_always_speaks_a_second_is_heard_twice() {
        assert_eq!(recording(500, &[], true), [(0, 28_000), (27_000, 50_000)]);
    }

    #[test]
    fn a_window_ends_before_what_may_be_in_another_language() {
        // One speaks for nine seconds, another for twenty, and then nobody for nine.
        let pauses = [(0, 10), (100, 107), (307, 400)];
        assert_eq!(
            recording(500, &pauses, true),
            [(0, 10_350), (10_350, 34_550), (34_550, 50_000)]
        );
        // With the language chosen, there is no other to make room for.
        assert_eq!(
            recording(500, &pauses, false),
            [(0, 28_000), (27_000, 50_000)]
        );
    }

    #[test]
    fn a_short_pause_or_a_few_words_do_not_end_a_window() {
        let whole = [(0, 28_000), (27_000, 40_000)];
        assert_eq!(recording(400, &[(60, 65)], true), whole);
        // Long enough, but after three seconds of speech.
        assert_eq!(recording(400, &[(0, 40), (70, 90)], true), whole);
    }

    #[test]
    fn the_end_of_a_recording_is_cut_only_for_another_language() {
        let pauses = [(60, 70), (130, 150), (240, 260)];
        assert_eq!(recording(260, &pauses, false), [(0, 26_000)]);
        // At the longest, but not where nothing follows; then at none of those that are left,
        // each after too little speech or before none.
        assert_eq!(
            recording(260, &pauses, true),
            [(0, 14_000), (14_000, 26_000)]
        );
    }

    /// A live source that is never silent, cut with the pauses `find` finds in what is held:
    /// where each window starts, and its length in tenths of a second.
    fn live(length: u64, find: FindPauses<'_>) -> Vec<(u64, usize)> {
        let mut segmenter = Segmenter::live(find);
        let mut windows = Vec::new();
        for i in 0..length {
            windows.extend(segmenter.push(&frame(i * 100, 100)));
        }
        windows.extend(segmenter.finish());
        let read: usize = windows.iter().map(|window| window.consumed).sum();
        assert_eq!(read as u64, length * 1600, "a sample was lost");
        windows
            .iter()
            .map(|window| (window.start_ms, window.samples.len() / 1600))
            .collect()
    }

    #[test]
    fn a_full_live_window_ends_at_its_longest_late_pause() {
        // The longest of all is too soon; what follows the cut begins the next window.
        let find = |samples: &[f32]| {
            assert_eq!(
                samples.len(),
                WINDOW,
                "looked for before the window was full"
            );
            vec![
                2 * RATE..4 * RATE,
                7 * RATE..8 * RATE,
                9 * RATE..9 * RATE + 100,
            ]
        };
        assert_eq!(live(150, &find), [(0, 75), (7_500, 75)]);
        let mut segmenter = Segmenter::live(&find);
        let cut = (0..100).find_map(|i| segmenter.push(&frame(i * 100, 100)).pop());
        assert!(!cut.unwrap().mid_speech);
    }

    #[test]
    fn a_live_window_without_a_late_pause_is_cut_with_a_second_heard_twice() {
        assert_eq!(
            live(150, &|_| Vec::from([
                2 * RATE..4 * RATE,
                5 * RATE..6 * RATE - 1
            ])),
            [(0, 100), (9_000, 60)]
        );
        let mut segmenter = Segmenter::default();
        let cut = (0..100).find_map(|i| segmenter.push(&frame(i * 100, 100)).pop());
        assert!(cut.unwrap().mid_speech);
        assert!(!segmenter.finish().unwrap().mid_speech);
    }

    #[test]
    fn pause_gap_keeps_elapsed_timestamps_and_silence_does_not_infer() {
        let mut segmenter = Segmenter::default();
        segmenter.push(&frame(1000, 100));
        let windows = segmenter.push(&frame(5000, 0));
        assert_eq!(windows[0].start_ms, 1000);
        let tail = segmenter.finish().unwrap();
        assert_eq!(tail.start_ms, 5000);
        assert!(!tail.speech);
    }

    #[test]
    fn a_gap_is_more_than_250_ms_beyond_the_held_audio() {
        // The first frame ends at 100 ms, so 350 ms is exactly 250 ms late: still contiguous.
        let mut segmenter = Segmenter::default();
        segmenter.push(&frame(0, 100));
        assert!(segmenter.push(&frame(350, 100)).is_empty());
        assert_eq!(segmenter.finish().unwrap().consumed, 3200);

        let mut segmenter = Segmenter::default();
        segmenter.push(&frame(0, 100));
        let windows = segmenter.push(&frame(351, 100));
        assert_eq!(windows.len(), 1);
        assert_eq!((windows[0].start_ms, windows[0].consumed), (0, 1600));
        assert_eq!(segmenter.finish().unwrap().start_ms, 351);
    }

    #[test]
    fn backwards_timestamps_are_jitter_and_window_starts_never_go_backwards() {
        let mut segmenter = Segmenter::default();
        let mut starts = Vec::new();
        let mut consumed = 0;
        // Bursty delivery: every other chunk is stamped 80 ms earlier than contiguous.
        for i in 0..120u64 {
            let start = i * 100 - if i % 2 == 1 { 80 } else { 0 };
            for window in segmenter.push(&frame(start, 100)) {
                starts.push(window.start_ms);
                consumed += window.consumed;
            }
        }
        let tail = segmenter.finish().unwrap();
        starts.push(tail.start_ms);
        consumed += tail.consumed;
        assert_eq!(consumed, 120 * 1600, "jitter must not split or drop audio");
        assert!(
            starts.windows(2).all(|pair| pair[0] <= pair[1]),
            "{starts:?}"
        );
        assert_eq!(starts.len(), 2);
    }

    #[test]
    fn window_times_follow_capture_timestamps_rather_than_sample_counts() {
        // The capture clock runs 1% slow against the session clock: each 100 ms chunk is
        // stamped 101 ms after the last. Counting samples would put the second window at
        // 9000 ms; the chunk it starts in says 9090.
        let mut segmenter = Segmenter::default();
        let mut starts = Vec::new();
        for i in 0..200u64 {
            for window in segmenter.push(&frame(i * 101, 100)) {
                starts.push(window.start_ms);
            }
        }
        assert_eq!(starts, [0, 9090]);
        assert_eq!(segmenter.finish().unwrap().start_ms, 18180);
    }

    #[test]
    fn a_backlog_switches_to_long_windows_with_exact_times() {
        let mut segmenter = Segmenter::default();
        segmenter.set_long_windows(true);
        let mut windows = Vec::new();
        for i in 0..600u64 {
            windows.extend(segmenter.push(&frame(i * 100, 100)));
        }
        let cuts: Vec<(u64, usize)> = windows
            .iter()
            .map(|w| (w.start_ms, w.samples.len()))
            .collect();
        assert_eq!(cuts, [(0, LONG_WINDOW), (27_000, LONG_WINDOW)]);
        // Back to normal once the backlog has gone.
        segmenter.set_long_windows(false);
        let mut next = Vec::new();
        for i in 600..700u64 {
            next.extend(segmenter.push(&frame(i * 100, 100)));
        }
        assert_eq!((next[0].start_ms, next[0].samples.len()), (54_000, WINDOW));
    }

    #[test]
    fn a_final_window_holding_only_transcribed_overlap_needs_no_inference() {
        let mut segmenter = Segmenter::default();
        let mut windows = Vec::new();
        for i in 0..100u64 {
            windows.extend(segmenter.push(&frame(i * 100, 100)));
        }
        assert!(windows.pop().unwrap().speech);
        // Input went quiet right after a cut: the held second was in that window already.
        let idle = segmenter.finish().unwrap();
        assert_eq!((idle.start_ms, idle.consumed), (9000, OVERLAP));
        assert!(!idle.speech);
        assert!(segmenter.finish().is_none());
    }

    #[test]
    fn going_quiet_mid_window_releases_the_held_speech() {
        let mut segmenter = Segmenter::default();
        for i in 0..25u64 {
            assert!(segmenter.push(&frame(i * 100, 100)).is_empty());
        }
        let window = segmenter.finish().unwrap();
        assert!(window.speech);
        assert_eq!((window.start_ms, window.consumed), (0, 25 * 1600));
    }
}
