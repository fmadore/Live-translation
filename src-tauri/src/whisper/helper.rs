//! The local helper programs (`whisper-vulkan` on the graphics processor, `whisper-npu` on a
//! Qualcomm Hexagon NPU, and `transcribe-helper` for Cohere Transcribe 2 on the processor), seen
//! from the app: started when a session begins, sent each window over the framed
//! `helper_common::protocol` stream, and stopped with the session. Every way a helper can fail —
//! it cannot start (for example, no Vulkan loader on the PC), it finds no usable device, it stops
//! answering, it dies — comes back here as an error; for Whisper on Vulkan or NPU the caller falls
//! back to the processor, and for Cohere it retries once on a fresh helper.

use std::collections::VecDeque;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use tokio_util::sync::CancellationToken;

use super::engine::{self, Decode, RawSegment, Request, Response};
use super::models::ModelLease;
use crate::sync::lock;

/// How long each kind of request may take before the helper is taken to have hung.
#[derive(Debug, Clone, Copy)]
struct Timeouts {
    load: Duration,
    decode: Duration,
    tokenize: Duration,
}

const TIMEOUTS: Timeouts = Timeouts {
    // Loading includes building the device's compute pipelines, which a first run on a slow
    // driver can take a while over; a driver that hangs must not hold the session's start for
    // longer, and the session's discard token ends the wait sooner.
    load: Duration::from_secs(120),
    // A window takes well under a second on a graphics processor; one that takes a minute has
    // hung.
    decode: Duration::from_secs(60),
    tokenize: Duration::from_secs(10),
};
/// The Cohere helper's: it decodes on the processor, where a slow laptop may take a minute over
/// a long window of the 2B model, and it hashes up to 1.3 GiB before it loads.
const PROCESSOR_TIMEOUTS: Timeouts = Timeouts {
    load: Duration::from_secs(300),
    decode: Duration::from_secs(300),
    tokenize: Duration::from_secs(10),
};
/// Which helper binary a [`Worker`] drives, so its logs, thread names, error wording, timeouts,
/// and retry policy match the actual process rather than assuming Vulkan.
#[derive(Debug, Clone, Copy)]
struct Helper {
    label: &'static str,
    thread_prefix: &'static str,
    timeouts: Timeouts,
    /// Whether `Worker::decode` retries a `Response::Failed` once on the live helper.
    /// True for Vulkan (a transient driver/VRAM failure may pass); false for Cohere because
    /// `decode_cohere` already performs one restart-and-retry.
    retry_failed_window: bool,
}

const VULKAN_HELPER: Helper = Helper {
    label: "graphics processor helper",
    thread_prefix: "whisper-vulkan",
    timeouts: TIMEOUTS,
    retry_failed_window: true,
};

const NPU_HELPER: Helper = Helper {
    label: "NPU helper",
    thread_prefix: "whisper-npu",
    timeouts: TIMEOUTS,
    retry_failed_window: true,
};

const COHERE_HELPER: Helper = Helper {
    label: "Cohere helper",
    thread_prefix: "transcribe-helper",
    timeouts: PROCESSOR_TIMEOUTS,
    retry_failed_window: false,
};

/// How often a wait for an answer looks at the discard token.
const POLL: Duration = Duration::from_millis(100);
/// How many of the helper's last lines on standard error are kept to say why it failed.
const RECENT_LINES: usize = 40;
/// How long to wait for the last of those lines once the helper has ended.
const LAST_WORDS: Duration = Duration::from_millis(300);
/// How long a helper that was killed is waited for. It goes in a moment, unless it is stuck in a
/// call to the graphics driver: the kill then takes effect only when the call returns, and the
/// session's stop must not wait for that.
const GONE_WITHIN: Duration = Duration::from_secs(5);
/// How long the lines written before an answer may take to be read, once the answer has been:
/// they come through another pipe, on another thread.
const LOG_LAG: Duration = Duration::from_millis(100);
/// The longest reason shown to the operator.
const MAX_REASON: usize = 240;

/// The helper beside the app's own executable, where the installer puts it, when there is one.
/// None on macOS, where Whisper uses the graphics processor through Metal in the app itself.
pub fn helper_path() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        return None;
    }
    let name = format!("whisper-vulkan{}", std::env::consts::EXE_SUFFIX);
    let path = std::env::current_exe().ok()?.with_file_name(name);
    path.is_file().then_some(path)
}

/// The Cohere helper (`transcribe-helper`) beside the app's own executable, where every
/// installer puts it, on every system: Cohere Transcribe 2 runs only there.
pub fn cohere_helper_path() -> Option<PathBuf> {
    let name = format!("transcribe-helper{}", std::env::consts::EXE_SUFFIX);
    let path = std::env::current_exe().ok()?.with_file_name(name);
    path.is_file().then_some(path)
}

/// The Hexagon NPU helper (`whisper-npu.exe`) beside the app's executable on Windows ARM64,
/// where the ARM64 MSIX puts it. `None` on other systems and architectures.
pub fn npu_helper_path() -> Option<PathBuf> {
    if !(cfg!(windows) && cfg!(target_arch = "aarch64")) {
        return None;
    }
    let name = format!("whisper-npu{}", std::env::consts::EXE_SUFFIX);
    let path = std::env::current_exe().ok()?.with_file_name(name);
    path.is_file().then_some(path)
}

/// Whether this computer has both the `whisper-npu` helper beside the app and a usable Qualcomm
/// Hexagon NPU. Checked once per app run via `whisper-npu --probe` (about 200 ms on Snapdragon;
/// instant `false` when the helper is absent). Call from a blocking thread, not an async worker.
pub fn npu_available() -> bool {
    static AVAILABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *AVAILABLE.get_or_init(|| {
        let Some(program) = npu_helper_path() else {
            return false;
        };
        probe_npu(&program)
    })
}

fn probe_npu(program: &Path) -> bool {
    let mut command = Command::new(program);
    command
        .arg("--probe")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let Ok(mut child) = command.spawn() else {
        return false;
    };
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}

/// One request on its way to the helper: its JSON frame, and a window's samples, which are
/// framed as they are written.
struct Outgoing {
    /// Which `ask` sent it, so an acknowledgement left over from an earlier one is not taken
    /// for this one's.
    serial: u64,
    request: Vec<u8>,
    samples: Option<Vec<u8>>,
}

pub struct Worker {
    /// The helper's process; `None` for the tests' helper, which is a thread.
    child: Option<Child>,
    /// Requests for the thread that owns the helper's input. Writing there rather than here
    /// keeps every request's timeout and discard over the write too: a helper that is alive
    /// but not reading would otherwise block a window's 1.8 MB in a pipe write, with the
    /// inference lock held, before any wait began. `None` once the helper was ended, which closes
    /// the input.
    outgoing: Option<mpsc::Sender<Outgoing>>,
    /// What became of each write, by serial.
    written: Receiver<(u64, io::Result<()>)>,
    serial: u64,
    /// What the helper answers, read on a thread of its own so every wait can time out.
    answers: Receiver<io::Result<Response>>,
    /// Its last lines on standard error since the last request that it answered, and the thread
    /// reading them.
    recent: Arc<Mutex<VecDeque<String>>>,
    log: Option<JoinHandle<()>>,
    /// Whether it answered the last request.
    answered: bool,
    /// Whether its pipes have closed: it has ended, or is about to.
    closed: bool,
    helper: Helper,
    timeouts: Timeouts,
    /// The graphics processor, as its driver names it.
    pub device: String,
    /// The model's text context, for the names-and-terms prompt's budget.
    pub text_context: i32,
}

/// What became of one request for a window: decoded, or answered as failed by a helper that is
/// still running and can take another (`Ok(Err)`). `Err` is the helper itself failing: it could
/// not be written to, its answer was unreadable, it stopped answering or it ended.
type Attempt = Result<Result<(Vec<RawSegment>, i32), String>>;

impl Worker {
    /// Start `program` and load the leased model on the graphics processor it chooses. `abort`
    /// ends the wait for the load, and the helper with it: the session's start holds the
    /// lifecycle lock meanwhile.
    pub fn start(
        program: &Path,
        lease: &ModelLease,
        allow_software: bool,
        abort: &CancellationToken,
    ) -> Result<Self> {
        Self::spawn_load(
            program,
            &Request::Load {
                path: lease.path.clone(),
                bytes: lease.id().bytes(),
                sha256: lease.id().sha256().to_owned(),
                allow_software,
            },
            abort,
            VULKAN_HELPER,
        )
    }

    /// Start the Hexagon NPU helper (`whisper-npu`) and load the precompiled ONNX/QNN model in
    /// `model_dir` (verified against `bytes` and `sha256`).
    pub fn start_npu(
        program: &Path,
        model_dir: &Path,
        bytes: u64,
        sha256: &str,
        allow_software: bool,
        abort: &CancellationToken,
    ) -> Result<Self> {
        Self::spawn_load(
            program,
            &Request::Load {
                path: model_dir.to_owned(),
                bytes,
                sha256: sha256.to_owned(),
                allow_software,
            },
            abort,
            NPU_HELPER,
        )
    }

    /// Start the Cohere helper, which speaks the same protocol, and load the leased model on
    /// the processor, with the processor's longer timeouts.
    pub fn start_on_processor(
        program: &Path,
        lease: &ModelLease,
        abort: &CancellationToken,
    ) -> Result<Self> {
        Self::spawn_load(
            program,
            &Request::Load {
                path: lease.path.clone(),
                bytes: lease.id().bytes(),
                sha256: lease.id().sha256().to_owned(),
                allow_software: false,
            },
            abort,
            COHERE_HELPER,
        )
    }

    fn spawn_load(
        program: &Path,
        load_request: &Request,
        abort: &CancellationToken,
        helper: Helper,
    ) -> Result<Self> {
        let mut command = Command::new(program);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: the helper is a console program; no console may flash up.
            command.creation_flags(0x0800_0000);
        }
        #[cfg(target_os = "linux")]
        let spawned = linux_spawner::spawn(command);
        #[cfg(not(target_os = "linux"))]
        let spawned = command.spawn();
        let mut child =
            spawned.with_context(|| format!("Could not start {}", program.display()))?;
        #[cfg(windows)]
        end_with_the_app(&child, helper.label);
        #[cfg(unix)]
        lock(&RUNNING_HELPERS).insert(child.id());
        let (stdin, stdout, stderr) =
            match (child.stdin.take(), child.stdout.take(), child.stderr.take()) {
                (Some(stdin), Some(stdout), Some(stderr)) => (stdin, stdout, stderr),
                _ => {
                    end_child(&mut child, helper.label);
                    bail!("The {} started without its pipes", helper.label);
                }
            };
        let mut worker = Self::attach(Some(child), stdin, stdout, stderr, helper, helper.timeouts)?;
        worker.load(load_request, abort)?;
        Ok(worker)
    }

    /// A worker talking to a helper over these streams: its input, its answers and its log.
    fn attach(
        child: Option<Child>,
        stdin: impl Write + Send + 'static,
        stdout: impl Read + Send + 'static,
        stderr: impl Read + Send + 'static,
        helper: Helper,
        timeouts: Timeouts,
    ) -> Result<Self> {
        let (sender, answers) = mpsc::channel();
        let reader = std::thread::Builder::new()
            .name(format!("{}-out", helper.thread_prefix))
            .spawn(move || {
                let mut stdout = BufReader::new(stdout);
                loop {
                    match engine::receive::<Response>(&mut stdout) {
                        Ok(Some(answer)) => {
                            if sender.send(Ok(answer)).is_err() {
                                return;
                            }
                        }
                        Ok(None) => return,
                        Err(error) => {
                            let _ = sender.send(Err(error));
                            return;
                        }
                    }
                }
            });
        // whisper.cpp, transcribe.cpp and ggml write what they are doing to standard error:
        // kept in the log, and the last of it kept here, for when it explains a failure.
        let recent = Arc::new(Mutex::new(VecDeque::with_capacity(RECENT_LINES)));
        let kept = recent.clone();
        let thread_prefix = helper.thread_prefix;
        let log = reader.and_then(|_| {
            std::thread::Builder::new()
                .name(format!("{thread_prefix}-log"))
                .spawn(move || {
                    for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                        tracing::debug!(target: "whisper_vulkan", helper = thread_prefix, "{line}");
                        let mut kept = lock(&kept);
                        if kept.len() == RECENT_LINES {
                            kept.pop_front();
                        }
                        kept.push_back(line);
                    }
                })
        });
        let (outgoing, requests) = mpsc::channel::<Outgoing>();
        let (acknowledge, written) = mpsc::channel();
        let writer = std::thread::Builder::new()
            .name(format!("{thread_prefix}-in"))
            .spawn(move || {
                let mut stdin = stdin;
                // Ends when the worker drops its sender, and the helper's input closes with it.
                for Outgoing {
                    serial,
                    request,
                    samples,
                } in requests
                {
                    let result = stdin.write_all(&request).and_then(|()| match &samples {
                        Some(samples) => engine::write_frame(&mut stdin, samples),
                        None => stdin.flush(),
                    });
                    let failed = result.is_err();
                    if acknowledge.send((serial, result)).is_err() || failed {
                        return;
                    }
                }
            });
        let mut worker = Self {
            child,
            outgoing: Some(outgoing),
            written,
            serial: 0,
            answers,
            recent,
            log: None,
            answered: false,
            closed: false,
            helper,
            timeouts,
            device: String::new(),
            text_context: 0,
        };
        // Returning the error drops the worker, which ends the helper.
        worker.log = Some(log?);
        writer?;
        Ok(worker)
    }

    /// Ask the helper to load a model; `abort` ends the wait, and the helper.
    fn load(&mut self, load: &Request, abort: &CancellationToken) -> Result<()> {
        match self.ask(load, None, self.timeouts.load, Some(abort)) {
            Ok(Response::Loaded {
                device,
                text_context,
            }) => {
                self.device = device;
                self.text_context = text_context;
                Ok(())
            }
            Ok(Response::Failed { message }) => Err(self.answered_failure(message)),
            Ok(other) => bail!(
                "Unexpected answer from the {}: {other:?}",
                self.helper.label
            ),
            Err(error) if abort.is_cancelled() => Err(error),
            Err(error) => Err(self.explained(error)),
        }
    }

    /// Why the helper failed, in the words of the line on its standard error that says so,
    /// when one does: what the app sees of a crash is only an exit code.
    pub fn reason(&mut self) -> String {
        let ended = self.closed
            || self
                .child
                .as_mut()
                .is_some_and(|child| poll_exit(child).is_ok_and(|status| status.is_some()));
        if ended && let Some(log) = self.log.take() {
            // The pipe is closed: its last lines are on their way to the reading thread.
            let deadline = Instant::now() + LAST_WORDS;
            while !log.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        let recent: Vec<String> = lock(&self.recent).iter().cloned().collect();
        let exit = self
            .child
            .as_mut()
            .and_then(|child| poll_exit(child).ok().flatten());
        cause(&recent)
            .map(str::to_owned)
            .or_else(|| {
                exit.and_then(|status| status.code())
                    .and_then(windows_status)
            })
            .unwrap_or_default()
    }

    /// `error`, with the helper's own reason in front of it when it gave one.
    fn explained(&mut self, error: anyhow::Error) -> anyhow::Error {
        let reason = self.reason();
        if reason.is_empty() {
            error
        } else {
            error.context(reason)
        }
    }

    /// The failure a helper still running answered with, with the reason it gave on standard
    /// error in front of it: "Could not load the model" is all whisper.cpp hands back when the
    /// device is out of memory, which ggml only writes there.
    fn answered_failure(&mut self, message: String) -> anyhow::Error {
        std::thread::sleep(LOG_LAG);
        self.explained(anyhow!(message))
    }

    /// Send `request` (and `samples`, for a window) and wait for its answer. The timeout and
    /// `abort` run from the start of the write, not from its end. The helper is stopped when
    /// the wait times out, its answer is unreadable or `abort` fires, so it can never answer
    /// late; stopping it also ends a write it was not reading.
    fn ask(
        &mut self,
        request: &Request,
        samples: Option<&[f32]>,
        timeout: Duration,
        abort: Option<&CancellationToken>,
    ) -> Result<Response> {
        let label = self.helper.label;
        let deadline = Instant::now() + timeout;
        let mut framed = Vec::new();
        engine::send(&mut framed, request)?;
        self.serial += 1;
        let serial = self.serial;
        // What it wrote about a request that it answered explains nothing about this one. What it
        // wrote as it started may explain the first, and what ended it during a preview, whose
        // failure nobody is told of, explains why it takes no window.
        if std::mem::take(&mut self.answered) {
            lock(&self.recent).clear();
        }
        let queued = self.outgoing.as_ref().is_some_and(|outgoing| {
            outgoing
                .send(Outgoing {
                    serial,
                    request: framed,
                    samples: samples.map(engine::samples_to_bytes),
                })
                .is_ok()
        });
        if !queued {
            bail!(
                "The {label} stopped ({}): its input is closed",
                self.status()
            );
        }
        loop {
            if abort.is_some_and(CancellationToken::is_cancelled) {
                self.end();
                bail!("Discarded");
            }
            // A write that failed: the helper has closed its input, so no answer is coming.
            // An acknowledgement from an earlier request is not this one's.
            while let Ok((written, result)) = self.written.try_recv() {
                if let (true, Err(error)) = (written == serial, result) {
                    self.settle();
                    bail!("The {label} stopped ({}): {error}", self.status());
                }
            }
            match self.answers.recv_timeout(POLL) {
                Ok(Ok(answer)) => {
                    self.answered = true;
                    return Ok(answer);
                }
                Ok(Err(error)) => {
                    // The stream is out of step: nothing it says after this can be trusted.
                    self.end();
                    return Err(anyhow::Error::new(error)
                        .context(format!("The {label}'s answer was unreadable")));
                }
                Err(RecvTimeoutError::Timeout) if Instant::now() < deadline => {}
                Err(RecvTimeoutError::Timeout) => {
                    self.end();
                    bail!("The {label} stopped answering");
                }
                Err(RecvTimeoutError::Disconnected) => {
                    self.settle();
                    bail!("The {label} stopped ({})", self.status())
                }
            }
        }
    }

    /// Give a helper whose pipes have closed up to [`LAST_WORDS`] to end, so that its exit code
    /// and the last lines of its standard error can say why. On Windows a dying process closes
    /// its pipes a little before its handle is signalled, and until then it reads as running.
    /// Only waits: a helper that is still running after that is ended by whoever drops it.
    fn settle(&mut self) {
        self.closed = true;
        if let Some(child) = self.child.as_mut() {
            ends_within(child, LAST_WORDS);
        }
    }

    /// `text` as the model's tokens; `None` when the tokenizer refuses it or the helper fails.
    pub fn tokenize(&mut self, text: &str) -> Option<Vec<i32>> {
        let request = Request::Tokenize { text: text.into() };
        match self.ask(&request, None, self.timeouts.tokenize, None) {
            Ok(Response::Tokens { tokens }) => tokens,
            _ => None,
        }
    }

    /// Decode one window: its segments and the language whisper.cpp decoded it in.
    ///
    /// A window the helper answers as failed is asked for once more: the helper is still
    /// running, and a failure that passes (memory the driver could not find at that moment)
    /// should not cost the rest of the session the graphics processor. A second failure of the
    /// same window is an error, as is any failure of the helper itself, which is never retried.
    pub fn decode(
        &mut self,
        decode: &Decode,
        samples: &[f32],
        abort: &CancellationToken,
    ) -> Result<(Vec<RawSegment>, i32)> {
        let message = match self.attempt(decode, samples, abort)? {
            Ok(decoded) => return Ok(decoded),
            Err(message) => message,
        };
        if !self.helper.retry_failed_window {
            return Err(anyhow!(message));
        }
        if abort.is_cancelled() {
            bail!("Discarded");
        }
        tracing::warn!(
            "The {} failed a window; trying it again: {message}",
            self.helper.label
        );
        match self.attempt(decode, samples, abort)? {
            Ok(decoded) => Ok(decoded),
            Err(again) => Err(anyhow!(again).context("The window failed twice")),
        }
    }

    fn attempt(&mut self, decode: &Decode, samples: &[f32], abort: &CancellationToken) -> Attempt {
        let request = Request::Decode(decode.clone());
        match self.ask(&request, Some(samples), self.timeouts.decode, Some(abort)) {
            Ok(Response::Decoded { segments, language }) => Ok(Ok((segments, language))),
            Ok(Response::Failed { message }) => {
                Ok(Err(format!("{:#}", self.answered_failure(message))))
            }
            Ok(other) => {
                // Answers out of step with the requests: the helper cannot be trusted further.
                self.end();
                bail!(
                    "Unexpected answer from the {}: {other:?}",
                    self.helper.label
                )
            }
            Err(error) if abort.is_cancelled() => Err(error),
            Err(error) => Err(self.explained(error)),
        }
    }

    /// Whether the helper can take another request: it was not ended, and its process is still
    /// alive (or it has no OS child, as in unit tests).
    pub fn is_alive(&mut self) -> bool {
        self.outgoing.is_some()
            && self
                .child
                .as_mut()
                .is_none_or(|child| matches!(poll_exit(child), Ok(None)))
    }

    /// Stop the helper now, freeing the graphics processor and the memory it holds. Ending the
    /// process also fails a write to its input that was blocked, which frees the writing thread.
    /// The helper takes no request afterwards, even if it is stuck and has not gone yet.
    pub fn end(&mut self) {
        let ended_before = self.outgoing.take().is_none();
        if let Some(child) = self.child.as_mut()
            && !ended_before
        {
            end_child(child, self.helper.label);
        }
    }

    /// How the helper ended, for the log, once it has.
    fn status(&mut self) -> String {
        match self.child.as_mut().map(poll_exit) {
            Some(Ok(Some(status))) => status.to_string(),
            Some(_) => "still running".into(),
            None => "ended".into(),
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.end();
    }
}

/// Put the helper in a job object that ends it when the app's last handle to the job closes,
/// which Windows does when the app exits however it exits. The helper also ends on its own when
/// its input closes, but not while a driver call it is in has hung, and a helper left behind
/// would hold the graphics processor and its memory. Best effort: without the job, the helper
/// still ends with its input.
#[cfg(windows)]
fn end_with_the_app(child: &Child, label: &str) {
    use std::os::windows::io::AsRawHandle;
    use std::sync::OnceLock;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };

    /// The job's handle, as an address: a raw handle is neither `Send` nor `Sync`. Made once
    /// and never closed, so it lives exactly as long as the app.
    static JOB: OnceLock<Option<usize>> = OnceLock::new();
    let job = JOB.get_or_init(|| {
        // SAFETY: no security attributes and no name: an anonymous job only this process holds.
        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if job.is_null() {
            return None;
        }
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the structure is a few dozen bytes"
        )]
        let size = std::mem::size_of_val(&limits) as u32;
        // SAFETY: `job` was just created and is valid; the pointer and size describe `limits`,
        // which outlives the call.
        let set = unsafe {
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                std::ptr::from_ref(&limits).cast(),
                size,
            )
        };
        (set != 0).then_some(job as usize)
    });
    let Some(job) = *job else {
        tracing::debug!("no job object for the {label}");
        return;
    };
    // SAFETY: the job handle is never closed, and the child's handle is valid while `child`
    // is borrowed.
    let assigned = unsafe { AssignProcessToJobObject(job as _, child.as_raw_handle() as _) };
    if assigned == 0 {
        tracing::debug!("the {label} could not join its job object");
    }
}

/// Process ids of helper children started on Unix and not yet reaped, so exit cleanup can end
/// them if the session did not finish shutting down normally. An id is only signalled, and a
/// child only reaped, under this lock: once reaped, its id may be another program's.
#[cfg(unix)]
static RUNNING_HELPERS: Mutex<std::collections::BTreeSet<u32>> =
    Mutex::new(std::collections::BTreeSet::new());

/// `child.try_wait()`, which reaps a child that has ended; on Unix its id is forgotten under the
/// same lock, so [`end_all_helpers`] never signals it afterwards.
fn poll_exit(child: &mut Child) -> io::Result<Option<ExitStatus>> {
    #[cfg(unix)]
    let mut running = lock(&RUNNING_HELPERS);
    let status = child.try_wait();
    #[cfg(unix)]
    if matches!(status, Ok(Some(_))) {
        running.remove(&child.id());
    }
    status
}

/// Whether `child` ends, and is reaped, before `limit` is over.
fn ends_within(child: &mut Child, limit: Duration) -> bool {
    let deadline = Instant::now() + limit;
    while matches!(poll_exit(child), Ok(None)) {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

/// Kill `child` and reap it, or leave it behind when it does not go. On Unix it then stays
/// tracked, and its id its own, for as long as it is not reaped.
fn end_child(child: &mut Child, label: &str) {
    {
        #[cfg(unix)]
        let _running = lock(&RUNNING_HELPERS);
        let _ = child.kill();
    }
    if !ends_within(child, GONE_WITHIN) {
        tracing::warn!(
            "the {label} was killed and has not gone after {GONE_WITHIN:?}, as when its driver \
             hangs; going on without it"
        );
    }
}

/// Ends every helper process still tracked on Unix; Windows uses its Job Object.
pub fn end_all_helpers() {
    #[cfg(unix)]
    {
        // Held throughout: no helper can be reaped between reading its id and signalling it.
        let mut running = lock(&RUNNING_HELPERS);
        for id in std::mem::take(&mut *running) {
            if let Ok(pid) = libc::pid_t::try_from(id) {
                // SAFETY: `pid` is a child started by this process that has not been reaped yet.
                unsafe { libc::kill(pid, libc::SIGKILL) };
            }
        }
    }
}

/// Starts the helpers on Linux, from one thread that lives as long as the app.
///
/// `PR_SET_PDEATHSIG` ends a helper when the app dies however it dies, a hung driver call
/// included, which closing the helper's input cannot. But the "parent" it watches is the thread
/// that forked: set from Tokio's blocking pool, whose idle threads end after ten seconds, it
/// killed a healthy helper in the middle of a session.
#[cfg(target_os = "linux")]
mod linux_spawner {
    use std::io;
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Command};
    use std::sync::{OnceLock, mpsc};

    type Job = (Command, mpsc::Sender<io::Result<Child>>);

    /// The thread's queue; never closed, so the thread ends only with the process.
    static JOBS: OnceLock<Option<mpsc::Sender<Job>>> = OnceLock::new();

    /// Start `command`, to be killed if the app ends without ending it.
    pub(super) fn spawn(mut command: Command) -> io::Result<Child> {
        let jobs = JOBS.get_or_init(|| {
            let (sender, jobs) = mpsc::channel::<Job>();
            std::thread::Builder::new()
                .name("helper-spawner".into())
                .spawn(move || {
                    for (mut command, answer) in jobs {
                        let _ = answer.send(command.spawn());
                    }
                })
                .inspect_err(|error| tracing::warn!("no helper spawner thread: {error}"))
                .ok()
                .map(|_| sender)
        });
        // Without the thread the helper still ends with its input, or by `end_all_helpers`.
        let Some(jobs) = jobs else {
            return command.spawn();
        };
        // SAFETY: `getpid()` has no preconditions and reads only the calling process id.
        let parent_pid = unsafe { libc::getpid() };
        // SAFETY: runs only async-signal-safe syscalls between fork and exec.
        unsafe {
            command.pre_exec(move || {
                let _ = libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
                // The app died before the signal was asked for.
                if libc::getppid() != parent_pid {
                    libc::_exit(1);
                }
                Ok(())
            });
        }
        let (answer, spawned) = mpsc::channel();
        let gone = || io::Error::other("the helper spawner thread has ended");
        jobs.send((command, answer)).map_err(|_| gone())?;
        spawned.recv().map_err(|_| gone())?
    }
}

/// The line among the helper's last ones on standard error that says why it failed: the most
/// specific kind first, then any line with an error word, then whisper.cpp's own report that
/// loading failed, which says that it did but never why. Cut to [`MAX_REASON`] characters.
/// After whisper.cpp's and ggml's formats, as OpenWhispr reads the same libraries' output.
fn cause(lines: &[String]) -> Option<&str> {
    let found = specific(lines)
        .or_else(|| {
            lines
                .iter()
                .map(String::as_str)
                .find(|line| has_error_word(line) && !is_recovered(line) && !is_load_echo(line))
        })
        .or_else(|| lines.iter().map(String::as_str).find(|line| is_abort(line)))
        .or_else(|| {
            lines
                .iter()
                .map(String::as_str)
                .find(|line| is_load_echo(line))
        })?;
    let found = found.trim();
    Some(match found.char_indices().nth(MAX_REASON) {
        Some((at, _)) => &found[..at],
        None => found,
    })
}

/// Lines whose kind names the cause, most specific first: an exception whisper.cpp caught
/// while loading (`vk::DeviceLostError` creating the device), ggml-vulkan's own check of a
/// Vulkan call before it exits, the Vulkan library's exception text, and this helper's last
/// word before it stopped.
fn specific(lines: &[String]) -> Option<&str> {
    const LOAD_EXCEPTION: &str = "exception during model load: ";
    const HELPERS: [&str; 3] = ["whisper-vulkan: ", "whisper-npu: ", "transcribe-helper: "];
    let find = |test: &dyn Fn(&str) -> Option<usize>| {
        lines
            .iter()
            .find_map(|line| test(line).map(|at| &line[at..]))
    };
    find(&|line| {
        line.find(LOAD_EXCEPTION)
            .map(|at| at + LOAD_EXCEPTION.len())
    })
    .or_else(|| {
        find(&|line| {
            line.find("ggml_vulkan: ")
                .filter(|_| line.contains("error Error"))
        })
    })
    .or_else(|| find(&|line| line.find("vk::").filter(|_| line.contains(": Error"))))
    .or_else(|| {
        find(&|line| {
            line.find("[E:onnxruntime:")
                .and_then(|at| line[at..].find("] ").map(|end| at + end + 2))
                .filter(|&at| !line[at..].trim().is_empty())
        })
    })
    .or_else(|| {
        find(&|line| {
            line.find("<E>")
                .map(|at| at + 3)
                .filter(|&at| !line[at..].trim().is_empty())
        })
    })
    .or_else(|| {
        find(&|line| {
            HELPERS.iter().find_map(|prefix| {
                line.starts_with(prefix)
                    .then_some(prefix.len())
                    .filter(|&at| !line[at..].trim().is_empty())
            })
        })
    })
}

fn has_error_word(line: &str) -> bool {
    line.split(|c: char| !c.is_ascii_alphabetic()).any(|word| {
        [
            "error",
            "failed",
            "failure",
            "exception",
            "abort",
            "aborted",
        ]
        .iter()
        .any(|w| word.eq_ignore_ascii_case(w))
    })
}

/// Warnings the backends log and carry on from, though they carry error words: a buffer in
/// ordinary memory instead of pinned memory, the Vulkan loader skipping one of several drivers.
fn is_recovered(line: &str) -> bool {
    (line.contains("pinned memory") && !line.contains("non-pinned"))
        || line.starts_with("WARNING:")
        || line.contains("[Loader Message]")
        || line.contains("Failed getMemoryHostPointerPropertiesEXT")
        || line.contains("Failed ggml_vk_create_buffer")
}

/// What whisper.cpp prints after any failed load: that it failed, not why.
fn is_load_echo(line: &str) -> bool {
    line.contains("failed to load model") || line.contains("failed to initialize whisper context")
}

/// An assertion or `ggml_abort`: `<source file>:<line>: <message>`, often with no error word.
fn is_abort(line: &str) -> bool {
    let line = line.strip_prefix("WHISPER_ASSERT: ").unwrap_or(line);
    let Some(first) = line.split_whitespace().next() else {
        return false;
    };
    let Some(rest) = first.strip_suffix(':') else {
        return false;
    };
    let Some((file, number)) = rest.rsplit_once(':') else {
        return false;
    };
    !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
        && [".c", ".cpp", ".cu", ".cuh", ".h"]
            .iter()
            .any(|ext| file.ends_with(ext))
}

/// What a Windows exit code says, when it is one of the statuses a helper that cannot even
/// start ends with. The app sees only the number.
fn windows_status(code: i32) -> Option<String> {
    #[expect(
        clippy::cast_sign_loss,
        reason = "an NTSTATUS is an unsigned 32-bit value that Windows hands back as an i32"
    )]
    let status = code as u32;
    let name = match status {
        0xC000_0135 => "a library it needs is missing (STATUS_DLL_NOT_FOUND)",
        0xC000_0139 => "a library it needs is too old (STATUS_ENTRYPOINT_NOT_FOUND)",
        0xC000_007B => "a library it needs is for another processor (STATUS_INVALID_IMAGE_FORMAT)",
        0xC000_0005 => "it crashed (STATUS_ACCESS_VIOLATION)",
        0xC000_001D => "the processor lacks an instruction it uses (STATUS_ILLEGAL_INSTRUCTION)",
        0xC000_0409 => "it stopped itself (STATUS_STACK_BUFFER_OVERRUN)",
        _ => return None,
    };
    Some(format!("{name}, exit code {status:#010x}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(str::to_owned).collect()
    }

    /// #369: the parent-death signal follows the thread that forked, so a helper started from a
    /// thread that then ends (Tokio's idle blocking threads do) must not die with it.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_helper_outlives_the_thread_that_asked_for_it() {
        let mut child = std::thread::spawn(|| {
            let mut command = Command::new("cat");
            command.stdin(Stdio::piped()).stdout(Stdio::null());
            linux_spawner::spawn(command).unwrap()
        })
        .join()
        .unwrap();
        std::thread::sleep(Duration::from_millis(300));
        assert!(
            matches!(poll_exit(&mut child), Ok(None)),
            "killed with its thread"
        );
        end_child(&mut child, "helper");
    }

    /// A helper's id is forgotten as it is reaped, whichever way that happens, so exit cleanup
    /// cannot signal an id the system has given to another program.
    #[cfg(unix)]
    #[test]
    fn a_reaped_helper_is_no_longer_tracked() {
        let start = |program: &str| {
            let child = Command::new(program)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()
                .unwrap();
            lock(&RUNNING_HELPERS).insert(child.id());
            child
        };
        let mut ended = start("true");
        while matches!(poll_exit(&mut ended), Ok(None)) {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(!lock(&RUNNING_HELPERS).contains(&ended.id()));

        // One that does not end, as when its driver holds it, is waited for only so long, and
        // stays tracked.
        let mut running = start("cat");
        assert!(!ends_within(&mut running, Duration::from_millis(50)));
        assert!(lock(&RUNNING_HELPERS).contains(&running.id()));
        end_child(&mut running, "helper");
        assert!(!lock(&RUNNING_HELPERS).contains(&running.id()));
    }

    #[test]
    fn the_most_specific_line_explains_the_failure() {
        let log = lines(concat!(
            "whisper_init_from_file_with_params_no_state: loading model\n",
            "ggml_vulkan: Found 1 Vulkan devices:\n",
            "WARNING: failed to allocate pinned memory, falling back\n",
            "ggml_vulkan: error ErrorDeviceLost at ggml-vulkan.cpp:2209\n",
            "whisper_init_with_params_no_state: failed to load model\n",
        ));
        assert_eq!(
            cause(&log),
            Some("ggml_vulkan: error ErrorDeviceLost at ggml-vulkan.cpp:2209")
        );
        let log = lines(concat!(
            "whisper_init_with_params_no_state: exception during model load: ",
            "vk::Device::createBuffer: ErrorOutOfDeviceMemory\n",
            "whisper_init_with_params_no_state: failed to load model\n",
        ));
        assert_eq!(
            cause(&log),
            Some("vk::Device::createBuffer: ErrorOutOfDeviceMemory")
        );
        let ort_log = lines(concat!(
            "2026-12-27 19:53:28.901 [E:onnxruntime:, qnn_execution_provider.cc:120] ",
            "Failed to initialize QNN HTP backend\n",
            "whisper-npu: Could not load NPU encoder\n",
        ));
        assert_eq!(
            cause(&ort_log),
            Some("Failed to initialize QNN HTP backend")
        );
        let npu_log = lines("whisper-npu: No usable graphics processor (QNN devices found: [])\n");
        assert_eq!(
            cause(&npu_log),
            Some("No usable graphics processor (QNN devices found: [])")
        );
        assert_eq!(
            cause(&lines(
                "terminate called after throwing\n  what():  vk::Queue::submit: ErrorDeviceLost"
            )),
            Some("vk::Queue::submit: ErrorDeviceLost")
        );
    }

    #[test]
    fn warnings_the_backend_recovers_from_never_explain_it() {
        let log = lines(concat!(
            "ggml_vulkan: Failed ggml_vk_create_buffer, retrying in host memory\n",
            "[Loader Message] loader skipped a driver: error code -9\n",
            "/src/ggml-vulkan.cpp:8412: Requested preallocation size is too large\n",
        ));
        assert_eq!(
            cause(&log),
            Some("/src/ggml-vulkan.cpp:8412: Requested preallocation size is too large")
        );
        assert_eq!(cause(&lines("all is well\nloaded")), None);
        // Loading failed, and nothing else says why: that much is still worth saying.
        assert_eq!(
            cause(&lines(
                "whisper_init_with_params_no_state: failed to load model"
            )),
            Some("whisper_init_with_params_no_state: failed to load model")
        );
        // The helper's own last word, when it had one.
        assert_eq!(
            cause(&lines("whisper-vulkan: a window without samples")),
            Some("a window without samples")
        );
        assert_eq!(
            cause(&lines("transcribe-helper: a window without samples")),
            Some("a window without samples")
        );
    }

    #[test]
    fn a_long_reason_is_cut_on_a_character() {
        let long = format!("ggml_vulkan: error ErrorUnknown {}", "é".repeat(400));
        let log = vec![long];
        assert_eq!(cause(&log).unwrap().chars().count(), MAX_REASON);
    }

    #[test]
    fn a_helper_that_could_not_start_is_explained_by_its_exit_code() {
        #[expect(clippy::cast_possible_wrap, reason = "how Windows reports the status")]
        let missing = 0xC000_0135_u32 as i32;
        assert_eq!(
            windows_status(missing).as_deref(),
            Some("a library it needs is missing (STATUS_DLL_NOT_FOUND), exit code 0xc0000135")
        );
        assert_eq!(windows_status(1), None);
    }

    /// What the tests' helper does with each request it reads, in order.
    enum Reply {
        Answer(Response),
        /// The same, after writing a line on standard error.
        Log(&'static str, Response),
        /// A frame that is not a message.
        Garbage,
        /// Read on and never answer, as a helper stuck in a driver call.
        Silence,
        /// End, as a helper that crashed while working on the request.
        Die,
        /// The same, after writing a line on standard error.
        DieSaying(&'static str),
    }

    /// A worker whose helper is a thread over in-memory pipes, following `script`, and a count
    /// of the requests that helper read. Past the end of the script it ends.
    fn scripted(script: Vec<Reply>, timeouts: Timeouts) -> (Worker, Arc<Mutex<usize>>) {
        scripted_as(script, VULKAN_HELPER, timeouts)
    }

    fn scripted_as(
        script: Vec<Reply>,
        helper: Helper,
        timeouts: Timeouts,
    ) -> (Worker, Arc<Mutex<usize>>) {
        let (mut requests, app_out) = io::pipe().unwrap();
        let (app_in, mut answers) = io::pipe().unwrap();
        let (log_in, log_out) = io::pipe().unwrap();
        let asked = Arc::new(Mutex::new(0));
        let counted = asked.clone();
        std::thread::spawn(move || {
            let mut log = log_out;
            for reply in script {
                let Ok(Some(request)) = engine::receive::<Request>(&mut requests) else {
                    return;
                };
                if matches!(request, Request::Decode(_))
                    && !matches!(engine::read_frame(&mut requests), Ok(Some(_)))
                {
                    return;
                }
                *counted.lock().unwrap() += 1;
                match reply {
                    Reply::Answer(response) => engine::send(&mut answers, &response).unwrap(),
                    Reply::Log(line, response) => {
                        writeln!(log, "{line}").unwrap();
                        engine::send(&mut answers, &response).unwrap();
                    }
                    Reply::Garbage => engine::write_frame(&mut answers, b"{not json").unwrap(),
                    Reply::Silence => {
                        while let Ok(Some(_)) = engine::read_frame(&mut requests) {}
                        return;
                    }
                    Reply::Die => return,
                    Reply::DieSaying(line) => {
                        writeln!(log, "{line}").unwrap();
                        return;
                    }
                }
            }
        });
        let worker = Worker::attach(None, app_out, app_in, log_in, helper, timeouts).unwrap();
        (worker, asked)
    }

    const QUICK: Timeouts = Timeouts {
        load: Duration::from_secs(30),
        decode: Duration::from_millis(300),
        tokenize: Duration::from_millis(300),
    };

    fn decoded(text: &str) -> Response {
        Response::Decoded {
            segments: vec![RawSegment {
                text: text.into(),
                start_cs: 0,
                end_cs: 100,
                no_speech: 0.0,
                mean_logprob: -0.1,
            }],
            language: 2,
        }
    }

    fn failed() -> Response {
        Response::Failed {
            message: "Whisper failed: -6".into(),
        }
    }

    fn window(worker: &mut Worker) -> Result<(Vec<RawSegment>, i32)> {
        worker.decode(
            &Decode::default(),
            &[0.0; 16_000],
            &CancellationToken::new(),
        )
    }

    #[test]
    fn a_window_decodes_through_the_helper() {
        let (mut worker, asked) = scripted(vec![Reply::Answer(decoded("hello"))], QUICK);
        let (segments, language) = window(&mut worker).unwrap();
        assert_eq!((segments[0].text.as_str(), language), ("hello", 2));
        assert_eq!(*asked.lock().unwrap(), 1);
    }

    /// B7: a window the helper answers as failed is tried once more on the helper, which is
    /// still running; the session keeps the graphics processor when that succeeds.
    #[test]
    fn a_failed_window_is_tried_again_on_the_helper() {
        let (mut worker, asked) = scripted(
            vec![Reply::Answer(failed()), Reply::Answer(decoded("again"))],
            QUICK,
        );
        let (segments, _) = window(&mut worker).unwrap();
        assert_eq!(segments[0].text, "again");
        assert_eq!(*asked.lock().unwrap(), 2);
        // And the helper still takes the next window.
        let (mut worker, _) = scripted(
            vec![
                Reply::Answer(failed()),
                Reply::Answer(decoded("again")),
                Reply::Answer(decoded("next")),
            ],
            QUICK,
        );
        window(&mut worker).unwrap();
        assert_eq!(window(&mut worker).unwrap().0[0].text, "next");
    }

    #[test]
    fn a_window_that_fails_twice_is_an_error() {
        let (mut worker, asked) = scripted(
            vec![Reply::Answer(failed()), Reply::Answer(failed())],
            QUICK,
        );
        let error = format!("{:#}", window(&mut worker).unwrap_err());
        assert!(error.contains("failed twice"), "{error}");
        assert!(error.contains("Whisper failed: -6"), "{error}");
        assert_eq!(*asked.lock().unwrap(), 2);
    }

    /// A failure the helper answers says nothing but whisper.cpp's code: the reason is what
    /// ggml wrote on standard error meanwhile.
    #[test]
    fn a_failure_the_helper_answers_carries_its_reason() {
        const FULL: &str = "ggml_vulkan: Device memory allocation of size 574000000 failed.";
        let (mut worker, _) = scripted(
            vec![Reply::Log(
                FULL,
                Response::Failed {
                    message: "Could not load the model".into(),
                },
            )],
            QUICK,
        );
        let error = worker
            .load(&load_request(), &CancellationToken::new())
            .unwrap_err();
        assert_eq!(
            format!("{error:#}"),
            format!("{FULL}: Could not load the model")
        );

        let (mut worker, _) = scripted(
            vec![Reply::Answer(failed()), Reply::Log(FULL, failed())],
            QUICK,
        );
        let error = format!("{:#}", window(&mut worker).unwrap_err());
        assert!(error.contains(FULL), "{error}");
        assert!(error.contains("Whisper failed: -6"), "{error}");
    }

    /// A line about an earlier window, which the helper got over, is not why a later one failed.
    #[test]
    fn a_line_about_an_earlier_request_explains_no_later_failure() {
        let (mut worker, _) = scripted(
            vec![
                Reply::Log("ggml_vulkan: an earlier error", decoded("first")),
                Reply::Answer(failed()),
                Reply::Answer(failed()),
            ],
            QUICK,
        );
        window(&mut worker).unwrap();
        // Until the line has been read, or it would be too late to be the wrong answer.
        let said = Instant::now() + Duration::from_secs(10);
        while lock(&worker.recent).is_empty() && Instant::now() < said {
            std::thread::sleep(Duration::from_millis(5));
        }
        let error = format!("{:#}", window(&mut worker).unwrap_err());
        assert!(error.contains("failed twice"), "{error}");
        assert!(!error.contains("earlier"), "{error}");
    }

    /// It may end during a preview, whose failure is only logged: the window that comes next is
    /// the one that says why, and moves to the processor.
    #[test]
    fn what_a_helper_said_as_it_ended_explains_the_next_failure_too() {
        const LOST: &str = "ggml_vulkan: vk::Queue::submit: ErrorDeviceLost";
        let (mut worker, _) = scripted(
            vec![
                Reply::Log("ggml_vulkan: an earlier error", decoded("first")),
                Reply::DieSaying(LOST),
            ],
            QUICK,
        );
        window(&mut worker).unwrap();
        for _ in ["a preview", "the window after it"] {
            let error = format!("{:#}", window(&mut worker).unwrap_err());
            assert!(error.contains("ErrorDeviceLost"), "{error}");
        }
    }

    /// The helper itself failing is never retried: the caller moves to the processor at once.
    #[test]
    fn a_helper_that_dies_mid_window_is_an_error_without_a_retry() {
        let (mut worker, asked) = scripted(vec![Reply::Die, Reply::Answer(decoded("x"))], QUICK);
        let error = format!("{:#}", window(&mut worker).unwrap_err());
        assert!(error.contains("helper stopped"), "{error}");
        assert_eq!(*asked.lock().unwrap(), 1);
    }

    #[test]
    fn a_helper_that_stops_answering_times_out() {
        let (mut worker, asked) = scripted(vec![Reply::Silence], QUICK);
        let started = Instant::now();
        let error = format!("{:#}", window(&mut worker).unwrap_err());
        assert!(error.contains("stopped answering"), "{error}");
        assert!(started.elapsed() < Duration::from_secs(5));
        assert_eq!(*asked.lock().unwrap(), 1);
    }

    /// The longest window the pipeline sends: 28 seconds at 16 kHz, 1.8 MB of samples, far
    /// more than a pipe holds.
    fn longest_window() -> Vec<f32> {
        vec![0.0; 28 * 16_000]
    }

    /// A worker whose helper holds its pipes open for `held` and never reads a byte, as a
    /// helper stuck in a driver call before its first read.
    fn deaf(held: Duration) -> Worker {
        let (requests, app_out) = io::pipe().unwrap();
        let (app_in, answers) = io::pipe().unwrap();
        let (log_in, log_out) = io::pipe().unwrap();
        std::thread::spawn(move || {
            let _ends = (requests, answers, log_out);
            std::thread::sleep(held);
        });
        Worker::attach(None, app_out, app_in, log_in, VULKAN_HELPER, QUICK).unwrap()
    }

    /// The decode timeout covers the write of the window, not only the wait after it: a helper
    /// that never reads its input cannot block the inference lock, and Stop or Discard, in a
    /// pipe write.
    #[test]
    fn a_helper_that_never_reads_its_input_times_out_during_the_write() {
        let mut worker = deaf(Duration::from_secs(5));
        let started = Instant::now();
        let error = worker
            .decode(
                &Decode::default(),
                &longest_window(),
                &CancellationToken::new(),
            )
            .unwrap_err();
        assert!(
            format!("{error:#}").contains("stopped answering"),
            "{error:#}"
        );
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    /// A helper stuck in its driver outlives the kill, as this one does, a thread that nothing
    /// ends. It gets no more work: a parked model must not be taken up again with it, nor a
    /// window wait out its time limit for it.
    #[test]
    fn an_ended_helper_gets_no_more_work_even_while_it_is_still_there() {
        let patient = Timeouts {
            decode: Duration::from_secs(10),
            ..QUICK
        };
        let (mut worker, _) = scripted(vec![Reply::Silence], patient);
        assert!(worker.is_alive());
        worker.end();
        assert!(!worker.is_alive());
        let asked = Instant::now();
        let error = window(&mut worker).unwrap_err().to_string();
        assert!(error.contains("helper stopped"), "{error}");
        assert!(asked.elapsed() < patient.decode);
    }

    /// Discard ends a window whose write is blocked, as it ends one whose answer is late.
    #[test]
    fn discarding_ends_a_window_blocked_in_its_write() {
        let mut worker = deaf(Duration::from_secs(5));
        let abort = CancellationToken::new();
        let cancel = abort.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            cancel.cancel();
        });
        let slow = Timeouts {
            decode: Duration::from_secs(30),
            ..QUICK
        };
        worker.timeouts = slow;
        let started = Instant::now();
        let error = worker
            .decode(&Decode::default(), &longest_window(), &abort)
            .unwrap_err();
        assert_eq!(error.to_string(), "Discarded");
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    /// With a real process, the helper is ended on the timeout, which also fails the write
    /// that was blocked on its input.
    #[cfg(unix)]
    #[test]
    fn a_helper_process_that_never_reads_is_ended_when_the_write_times_out() {
        let mut child = Command::new("sleep")
            .arg("30")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let (stdin, stdout, stderr) = (
            child.stdin.take().unwrap(),
            child.stdout.take().unwrap(),
            child.stderr.take().unwrap(),
        );
        let mut worker =
            Worker::attach(Some(child), stdin, stdout, stderr, VULKAN_HELPER, QUICK).unwrap();
        let started = Instant::now();
        let error = worker
            .decode(
                &Decode::default(),
                &longest_window(),
                &CancellationToken::new(),
            )
            .unwrap_err();
        assert!(
            format!("{error:#}").contains("stopped answering"),
            "{error:#}"
        );
        assert!(started.elapsed() < Duration::from_secs(5));
        assert_ne!(worker.status(), "still running", "the helper was ended");
        // The writing thread was freed with it: the next request finds the input closed.
        let again = format!("{:#}", window(&mut worker).unwrap_err());
        assert!(again.contains("helper stopped"), "{again}");
    }

    /// A helper whose answers stop before it has ended, as a dying process's pipes close on
    /// Windows a little before its handle is signalled: the failure waits for it to end, and
    /// says both how it ended and the last thing it wrote on standard error.
    #[cfg(any(windows, unix))]
    #[test]
    fn a_helper_that_dies_is_reported_with_its_exit_code_and_last_words() {
        // It ends just after the request reaches it (Windows) or a moment after its last line
        // (elsewhere): either way after its answers have stopped.
        #[cfg(windows)]
        let mut command = {
            use std::os::windows::process::CommandExt;
            let mut command = Command::new("cmd");
            command.arg("/C").raw_arg(
                "echo whisper-vulkan: no device memory left 1>&2 & set /p request= & exit 42",
            );
            command
        };
        #[cfg(unix)]
        let mut command = {
            let mut command = Command::new("sh");
            command.args([
                "-c",
                "echo 'whisper-vulkan: no device memory left' >&2; sleep 0.1; exit 42",
            ]);
            command
        };
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let (stdin, stderr) = (child.stdin.take().unwrap(), child.stderr.take().unwrap());
        // Its answers come through a pipe the test holds, closed while the helper still runs.
        let (answers, closed) = io::pipe().unwrap();
        let mut worker =
            Worker::attach(Some(child), stdin, answers, stderr, VULKAN_HELPER, QUICK).unwrap();
        let said = Instant::now() + Duration::from_secs(10);
        while lock(&worker.recent).is_empty() && Instant::now() < said {
            std::thread::sleep(Duration::from_millis(10));
        }
        drop(closed);
        let error = format!(
            "{:#}",
            worker
                .load(&load_request(), &CancellationToken::new())
                .unwrap_err()
        );
        assert!(error.contains("no device memory left"), "{error}");
        assert!(error.contains("exit") && error.contains(": 42"), "{error}");
    }

    #[test]
    fn an_unreadable_answer_is_an_error_without_a_retry() {
        let (mut worker, asked) =
            scripted(vec![Reply::Garbage, Reply::Answer(decoded("x"))], QUICK);
        let error = format!("{:#}", window(&mut worker).unwrap_err());
        assert!(error.contains("unreadable"), "{error}");
        assert_eq!(*asked.lock().unwrap(), 1);
        // Nothing more is read from a stream out of step.
        assert!(window(&mut worker).is_err());
    }

    #[test]
    fn a_tokenizer_that_fails_leaves_the_prompt_empty() {
        let (mut worker, _) = scripted(vec![Reply::Silence], QUICK);
        assert_eq!(worker.tokenize("IWAC"), None);
    }

    fn load_request() -> Request {
        Request::Load {
            path: PathBuf::from("model.bin"),
            bytes: 1,
            sha256: "00".into(),
            allow_software: false,
        }
    }

    #[test]
    fn a_load_reports_the_device_or_the_helpers_refusal() {
        let (mut worker, _) = scripted(
            vec![Reply::Answer(Response::Loaded {
                device: "Radeon".into(),
                text_context: 448,
            })],
            QUICK,
        );
        worker
            .load(&load_request(), &CancellationToken::new())
            .unwrap();
        assert_eq!(
            (worker.device.as_str(), worker.text_context),
            ("Radeon", 448)
        );
        let (mut worker, _) = scripted(
            vec![Reply::Answer(Response::Failed {
                message: "No usable graphics processor".into(),
            })],
            QUICK,
        );
        let error = worker
            .load(&load_request(), &CancellationToken::new())
            .unwrap_err();
        assert_eq!(error.to_string(), "No usable graphics processor");
    }

    /// B10: the session's discard token ends a load stuck in the driver long before its
    /// timeout, rather than holding the session's start for two minutes.
    #[test]
    fn discarding_ends_a_load_that_hangs() {
        let (mut worker, _) = scripted(vec![Reply::Silence], QUICK);
        let abort = CancellationToken::new();
        let cancel = abort.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            cancel.cancel();
        });
        let started = Instant::now();
        let error = worker.load(&load_request(), &abort).unwrap_err();
        assert_eq!(error.to_string(), "Discarded");
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    /// #343: the Cohere helper skips the in-process retry (because `decode_cohere` already
    /// performs one restart-and-retry) and names itself rather than the graphics processor helper.
    #[test]
    fn cohere_helper_does_not_retry_failed_window_and_uses_its_own_wording() {
        let (mut worker, asked) = scripted_as(
            vec![
                Reply::Answer(Response::Failed {
                    message: "Cohere failed: decode error".into(),
                }),
                Reply::Answer(decoded("unused")),
            ],
            COHERE_HELPER,
            QUICK,
        );
        let error = format!("{:#}", window(&mut worker).unwrap_err());
        assert_eq!(error, "Cohere failed: decode error");
        assert_eq!(*asked.lock().unwrap(), 1);

        let (mut worker, _) = scripted_as(vec![Reply::Die], COHERE_HELPER, QUICK);
        let error = format!("{:#}", window(&mut worker).unwrap_err());
        assert!(error.contains("The Cohere helper stopped"), "{error}");
        assert!(!error.contains("graphics processor"), "{error}");
    }
}
