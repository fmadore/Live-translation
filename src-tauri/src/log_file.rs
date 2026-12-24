//! The problem log of an installed Windows app. A released build is a `windows` subsystem
//! program, so what it prints goes nowhere, and a session that failed left nothing to report.
//!
//! It holds this app's own warnings and errors, and where it panicked: never captions, audio or
//! keys (see `docs/privacy.md`). Nothing is written until something goes wrong, and nothing is
//! ever sent.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::sync::lock;

const FILE: &str = "live-translation.log";
/// The one kept before it, once `FILE` is full.
const PREVIOUS: &str = "live-translation.previous.log";
const MAX_BYTES: u64 = 512 * 1024;

pub struct LogFile {
    dir: PathBuf,
    max_bytes: u64,
    open: Mutex<Option<Open>>,
}

struct Open {
    file: File,
    bytes: u64,
}

impl LogFile {
    /// The log of the app called `identifier`, beside its other local data. `None` where the app
    /// keeps none: outside Windows, and in a debug build, which has a terminal.
    pub fn for_app(identifier: &str) -> Option<Self> {
        if !cfg!(windows) || cfg!(debug_assertions) {
            return None;
        }
        // The folder `app_local_data_dir` gives, which needs an app: this starts before it.
        let local = std::env::var_os("LOCALAPPDATA")?;
        Some(Self::new(
            Path::new(&local).join(identifier).join("logs"),
            MAX_BYTES,
        ))
    }

    fn new(dir: PathBuf, max_bytes: u64) -> Self {
        Self {
            dir,
            max_bytes,
            open: Mutex::new(None),
        }
    }

    fn append(&self, line: &[u8]) -> io::Result<()> {
        let mut open = lock(&self.open);
        let size = line.len() as u64;
        if open
            .as_ref()
            .is_some_and(|open| open.bytes + size > self.max_bytes)
        {
            // Closed first: Windows does not rename an open file.
            *open = None;
        }
        if open.is_none() {
            *open = Some(self.start(size)?);
        }
        if let Some(open) = open.as_mut() {
            open.file.write_all(line)?;
            open.bytes += size;
        }
        Ok(())
    }

    /// Open the file for a line of `size` bytes, and say which version writes what follows.
    ///
    /// A file with no room left becomes the previous one, and is then started again even if it
    /// could not be moved: another program may have either of the two open. The problems of the
    /// moment are the ones someone will want to read, and the policy gives the file a size.
    fn start(&self, size: u64) -> io::Result<Open> {
        std::fs::create_dir_all(&self.dir)?;
        let path = self.dir.join(FILE);
        let version = format!(
            "--- Live Translation {} ({})\n",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::ARCH
        );
        let mut bytes = std::fs::metadata(&path).map_or(0, |file| file.len());
        let mut file = if bytes + version.len() as u64 + size <= self.max_bytes {
            OpenOptions::new().create(true).append(true).open(&path)?
        } else {
            let previous = self.dir.join(PREVIOUS);
            // A file that another program keeps from being renamed can still be copied.
            if std::fs::rename(&path, &previous).is_err() {
                let _ = std::fs::copy(&path, &previous);
            }
            bytes = 0;
            File::create(&path)?
        };
        file.write_all(version.as_bytes())?;
        bytes += version.len() as u64;
        Ok(Open { file, bytes })
    }
}

/// What `tracing_subscriber` writes to: one whole line at a time. A log that cannot be written
/// must not trouble the session it is about, so a failure is dropped.
impl Write for &LogFile {
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        let _ = self.append(line);
        Ok(line.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Whether an event goes in the file: a problem, in the app's own words. Other crates' events are
/// left out, since what they put in them is not ours to vouch for.
pub fn records(target: &str, level: tracing::Level) -> bool {
    level <= tracing::Level::WARN
        && target
            .strip_prefix("live_translation_lib")
            .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}

/// Log every panic as well as what happened to it before.
pub fn record_panics() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        tracing::error!("{}", describe(panic));
        before(panic);
    }));
}

/// Where the app panicked, and why when the message is a fixed text. A message built as the app
/// runs can quote what it was handling: slicing a caption in the wrong place quotes the caption.
fn describe(panic: &PanicHookInfo<'_>) -> String {
    let place = panic
        .location()
        .map_or_else(|| "an unknown place".to_owned(), ToString::to_string);
    let thread = std::thread::current();
    let thread = thread.name().unwrap_or("unnamed");
    match panic.payload().downcast_ref::<&'static str>() {
        Some(message) => format!("panicked at {place} (thread {thread}): {message}"),
        None => format!("panicked at {place} (thread {thread})"),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use tracing_subscriber::Layer;
    use tracing_subscriber::layer::SubscriberExt;

    use super::*;

    #[test]
    fn only_the_apps_own_problems_are_written_and_only_once_there_is_one() {
        let dir = tempfile::tempdir().unwrap();
        let logs = dir.path().join("logs");
        let log = Arc::new(LogFile::new(logs.clone(), MAX_BYTES));
        let layer = tracing_subscriber::fmt::layer()
            .with_ansi(false)
            .with_writer(log)
            .with_filter(tracing_subscriber::filter::filter_fn(|event| {
                records(event.target(), *event.level())
            }));
        tracing::subscriber::with_default(tracing_subscriber::registry().with(layer), || {
            tracing::info!("a session started");
            tracing::error!(target: "reqwest::connect", "from another crate");
            tracing::error!(target: "live_translation_library", "from another crate");
            assert!(!logs.exists(), "nothing has gone wrong yet");
            tracing::warn!("the first problem");
            tracing::error!(target: "live_translation_lib::audio", "the second");
        });
        let text = std::fs::read_to_string(logs.join(FILE)).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3, "{text}");
        assert!(lines[0].contains(env!("CARGO_PKG_VERSION")));
        assert!(lines[1].ends_with("the first problem"));
        assert!(lines[2].ends_with("the second"));
    }

    #[test]
    fn a_full_log_is_kept_once_and_started_again() {
        let dir = tempfile::tempdir().unwrap();
        let log = LogFile::new(dir.path().to_owned(), 300);
        for number in 0..40 {
            (&log)
                .write_all(format!("problem {number} {}\n", "x".repeat(40)).as_bytes())
                .unwrap();
        }
        let read = |name| std::fs::read_to_string(dir.path().join(name)).unwrap();
        let (now, previous) = (read(FILE), read(PREVIOUS));
        assert!(now.len() <= 300 && previous.len() <= 300);
        assert!(now.contains("problem 39 "));
        assert!(previous.contains("problem 3"));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    /// The problems of the moment matter more than the old ones, and the policy gives a size.
    #[test]
    fn a_full_log_that_cannot_be_moved_is_emptied_and_goes_on() {
        let dir = tempfile::tempdir().unwrap();
        // A file is neither renamed nor copied onto a folder.
        std::fs::create_dir(dir.path().join(PREVIOUS)).unwrap();
        let log = LogFile::new(dir.path().to_owned(), 300);
        for number in 0..40 {
            (&log)
                .write_all(format!("problem {number} {}\n", "x".repeat(40)).as_bytes())
                .unwrap();
            let text = std::fs::read_to_string(dir.path().join(FILE)).unwrap();
            assert!(text.contains(&format!("problem {number} ")), "{text}");
            assert!(text.len() <= 300, "{} bytes: {text}", text.len());
        }
    }

    /// Windows renames no file that another program has open without sharing its deletion. It can
    /// still be copied, so nothing is lost.
    #[cfg(windows)]
    #[test]
    fn a_full_log_that_another_program_holds_is_copied() {
        use std::os::windows::fs::OpenOptionsExt;

        const FILE_SHARE_READ: u32 = 1;
        const FILE_SHARE_WRITE: u32 = 2;

        let dir = tempfile::tempdir().unwrap();
        let log = LogFile::new(dir.path().to_owned(), 300);
        (&log).write_all(b"the first problem\n").unwrap();
        let held = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .open(dir.path().join(FILE))
            .unwrap();
        for number in 0..6 {
            (&log)
                .write_all(format!("problem {number} {}\n", "x".repeat(40)).as_bytes())
                .unwrap();
        }
        drop(held);
        let read = |name| std::fs::read_to_string(dir.path().join(name)).unwrap();
        let (now, previous) = (read(FILE), read(PREVIOUS));
        assert!(previous.contains("the first problem"), "{previous}");
        assert!(now.contains("problem 5 ") && now.len() <= 300, "{now}");
    }

    /// A log that cannot be written is not the session's problem.
    #[test]
    fn a_folder_that_cannot_be_made_is_no_error() {
        let dir = tempfile::tempdir().unwrap();
        let taken = dir.path().join("logs");
        std::fs::write(&taken, b"a file").unwrap();
        assert!((&LogFile::new(taken, 300)).write_all(b"problem\n").is_ok());
    }

    #[test]
    fn a_panic_is_described_without_the_text_it_quotes() {
        let told = Arc::new(Mutex::new(Vec::new()));
        let telling = told.clone();
        // The hook is the whole program's: keep only this test's panics, and leave the rest to it.
        let here = std::thread::current().id();
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            if std::thread::current().id() == here {
                lock(&telling).push(describe(panic));
            } else {
                before(panic);
            }
        }));
        let caption = String::from("été privé");
        let quoted = std::panic::catch_unwind(|| caption[..1].len());
        let fixed = std::panic::catch_unwind(|| panic!("no window"));
        let _ = std::panic::take_hook();
        assert!(quoted.is_err() && fixed.is_err());
        let told = lock(&told);
        assert!(told[0].contains("log_file.rs:"), "{}", told[0]);
        assert!(!told[0].contains("priv"), "{}", told[0]);
        assert!(told[1].ends_with(": no window"), "{}", told[1]);
    }
}
