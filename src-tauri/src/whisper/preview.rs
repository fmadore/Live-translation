//! What is shown of a window while it is still being spoken.
//!
//! A local engine captions a window once it is over, up to ten seconds after its first words.
//! Until then, what there is of it is decoded every second or two and shown as words that are not
//! final yet, as the cloud engines send theirs; the window's own captions then take their place.
//! Pure: when to look and what to show, without a model, so that both can be tested.

use std::time::{Duration, Instant};

use super::reconcile::{Token, join, normalise, tokens, unspaced};

/// At most one preview a second, and the model rests twice as long as the last one took: it has
/// the windows to decode, and the computer has a call or a presentation to run.
const EVERY: Duration = Duration::from_secs(1);
const REST: u32 = 2;
/// How long one may take. A window that comes meanwhile waits for it, and words that take longer
/// to appear are little use.
pub const PATIENCE: Duration = Duration::from_secs(2);
/// After one that took longer, none for a while: a computer too slow for them needs its time for
/// the windows. Each one in a row that does is followed by twice as long a wait.
const FIRST_WAIT: Duration = Duration::from_secs(15);
const LONGEST_WAIT: Duration = Duration::from_secs(300);
/// Before another try at a model that is decoding for the other source.
const BUSY: Duration = Duration::from_millis(300);

/// When the next preview is due.
pub struct Pace {
    next: Option<Instant>,
    /// How long the next one that takes too long is followed by none.
    wait: Duration,
    waiting: bool,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            next: None,
            wait: FIRST_WAIT,
            waiting: false,
        }
    }
}

impl Pace {
    pub fn due(&self, now: Instant) -> bool {
        self.next.is_none_or(|next| now >= next)
    }

    /// The model was decoding for the other source.
    pub fn put_off(&mut self, now: Instant) {
        self.next = Some(now + BUSY);
    }

    /// One was made or given up, or there was nothing to make it of.
    pub fn took(&mut self, began: Instant, ended: Instant) {
        let took = ended.saturating_duration_since(began);
        self.waiting = took > PATIENCE;
        self.next = Some(if self.waiting {
            let next = ended + self.wait;
            self.wait = (self.wait * 2).min(LONGEST_WAIT);
            next
        } else {
            self.wait = FIRST_WAIT;
            (began + EVERY).max(ended + took * REST)
        });
    }

    /// A window has been captioned. Its last preview may have shown words that belong to the next
    /// one, and they have just gone from the screen: they are due back at once.
    pub fn window_over(&mut self) {
        if !self.waiting {
            self.next = None;
        }
    }
}

/// What is shown of the window being spoken.
#[derive(Default)]
pub struct Shown {
    text: String,
    words: Vec<String>,
    /// How many of `words` two readings in a row have agreed on.
    agreed: usize,
    /// The words of the last reading, shown or not.
    last: Vec<String>,
}

impl Shown {
    /// `text` is the latest reading of what has been said, and `ended` whether whoever says it has
    /// stopped since. What to show now, or `None` to leave what is shown.
    ///
    /// Each reading is of a little more speech than the last, and may take some of the words for
    /// others. The newest is shown at once, but for what two in a row have agreed on: that is not
    /// taken back unless two in a row then agree on something else, so words that have been read
    /// stay put.
    pub fn read(&mut self, text: &str, ended: bool) -> Option<&str> {
        let mut read = tokens(text);
        cut_at_loop(&mut read);
        // Cut off by the end of what there is, the last word is often heard as another.
        if !ended {
            read.pop();
        }
        let words: Vec<String> = read
            .iter()
            .map(|token| normalise(token.text))
            .filter(|word| !word.is_empty())
            .collect();
        let agreed = in_common(&self.last, &words);
        let kept = in_common(&self.words, &words);
        self.last.clone_from(&words);
        if kept < self.agreed && agreed <= kept {
            return None;
        }
        self.agreed = if kept < self.agreed {
            agreed
        } else {
            self.agreed.max(agreed)
        };
        // No more than the beginning of what is shown.
        if kept == words.len() {
            return None;
        }
        self.text = join(&read);
        self.words = words;
        Some(&self.text)
    }
}

/// How many words `a` and `b` have in common from their beginning.
fn in_common(a: &[String], b: &[String]) -> usize {
    a.iter().zip(b).take_while(|(a, b)| a == b).count()
}

/// How many words are a loop once they are said twice over. A final caption is held to more
/// (`collapse_repeats`), for people do repeat themselves; a preview had better miss that than show
/// a sentence again and again.
const LOOP: usize = 4;

/// Keep only the first of the words that the model says over again at once.
fn cut_at_loop(read: &mut Vec<Token<'_>>) {
    let keys: Vec<String> = read.iter().map(|token| normalise(token.text)).collect();
    let least = if keys.iter().any(|key| key.chars().any(unspaced)) {
        2 * LOOP
    } else {
        LOOP
    };
    let end = (0..keys.len()).find_map(|from| {
        let rest = &keys[from..];
        let again = |&n: &usize| rest[..n] == rest[n..2 * n];
        (least..=rest.len() / 2).find(again).map(|n| from + n)
    });
    if let Some(end) = end {
        read.truncate(end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quick_model_is_asked_every_second_and_a_slower_one_rests_between_two() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut pace = Pace::default();
        assert!(pace.due(start));
        pace.took(at(0), at(200));
        assert!(!pace.due(at(999)));
        assert!(pace.due(at(1_000)));
        // Eight tenths of a second, then 1.6 of rest.
        pace.took(at(1_000), at(1_800));
        assert!(!pace.due(at(3_399)));
        assert!(pace.due(at(3_400)));
        // Whatever the rest, a window that ends is followed by one of what comes after it.
        pace.took(at(3_400), at(4_400));
        pace.window_over();
        assert!(pace.due(at(4_401)));
    }

    #[test]
    fn a_computer_too_slow_for_previews_is_asked_less_and_less() {
        let start = Instant::now();
        let at = |seconds| start + Duration::from_secs(seconds);
        let mut pace = Pace::default();
        pace.took(at(0), at(3));
        // Not even after a window.
        pace.window_over();
        assert!(!pace.due(at(17)));
        assert!(pace.due(at(18)));
        pace.took(at(18), at(21));
        assert!(!pace.due(at(50)));
        assert!(pace.due(at(51)));
        for _ in 0..10 {
            pace.took(at(60), at(63));
        }
        assert!(!pace.due(at(362)));
        assert!(pace.due(at(363)));
        // One that keeps up again ends that.
        pace.took(at(363), at(364));
        assert!(pace.due(at(366)));
        pace.took(at(366), at(369));
        assert!(pace.due(at(384)));
    }

    #[test]
    fn a_busy_model_is_asked_again_shortly() {
        let now = Instant::now();
        let mut pace = Pace::default();
        pace.put_off(now);
        assert!(!pace.due(now + Duration::from_millis(299)));
        assert!(pace.due(now + Duration::from_millis(300)));
    }

    #[test]
    fn words_appear_as_they_are_spoken_but_for_the_one_being_spoken() {
        let mut shown = Shown::default();
        assert_eq!(shown.read("This is a rehears", false), Some("This is a"));
        assert_eq!(
            shown.read("This is a rehearsal recording for", false),
            Some("This is a rehearsal recording")
        );
        // The speaker has stopped: so has the word.
        assert_eq!(
            shown.read("This is a rehearsal recording for you.", true),
            Some("This is a rehearsal recording for you.")
        );
    }

    #[test]
    fn what_is_shown_already_is_not_shown_again() {
        let mut shown = Shown::default();
        assert!(shown.read("Good morning everyone.", true).is_some());
        assert_eq!(shown.read("Good morning, everyone", true), None);
        // Nor cut short by a reading that has not got as far.
        assert_eq!(shown.read("Good morning.", true), None);
        assert_eq!(shown.read("", true), None);
        assert_eq!(
            shown.read("Good morning everyone, welcome.", true),
            Some("Good morning everyone, welcome.")
        );
    }

    #[test]
    fn words_that_two_readings_agreed_on_change_only_when_two_agree_on_others() {
        let mut shown = Shown::default();
        assert!(shown.read("The captain appears just", true).is_some());
        // Only one had heard "captain": it is corrected at once.
        assert_eq!(
            shown.read("The captions appear just after", true),
            Some("The captions appear just after")
        );
        assert!(
            shown
                .read("The captions appear just after the", true)
                .is_some()
        );
        // Two have now heard "captions appear just after".
        assert_eq!(
            shown.read("The caption is appear just after the words", true),
            None
        );
        assert_eq!(
            shown.read("The captions appear just after the words and", true),
            Some("The captions appear just after the words and")
        );
        // Until two in a row say otherwise.
        assert_eq!(
            shown.read("The captions will appear just after", true),
            None
        );
        assert_eq!(
            shown.read("The captions will appear just after them", true),
            Some("The captions will appear just after them")
        );
    }

    #[test]
    fn a_sentence_said_over_and_over_is_shown_once() {
        let mut shown = Shown::default();
        let looped = "Les sous-titres apparaissent juste après. Les sous-titres apparaissent \
                      juste après. Les sous-titres";
        assert_eq!(
            shown.read(looped, true),
            Some("Les sous-titres apparaissent juste après.")
        );
        // Three words are what people do say twice.
        let mut shown = Shown::default();
        assert_eq!(
            shown.read("No, not yet. No, not yet.", true),
            Some("No, not yet. No, not yet.")
        );
    }

    #[test]
    fn scripts_without_spaces_are_read_by_the_character() {
        let mut shown = Shown::default();
        assert_eq!(shown.read("今日はいい天", false), Some("今日はいい"));
        assert_eq!(
            shown.read("今日はいい天気ですね。", true),
            Some("今日はいい天気ですね。")
        );
        let mut shown = Shown::default();
        assert_eq!(
            shown.read("字幕は後から直ります字幕は後から直ります字幕", true),
            Some("字幕は後から直ります")
        );
    }
}
