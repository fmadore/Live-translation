//! Where a session's windows are decoded: the model in this process (on the processor, or on a
//! Mac's graphics processor through Metal) or in the Vulkan helper, and the fallback from the
//! helper to the processor.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};
use helper_common::protocol::NO_USABLE_DEVICE;
use helper_common::threads::Threads;
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tokio_util::sync::CancellationToken;
use whisper_rs::{WhisperContext, WhisperContextParameters, WhisperState};

use super::engine::{self, RawSegment};
use super::models::{self, ModelId, ModelLease, ModelManager, Stamp};
use super::{cpu, helper, vad};
use crate::sync::{lock, try_lock};

/// How long an unused local model stays loaded between sessions before freeing its memory.
pub const IDLE_UNLOAD: Duration = Duration::from_secs(180);
const SWEEP_INTERVAL: Duration = Duration::from_secs(30);

pub struct LoadedModel {
    id: ModelId,
    /// Whether this model was loaded with GPU acceleration (`Metal` or `whisper-vulkan`).
    graphics: bool,
    /// The graphics processor was asked for, and the helper found none here it can use.
    no_gpu: bool,
    /// File length + mtime at load time, so an edited or replaced model file misses the cache.
    stamp: Stamp,
    /// Where windows are decoded, one at a time across sources. With Both sources, two
    /// concurrent passes would each start a full set of ggml workers, which spin while they
    /// wait and leave capture and the interface fighting for what is left; taking turns
    /// finishes both sooner. The graphics processor helper takes one window at a time anyway.
    inference: Mutex<Backend>,
    /// How many windows are waiting for `inference`: a preview gives way to them.
    waiting: AtomicUsize,
    pub(super) vad: Option<vad::Vad>,
    /// Held while a session is active so Settings cannot remove or re-download the file;
    /// released while parked in [`ModelCache`] between sessions.
    lease: Mutex<Option<ModelLease>>,
    /// Where `inference` decodes, kept apart from it so that saying so never waits for a
    /// window: a second source starts on the model while the first is decoding with it.
    engine: Mutex<Engine>,
    /// Set when the model moves to the processor mid-session, until the sources have said so.
    pub(super) engine_changed: AtomicBool,
}

/// Where a session's windows are decoded, reported on `whisper-engine` as each source starts
/// and again if the graphics processor or NPU fails, so the operator can see it rather than find
/// it in a log the installed app does not write.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Engine {
    /// `cpu`, `metal`, `vulkan` or `npu`.
    pub backend: &'static str,
    /// The graphics processor or NPU, as its driver names it: with `vulkan` and `npu`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// Why the graphics processor or NPU the operator left switched on is not in use: technical
    /// text from the driver or the helper, shown as it is under the interface's own sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_failure: Option<String>,
}

/// The longest failure shown: the cause comes first, and what follows it is detail.
const MAX_FAILURE_CHARS: usize = 300;

fn failure_text(error: &anyhow::Error) -> String {
    format!("{error:#}")
        .chars()
        .take(MAX_FAILURE_CHARS)
        .collect()
}

enum Backend {
    /// whisper.cpp in this process: on the processor, or on a Mac's graphics processor (Metal).
    InProcess {
        context: WhisperContext,
        /// The memory whisper.cpp works in, 230 to 410 MB with the app's models. One serves every
        /// source: they take turns, and each window starts afresh, with its own language, prompt
        /// and discard token (`engine::params` keeps out the text before it), so nothing that was
        /// said on one source reaches another. Made for the first window, given back between
        /// sessions.
        state: Option<WhisperState>,
        /// How many threads a window is decoded with. `None` with Metal: the graphics processor
        /// does the work that they would share.
        threads: Option<Threads>,
        device: &'static str,
    },
    /// A hardware-accelerator helper (`whisper-vulkan` on a graphics processor, or `whisper-npu`
    /// on a Qualcomm Hexagon NPU).
    Helper {
        worker: Box<helper::Worker>,
        /// `"vulkan"` or `"npu"`.
        kind: &'static str,
    },
    /// The Cohere helper, on the processor: a Cohere model's only engine, so it has no fallback.
    /// `program` is kept to start it again, once for each window it fails on.
    Cohere {
        worker: Box<helper::Worker>,
        program: PathBuf,
    },
    /// A test's answers, in place of a model.
    #[cfg(test)]
    Scripted(Script),
}

/// What a test's model makes of a window, or of the beginning of one.
#[cfg(test)]
pub(super) type Script = Box<dyn FnMut(&engine::Decode, &[f32]) -> Option<Decoded> + Send>;

impl Backend {
    /// Decodes nothing.
    #[cfg(test)]
    fn dummy() -> Self {
        Self::Scripted(Box::new(|_, _| None))
    }

    /// What `whisper-engine` says of this backend.
    fn engine(&self, gpu_failure: Option<String>) -> Engine {
        let (backend, device) = match self {
            Self::InProcess { device, .. } => (*device, None),
            Self::Helper { worker, kind } => (*kind, Some(worker.device.clone())),
            Self::Cohere { .. } => ("cpu", None),
            #[cfg(test)]
            Self::Scripted(_) => ("cpu", None),
        };
        Engine {
            backend,
            device,
            gpu_failure,
        }
    }
}

/// Keeps the last loaded Whisper/Cohere model warm for [`IDLE_UNLOAD`] between sessions so
/// Stop then Start (or a subsequent fallback) is immediate, then drops it when idle or on exit.
#[derive(Clone, Default)]
pub struct ModelCache(Arc<ModelCacheInner>);

#[derive(Default)]
struct ModelCacheInner {
    slot: Mutex<Option<CachedModel>>,
    sweeper_started: Mutex<bool>,
}

struct CachedModel {
    model: Arc<LoadedModel>,
    parked_at: Instant,
}

impl ModelCache {
    /// Returns a warm matching model if one is parked and still healthy; otherwise drops any
    /// older non-matching cached model so its memory is freed before loading the next one.
    pub fn take_matching(
        &self,
        id: ModelId,
        graphics: bool,
        stamp: Stamp,
    ) -> Option<Arc<LoadedModel>> {
        let cached = self.take()?;
        // A non-matching or degraded model is dropped here, before the next load.
        cached
            .model
            .can_reuse(id, graphics, stamp)
            .then_some(cached.model)
    }

    /// Parks `model` for reuse up to [`IDLE_UNLOAD`], releasing its file lease so Settings
    /// does not report it as in use while idle. Models whose GPU helper failed are not kept, so
    /// the next start tries it again; one on a computer with no graphics processor to use is.
    ///
    /// The lease goes only once the model is in the slot: `ModelManager` evicts after it has
    /// found no lease, so a file is never removed or replaced under a model about to be parked.
    /// May end a helper process, so not for an async worker.
    pub fn park(&self, model: Arc<LoadedModel>) {
        if !model.is_healthy_for_cache() {
            return;
        }
        model.release_state();
        let displaced = {
            let mut slot = lock(&self.0.slot);
            let displaced = slot.take();
            let parked = slot.insert(CachedModel {
                model,
                parked_at: Instant::now(),
            });
            parked.model.release_lease();
            displaced
        };
        drop(displaced);
        self.ensure_sweeper();
    }

    /// Drops any cached copy of `id`, before its file is removed or replaced; the caller is
    /// `ModelManager`, once no new copy can be parked. Not for an async worker, as [`Self::park`].
    pub fn evict(&self, id: ModelId) {
        self.drop_if(|cached| cached.model.id == id);
    }

    /// Unconditionally drops any parked model (on application exit, before Metal teardown).
    pub fn clear(&self) {
        self.drop_if(|_| true);
    }

    fn sweep_at(&self, now: Instant) {
        if self.drop_if(|c| now.saturating_duration_since(c.parked_at) >= IDLE_UNLOAD) {
            tracing::info!("released idle local transcription model");
        }
    }

    fn take(&self) -> Option<CachedModel> {
        lock(&self.0.slot).take()
    }

    /// Drop the parked model when `test` says so; whether it was. Dropped outside the lock:
    /// ending a helper, or Metal's teardown, can take a while.
    fn drop_if(&self, test: impl FnOnce(&CachedModel) -> bool) -> bool {
        let dropped = {
            let mut slot = lock(&self.0.slot);
            if slot.as_ref().is_some_and(test) {
                slot.take()
            } else {
                None
            }
        };
        dropped.is_some()
    }

    fn ensure_sweeper(&self) {
        let mut started = lock(&self.0.sweeper_started);
        if *started || tokio::runtime::Handle::try_current().is_err() {
            return;
        }
        *started = true;
        let weak = Arc::downgrade(&self.0);
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(SWEEP_INTERVAL).await;
                let Some(inner) = weak.upgrade() else {
                    return;
                };
                let sweep = move || ModelCache(inner).sweep_at(Instant::now());
                let _ = tokio::task::spawn_blocking(sweep).await;
            }
        });
    }
}

/// Where a session asks for its model to run.
pub(super) struct Placement<'a> {
    /// Metal, in this process (macOS).
    pub(super) metal: bool,
    /// The Hexagon NPU helper to try first (Windows ARM64 when NPU model files are installed).
    pub(super) npu_helper: Option<&'a Path>,
    /// The Vulkan helper to try (Windows and Linux).
    pub(super) helper: Option<&'a Path>,
    /// Let the helper choose a software renderer: the tests' only graphics processor.
    pub(super) allow_software: bool,
    /// The session's discard token: ends a load that hangs in the helper, rather than holding
    /// the session's start (and its lifecycle lock) for the helper's whole timeout.
    pub(super) abort: &'a CancellationToken,
}

/// Load `id` for a session. `graphics` is the operator's choice to use the graphics processor or
/// Hexagon NPU where there is one; `abort`, the session's discard token, ends a load stuck in the
/// helper.
pub fn load(
    app: &AppHandle,
    id: ModelId,
    graphics: bool,
    abort: &CancellationToken,
) -> Result<Arc<LoadedModel>> {
    let lease = app
        .state::<ModelManager>()
        .lease(&models::directory(app)?, id)?;
    let npu_helper = if !id.is_cohere() && graphics && lease.npu_dir().is_some() {
        helper::npu_helper_path()
    } else {
        None
    };
    let helper = if id.is_cohere() {
        None
    } else {
        graphics.then(helper::helper_path).flatten()
    };
    let metal = !id.is_cohere() && graphics && cfg!(target_os = "macos");
    let effective_graphics = metal || npu_helper.is_some() || helper.is_some();
    let stamp = lease.stamp()?;
    if let Some(cache) = app.try_state::<ModelCache>()
        && let Some(cached) = cache.take_matching(id, effective_graphics, stamp)
    {
        cached.attach_lease(lease);
        tracing::info!(device = %cached.device(), "reusing cached local transcription model");
        return Ok(cached);
    }
    if id.is_cohere() {
        let program = helper::cohere_helper_path()
            .context("The Cohere helper (transcribe-helper) is not installed beside the app")?;
        return load_cohere(lease, vad_path(app).as_deref(), &program, abort);
    }
    load_lease(
        lease,
        vad_path(app).as_deref(),
        &Placement {
            metal,
            npu_helper: npu_helper.as_deref(),
            helper: helper.as_deref(),
            allow_software: false,
            abort,
        },
    )
}

/// The bundled speech-detection model, where the installer put it.
fn vad_path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .resolve(vad::RESOURCE, tauri::path::BaseDirectory::Resource)
        .ok()
}

pub(super) fn load_lease(
    lease: ModelLease,
    vad: Option<&Path>,
    placement: &Placement<'_>,
) -> Result<Arc<LoadedModel>> {
    // First native call of a session: refuse here, not with an illegal instruction inside it.
    // Speech detection and the fallback run on this processor even when the helper decodes.
    cpu::ensure_supported()?;
    let mut gpu_failure = None;
    let mut no_gpu = false;
    let mut accelerated: Option<(&'static str, helper::Worker)> = None;

    // On Windows ARM64 with NPU model files installed, try the Hexagon NPU helper first.
    let mut npu_failed_hard = false;
    if let Some(program) = placement.npu_helper
        && let Some(spec) = lease.id().npu()
        && let Some(npu_dir) = lease.npu_dir()
    {
        match helper::Worker::start_npu(
            program,
            &npu_dir,
            spec.unpacked_bytes,
            spec.manifest_sha256,
            placement.allow_software,
            placement.abort,
        ) {
            Ok(worker) => {
                accelerated = Some(("npu", worker));
            }
            Err(error) => {
                tracing::info!("Whisper NPU helper not used: {error:#}");
                gpu_failure = Some(failure_text(&error));
                no_gpu = says_no_gpu(&error);
                // If an NPU was present and failed, keep its error instead of letting Vulkan
                // overwrite it with an Adreno rejection.
                npu_failed_hard = !no_gpu;
            }
        }
    }

    if accelerated.is_none()
        && !npu_failed_hard
        && !placement.abort.is_cancelled()
        && let Some(program) = placement.helper
    {
        // The helper checks the file against the pinned digest before it loads it: once it
        // has, a fallback to the processor later in the session need not hash it again.
        let before = lease.stamp().ok();
        match helper::Worker::start(program, &lease, placement.allow_software, placement.abort) {
            Ok(worker) => {
                if let Some(before) = before {
                    lease.verified(before);
                }
                gpu_failure = None;
                no_gpu = false;
                accelerated = Some(("vulkan", worker));
            }
            Err(error) => {
                tracing::info!("Whisper stays on the processor: {error:#}");
                gpu_failure = Some(failure_text(&error));
                no_gpu = says_no_gpu(&error);
            }
        }
    }
    ensure!(
        !placement.abort.is_cancelled(),
        "Model loading was cancelled"
    );
    let backend = match accelerated {
        Some((kind, worker)) => Backend::Helper {
            worker: Box::new(worker),
            kind,
        },
        None => in_process(&lease, placement.metal)?,
    };
    let stamp = lease.stamp()?;
    let id = lease.id();
    let model = LoadedModel {
        id,
        graphics: placement.metal || placement.npu_helper.is_some() || placement.helper.is_some(),
        no_gpu,
        stamp,
        engine: Mutex::new(backend.engine(gpu_failure)),
        inference: Mutex::new(backend),
        waiting: AtomicUsize::new(0),
        vad: vad.and_then(vad::Vad::load),
        lease: Mutex::new(Some(lease)),
        engine_changed: AtomicBool::new(false),
    };
    tracing::info!(device = %model.device(), "Whisper model loaded");
    Ok(Arc::new(model))
}

/// A Cohere model, in the Cohere helper `program`: on the processor, whatever the graphics
/// setting, since the helper is built without a graphics backend. Its ggml is built for the same
/// instruction sets as Whisper's, so the same processor check comes first.
pub(super) fn load_cohere(
    lease: ModelLease,
    vad: Option<&Path>,
    program: &Path,
    abort: &CancellationToken,
) -> Result<Arc<LoadedModel>> {
    cpu::ensure_supported()?;
    ensure!(lease.id().is_cohere(), "Not a Cohere model");
    let worker = helper::Worker::start_on_processor(program, &lease, abort)?;
    ensure!(!abort.is_cancelled(), "Model loading was cancelled");
    let stamp = lease.stamp()?;
    let id = lease.id();
    let backend = Backend::Cohere {
        worker: Box::new(worker),
        program: program.to_owned(),
    };
    let model = LoadedModel {
        id,
        graphics: false,
        no_gpu: false,
        stamp,
        engine: Mutex::new(backend.engine(None)),
        inference: Mutex::new(backend),
        waiting: AtomicUsize::new(0),
        vad: vad.and_then(vad::Vad::load),
        lease: Mutex::new(Some(lease)),
        engine_changed: AtomicBool::new(false),
    };
    tracing::info!("Cohere model loaded in its helper");
    Ok(Arc::new(model))
}

/// The leased model in this process, with Metal when `metal`.
fn in_process(lease: &ModelLease, metal: bool) -> Result<Backend> {
    // Route whisper.cpp and ggml logs through `tracing` instead of raw stderr (which fills a
    // Linux desktop session's journal with progress lines). Safe to call more than once.
    whisper_rs::install_logging_hooks();
    // Read through Rust's Unicode-aware filesystem API (Windows usernames may contain
    // non-ASCII characters), then pass the exact verified bytes to the native loader.
    let bytes = lease.read_verified()?;
    let mut params = WhisperContextParameters::default();
    params.use_gpu(metal);
    if metal {
        // Attention computed in one pass, as whisper.cpp's own tools do on a graphics processor.
        params.flash_attn(true);
    }
    let context = WhisperContext::new_from_buffer_with_params(&bytes, params)
        .context("Could not load Whisper model")?;
    Ok(Backend::InProcess {
        context,
        state: None,
        threads: (!metal).then(Threads::default),
        device: if metal { "metal" } else { "cpu" },
    })
}

/// What one window decoded to: its segments, and the language whisper.cpp decoded it in.
#[derive(Debug, PartialEq)]
pub(super) struct Decoded {
    pub(super) segments: Vec<RawSegment>,
    pub(super) language: i32,
}

impl LoadedModel {
    /// A model that decodes nothing, for the session's tests.
    #[cfg(test)]
    pub fn dummy(id: ModelId, lease: Option<ModelLease>) -> Arc<Self> {
        Self::on(Backend::dummy(), id, lease)
    }

    /// A model that says what a test has it say.
    #[cfg(test)]
    pub(super) fn scripted(script: Script) -> Arc<Self> {
        Self::on(Backend::Scripted(script), ModelId::default(), None)
    }

    #[cfg(test)]
    fn on(backend: Backend, id: ModelId, lease: Option<ModelLease>) -> Arc<Self> {
        Arc::new(Self {
            id,
            graphics: false,
            no_gpu: false,
            stamp: Stamp::default(),
            engine: Mutex::new(backend.engine(None)),
            inference: Mutex::new(backend),
            waiting: AtomicUsize::new(0),
            vad: None,
            lease: Mutex::new(lease),
            engine_changed: AtomicBool::new(false),
        })
    }

    pub fn id(&self) -> ModelId {
        self.id
    }

    fn release_lease(&self) {
        *lock(&self.lease) = None;
    }

    /// Keep only the model itself in memory: the next session makes its state again in tens of
    /// milliseconds.
    fn release_state(&self) {
        if let Backend::InProcess { state, .. } = &mut *lock(&self.inference) {
            *state = None;
        }
    }

    fn attach_lease(&self, lease: ModelLease) {
        *lock(&self.lease) = Some(lease);
        self.engine_changed.store(false, Ordering::Relaxed);
    }

    fn is_healthy_for_cache(&self) -> bool {
        if !self.no_gpu && lock(&self.engine).gpu_failure.is_some() {
            return false;
        }
        match &mut *lock(&self.inference) {
            Backend::InProcess { .. } => true,
            Backend::Helper { worker, .. } | Backend::Cohere { worker, .. } => worker.is_alive(),
            #[cfg(test)]
            Backend::Scripted(_) => true,
        }
    }

    fn can_reuse(&self, id: ModelId, graphics: bool, stamp: Stamp) -> bool {
        self.id == id
            && self.graphics == graphics
            && self.stamp == stamp
            && self.is_healthy_for_cache()
    }

    /// Where the model runs now: `cpu`, `metal`, `vulkan: <device>`, or `npu: <device>`.
    pub fn device(&self) -> String {
        match &*lock(&self.inference) {
            Backend::InProcess { device, .. } => (*device).to_owned(),
            Backend::Helper { worker, kind } => format!("{kind}: {}", worker.device),
            Backend::Cohere { .. } => "cpu: cohere helper".to_owned(),
            #[cfg(test)]
            Backend::Scripted(_) => "test".to_owned(),
        }
    }

    /// Where the windows are decoded now, and why not on the graphics processor if it failed.
    /// Never waits for a window being decoded, so an async worker may ask.
    pub fn engine(&self) -> Engine {
        lock(&self.engine).clone()
    }

    pub(super) fn text_context(&self) -> i32 {
        match &*lock(&self.inference) {
            Backend::InProcess { context, .. } => context.n_text_ctx(),
            Backend::Helper { worker, .. } => worker.text_context,
            // No prompt: Cohere takes neither a context nor a vocabulary.
            Backend::Cohere { .. } => 0,
            #[cfg(test)]
            Backend::Scripted(_) => 0,
        }
    }

    /// Whether the model ends whatever it is given as a finished sentence, as Cohere's do.
    pub(super) fn closes_every_text(&self) -> bool {
        matches!(&*lock(&self.inference), Backend::Cohere { .. })
    }

    pub(super) fn tokenize(&self, text: &str) -> Option<Vec<i32>> {
        match &mut *lock(&self.inference) {
            // Every token stands for at least one byte, so the text's length is room enough:
            // whisper-rs mishandles whisper.cpp's "needs more room" answer, so it must never
            // get one.
            Backend::InProcess { context, .. } => context.tokenize(text, text.len() + 1).ok(),
            Backend::Helper { worker, .. } => worker.tokenize(text),
            Backend::Cohere { .. } => None,
            #[cfg(test)]
            Backend::Scripted(_) => None,
        }
    }

    /// The speech stretches of a window, joined; all of it without speech detection.
    pub(super) fn speech(&self, samples: &[f32]) -> Option<vad::Speech> {
        match &self.vad {
            Some(vad) => vad.speech(samples),
            None => Some(vad::Speech::whole(samples)),
        }
    }

    /// Decode one window. `None` when the operator discarded the remaining audio meanwhile. A
    /// helper that fails (one window failing twice, or the helper itself failing; see
    /// `helper::Worker::decode`) is replaced, for the rest of the session, by the model on the
    /// processor, and the window is decoded there.
    pub(super) fn decode(
        &self,
        decode: &engine::Decode,
        samples: &[f32],
        abort: &CancellationToken,
    ) -> Result<Option<Decoded>> {
        let mut backend = self.next_in_turn();
        #[cfg(test)]
        if let Backend::Scripted(script) = &mut *backend {
            return Ok(script(decode, samples));
        }
        if let Backend::Cohere { worker, program } = &mut *backend {
            return self.decode_cohere(worker, program, decode, samples, abort);
        }
        if let Backend::Helper { worker, .. } = &mut *backend {
            match judge(worker.decode(decode, samples, abort), abort) {
                HelperVerdict::Decoded((segments, language)) => {
                    return Ok(Some(Decoded { segments, language }));
                }
                HelperVerdict::Discarded => return Ok(None),
                HelperVerdict::FallBack(error) => {
                    tracing::warn!(
                        "Whisper's accelerator helper failed; carrying on on the processor: {error:#}"
                    );
                    move_to_processor(
                        &mut *backend,
                        &error,
                        &self.engine,
                        &self.engine_changed,
                        |backend| {
                            if let Backend::Helper { worker, .. } = backend {
                                worker.end();
                            }
                        },
                        || {
                            let lease = lock(&self.lease);
                            let lease = lease
                                .as_ref()
                                .context("Whisper has no active model lease")?;
                            in_process(lease, false)
                        },
                    )?;
                }
            }
        }
        // After a move, the same window, decoded on the processor.
        let Backend::InProcess {
            context,
            state,
            threads,
            ..
        } = &mut *backend
        else {
            anyhow::bail!("Whisper has no model to decode with");
        };
        decode_here(context, state, threads, decode, samples, || {
            abort.is_cancelled()
        })
    }

    /// Decode what has been spoken so far of a window, to show it before the window is over
    /// (`preview.rs`). `None` when it came to nothing: the model was not free, a window came to
    /// wait for it, it took longer than `patience`, or it failed, in which case the window that
    /// follows finds that out and acts on it.
    pub(super) fn preview(
        &self,
        decode: &engine::Decode,
        samples: &[f32],
        patience: Duration,
        abort: &CancellationToken,
    ) -> Option<Decoded> {
        let mut backend = try_lock(&self.inference)?;
        let decoded = match &mut *backend {
            Backend::InProcess {
                context,
                state,
                threads,
                ..
            } => {
                let began = Instant::now();
                decode_here(context, state, threads, decode, samples, || {
                    abort.is_cancelled()
                        || self.waiting.load(Ordering::Relaxed) > 0
                        || began.elapsed() > patience
                })
            }
            // A helper answers every request it has begun on: to stop it is to end it.
            Backend::Helper { worker, .. } | Backend::Cohere { worker, .. } => worker
                .decode(decode, samples, abort)
                .map(|(segments, language)| Some(Decoded { segments, language })),
            #[cfg(test)]
            Backend::Scripted(script) => Ok(script(decode, samples)),
        };
        decoded.unwrap_or_else(|error| {
            tracing::debug!("a preview failed: {error:#}");
            None
        })
    }

    /// Whether the model is not decoding, for either source.
    pub(super) fn is_free(&self) -> bool {
        try_lock(&self.inference).is_some()
    }

    /// `inference`, for a window, once the one before it is decoded.
    fn next_in_turn(&self) -> MutexGuard<'_, Backend> {
        self.waiting.fetch_add(1, Ordering::Relaxed);
        let backend = lock(&self.inference);
        self.waiting.fetch_sub(1, Ordering::Relaxed);
        backend
    }
}

/// Decode with the model in this process, until `stop` says to: `None` then.
fn decode_here(
    context: &WhisperContext,
    state: &mut Option<WhisperState>,
    threads: &mut Option<Threads>,
    decode: &engine::Decode,
    samples: &[f32],
    stop: impl Fn() -> bool,
) -> Result<Option<Decoded>> {
    // Put back unless decoding failed: another source is not to go on with what that left.
    let mut working = state.take().map_or_else(|| context.create_state(), Ok)?;
    let mut stopped = false;
    let mut asked = || {
        stopped = stop();
        stopped
    };
    let ran = match threads {
        Some(threads) => threads.fit(decode.threads, |count, crowded| {
            engine::run(&mut working, decode, count, samples, || {
                asked() || crowded()
            })
        }),
        None => engine::run(&mut working, decode, decode.threads, samples, asked),
    };
    let decoded = match ran {
        Ok((segments, language)) => Some(Decoded { segments, language }),
        Err(_) if stopped => None,
        Err(error) => return Err(error.into()),
    };
    *state = Some(working);
    Ok(decoded)
}

impl LoadedModel {
    /// One window through the Cohere helper. A helper that fails is started again once, and the
    /// window decoded there: a fault in a native library should not end the source at once. A
    /// second failure is the source's error, since a Cohere model has nowhere else to run.
    fn decode_cohere(
        &self,
        worker: &mut Box<helper::Worker>,
        program: &Path,
        decode: &engine::Decode,
        samples: &[f32],
        abort: &CancellationToken,
    ) -> Result<Option<Decoded>> {
        let error = match judge(worker.decode(decode, samples, abort), abort) {
            HelperVerdict::Decoded((segments, language)) => {
                return Ok(Some(Decoded { segments, language }));
            }
            HelperVerdict::Discarded => return Ok(None),
            HelperVerdict::FallBack(error) => error,
        };
        tracing::warn!("The Cohere helper failed; starting it again: {error:#}");
        worker.end();
        let fresh = {
            let lease = lock(&self.lease);
            let lease = lease
                .as_ref()
                .context("Whisper has no active model lease")?;
            match helper::Worker::start_on_processor(program, lease, abort) {
                Ok(fresh) => fresh,
                Err(_) if abort.is_cancelled() => return Ok(None),
                Err(again) => return Err(again.context(format!("{error:#}"))),
            }
        };
        **worker = fresh;
        match judge(worker.decode(decode, samples, abort), abort) {
            HelperVerdict::Decoded((segments, language)) => {
                Ok(Some(Decoded { segments, language }))
            }
            HelperVerdict::Discarded => Ok(None),
            HelperVerdict::FallBack(again) => Err(again.context("The Cohere helper failed twice")),
        }
    }
}

/// Whether the helper refused because no graphics processor here can be used, rather than failed
/// on one.
fn says_no_gpu(error: &anyhow::Error) -> bool {
    error
        .chain()
        .any(|cause| cause.to_string().contains(NO_USABLE_DEVICE))
}

/// What the helper's attempt at a window means for the session.
#[derive(Debug)]
enum HelperVerdict<T> {
    /// Decoded: the session stays on the graphics processor.
    Decoded(T),
    /// The operator discarded the remaining audio meanwhile: no caption, and no move, since
    /// the helper failed only because it was told to stop.
    Discarded,
    /// The helper failed: the session moves to the processor and decodes this window there.
    FallBack(anyhow::Error),
}

fn judge<T>(attempt: Result<T>, abort: &CancellationToken) -> HelperVerdict<T> {
    match attempt {
        Ok(decoded) => HelperVerdict::Decoded(decoded),
        Err(_) if abort.is_cancelled() => HelperVerdict::Discarded,
        Err(error) => HelperVerdict::FallBack(error),
    }
}

/// Replace a failed helper in `backend` with the model on the processor, in this order: the
/// failure is recorded (so the operator learns why even if the processor cannot load either),
/// the helper is ended (it holds its own copy of the model, and the graphics processor's
/// memory, while the processor loads another), the processor model is loaded into its place,
/// and only then does `engine` name it and are the sources told the engine changed. Generic over the backend, so the
/// order is tested without a model.
fn move_to_processor<B>(
    backend: &mut B,
    error: &anyhow::Error,
    engine: &Mutex<Engine>,
    engine_changed: &AtomicBool,
    end_helper: impl FnOnce(&mut B),
    load: impl FnOnce() -> Result<B>,
) -> Result<()> {
    lock(engine).gpu_failure = Some(failure_text(error));
    end_helper(backend);
    *backend = load()?;
    {
        let mut engine = lock(engine);
        engine.backend = "cpu";
        engine.device = None;
    }
    engine_changed.store(true, Ordering::Relaxed);
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::super::tiny_model::{tiny_model, unsure_model};
    use super::*;

    /// More than a preview needs on a computer that is running every other test at once.
    const LONG: Duration = Duration::from_secs(600);

    /// A backend as the move sees it, without a model.
    #[derive(Debug, PartialEq)]
    enum Fake {
        Helper { ended: bool },
        Processor,
    }

    fn on_vulkan() -> Engine {
        Engine {
            backend: "vulkan",
            device: Some("Test GPU".into()),
            gpu_failure: None,
        }
    }

    /// A second source starting on a model the first is decoding with reported its engine only
    /// once that window was done, up to minutes later, on an async worker.
    #[test]
    fn the_engine_is_known_while_a_window_is_being_decoded() {
        let model = LoadedModel::dummy(ModelId::Tiny, None);
        let decoding = lock(&model.inference);
        let (answer, answered) = std::sync::mpsc::channel();
        let asking = model.clone();
        std::thread::spawn(move || answer.send(asking.engine()));
        let engine = answered.recv_timeout(Duration::from_secs(10));
        drop(decoding);
        assert_eq!(engine.map(|engine| engine.backend), Ok("cpu"));
    }

    #[test]
    fn a_window_the_helper_decodes_stays_on_it_and_a_discard_moves_nothing() {
        let abort = CancellationToken::new();
        assert!(matches!(
            judge(Ok::<_, anyhow::Error>(7), &abort),
            HelperVerdict::Decoded(7)
        ));
        assert!(matches!(
            judge::<()>(Err(anyhow::anyhow!("stopped answering")), &abort),
            HelperVerdict::FallBack(_)
        ));
        abort.cancel();
        // A helper ended by Discard has not failed: no move, no failure shown.
        assert!(matches!(
            judge::<()>(Err(anyhow::anyhow!("Discarded")), &abort),
            HelperVerdict::Discarded
        ));
    }

    /// The mid-session move: the failure is recorded, the helper ended before the processor
    /// loads its own copy of the model, the backend replaced, and the engine change flagged
    /// for the sources to report.
    #[test]
    fn a_failed_helper_is_ended_then_replaced_by_the_processor() {
        let engine = Mutex::new(on_vulkan());
        let engine_changed = AtomicBool::new(false);
        let steps = RefCell::new(Vec::new());
        let mut backend = Fake::Helper { ended: false };
        let error = anyhow::anyhow!("The graphics processor helper stopped answering")
            .context("ggml_vulkan: error ErrorDeviceLost");
        move_to_processor(
            &mut backend,
            &error,
            &engine,
            &engine_changed,
            |backend| {
                assert!(
                    lock(&engine).gpu_failure.is_some(),
                    "recorded before anything else"
                );
                assert_eq!(*backend, Fake::Helper { ended: false });
                *backend = Fake::Helper { ended: true };
                steps.borrow_mut().push("end helper");
            },
            || {
                assert!(!engine_changed.load(Ordering::Relaxed));
                steps.borrow_mut().push("load processor");
                Ok(Fake::Processor)
            },
        )
        .unwrap();
        assert_eq!(*steps.borrow(), ["end helper", "load processor"]);
        assert_eq!(backend, Fake::Processor);
        assert!(engine_changed.load(Ordering::Relaxed));
        assert_eq!(
            *lock(&engine),
            Engine {
                backend: "cpu",
                device: None,
                gpu_failure: Some(
                    "ggml_vulkan: error ErrorDeviceLost: The graphics processor helper stopped \
                     answering"
                        .into()
                ),
            }
        );
    }

    /// When the processor cannot load the model either, the session's error is that load's,
    /// the helper's failure is still recorded, and no engine change is announced.
    #[test]
    fn a_processor_that_cannot_load_leaves_the_failure_recorded_and_no_change_announced() {
        let engine = Mutex::new(on_vulkan());
        let engine_changed = AtomicBool::new(false);
        let mut backend = Fake::Helper { ended: false };
        let error = move_to_processor(
            &mut backend,
            &anyhow::anyhow!("helper died"),
            &engine,
            &engine_changed,
            |backend| *backend = Fake::Helper { ended: true },
            || Err(anyhow::anyhow!("Could not load Whisper model")),
        )
        .unwrap_err();
        assert_eq!(error.to_string(), "Could not load Whisper model");
        assert_eq!(backend, Fake::Helper { ended: true });
        assert!(!engine_changed.load(Ordering::Relaxed));
        assert_eq!(lock(&engine).gpu_failure.as_deref(), Some("helper died"));
    }

    #[test]
    fn a_long_failure_is_cut_to_its_first_characters() {
        let error = anyhow::anyhow!("é".repeat(MAX_FAILURE_CHARS * 2));
        assert_eq!(failure_text(&error).chars().count(), MAX_FAILURE_CHARS);
    }

    /// A model that does decode, in this process.
    fn decoding_model() -> LoadedModel {
        LoadedModel {
            inference: Mutex::new(Backend::InProcess {
                context: tiny_model(),
                state: None,
                threads: Some(Threads::default()),
                device: "cpu",
            }),
            ..Arc::into_inner(LoadedModel::dummy(ModelId::Tiny, None)).unwrap()
        }
    }

    fn tone(hertz: f32) -> Vec<f32> {
        (0..160_000)
            .map(|i| (i as f32 * hertz * std::f32::consts::TAU / 16_000.0).sin() * 0.3)
            .collect()
    }

    /// Both sources decode with one whisper.cpp state, a window each in turn, in their own
    /// languages. Each window must come out as it would alone, also after one that was discarded.
    #[test]
    fn a_window_decodes_the_same_whatever_the_other_source_said_before_it() {
        let microphone = engine::Decode {
            threads: 2,
            ..Default::default()
        };
        let system = engine::Decode {
            language: Some("fr".into()),
            translate: true,
            threads: 2,
            prompt: vec![1_001, 1_002, 1_003],
            ..Default::default()
        };
        let windows = [(microphone, tone(440.0)), (system, tone(2_500.0))];
        let read = |model: &LoadedModel, (decode, samples): &(engine::Decode, Vec<f32>)| {
            let kept = CancellationToken::new();
            model.decode(decode, samples, &kept).unwrap().unwrap()
        };
        let alone = windows
            .each_ref()
            .map(|window| read(&decoding_model(), window));
        assert_ne!(alone[0].segments, alone[1].segments);

        let shared = decoding_model();
        let discarded = CancellationToken::new();
        discarded.cancel();
        for turn in 0..3 {
            for (window, alone) in windows.iter().zip(&alone) {
                assert_eq!(&read(&shared, window), alone, "turn {turn}");
            }
            let (decode, samples) = &windows[0];
            assert_eq!(shared.decode(decode, samples, &discarded).unwrap(), None);
        }
    }

    /// whisper.cpp 1.8.3 works out how likely it is that nobody speaks only where it detects the
    /// language. Named or detected, it has to be what the model says of this window, which is asked
    /// here step by step.
    #[test]
    fn silence_is_as_likely_in_a_language_that_is_named_as_in_one_that_is_detected() {
        let context = unsure_model();
        let model_says = |window: &[f32]| {
            let mut state = context.create_state().unwrap();
            state.pcm_to_mel(window, 2).unwrap();
            state.encode(0, 2).unwrap();
            state.decode(&[context.token_sot()], 0, 2).unwrap();
            let share = |score: &f32| f64::from(*score).exp();
            let (scores, silence) = (state.get_logits().unwrap(), context.token_nosp());
            share(&scores[usize::try_from(silence).unwrap()])
                / scores.iter().map(share).sum::<f64>()
        };
        let mut state = context.create_state().unwrap();
        for window in [tone(440.0), tone(2_500.0)] {
            let expected = model_says(&window);
            for language in [None, Some("fr"), Some("en")] {
                let decode = engine::Decode {
                    language: language.map(str::to_owned),
                    ..Default::default()
                };
                let (segments, _) = engine::run(&mut state, &decode, 2, &window, || false).unwrap();
                let read = f64::from(segments[0].no_speech);
                assert!(
                    (read / expected - 1.0).abs() < 1e-3,
                    "{language:?}: {read} for {expected}"
                );
            }
        }
    }

    /// whisper.cpp 1.8.3 keeps the shorter frame a preview is read in until it has detected the
    /// language of the window after it. This model hears this tone as another in each.
    #[test]
    fn a_window_decodes_the_same_after_a_preview_of_it() {
        let window = tone(700.0);
        let kept = CancellationToken::new();
        let decode = engine::Decode {
            threads: 2,
            ..Default::default()
        };
        let preview = engine::Decode {
            preview: true,
            ..decode.clone()
        };
        let read = |model: &LoadedModel| model.decode(&decode, &window, &kept).unwrap().unwrap();
        let alone = read(&decoding_model());

        let model = decoding_model();
        let shown = model.preview(&preview, &window, LONG, &kept).unwrap();
        assert_ne!(shown.language, alone.language);
        assert_eq!(read(&model), alone);
        // Nor is a preview read in the frame of the window before it.
        assert_eq!(model.preview(&preview, &window, LONG, &kept), Some(shown));
        let french = engine::Decode {
            language: Some("fr".to_owned()),
            ..preview
        };
        assert!(model.preview(&french, &window, LONG, &kept).is_some());
        assert_eq!(read(&model), alone);
    }

    /// Asked to stop at any point, whisper.cpp leaves the state as good as new.
    #[test]
    fn a_window_decodes_the_same_after_one_that_was_stopped() {
        let window = tone(440.0);
        let decode = engine::Decode::default();
        let context = tiny_model();
        let mut state = context.create_state().unwrap();
        let mut asked = 0;
        let mut count = || {
            asked += 1;
            false
        };
        let whole = engine::run(&mut state, &decode, 2, &window, &mut count).unwrap();
        assert!(asked > 2, "asked {asked} times");
        for last in [1, 2, asked] {
            let mut left = last;
            let stop = || {
                left -= 1;
                left == 0
            };
            assert!(engine::run(&mut state, &decode, 2, &window, stop).is_err());
            let again = engine::run(&mut state, &decode, 2, &window, || false).unwrap();
            assert_eq!(again, whole, "stopped when asked for the {last}th time");
        }
    }

    #[test]
    fn a_preview_gives_way_to_a_window_and_is_not_made_while_one_is_decoded() {
        let model = decoding_model();
        let kept = CancellationToken::new();
        let preview = engine::Decode {
            threads: 2,
            preview: true,
            ..Default::default()
        };
        let window = tone(440.0);
        assert!(model.is_free());
        // The other source's window has come to wait for the model.
        model.waiting.fetch_add(1, Ordering::Relaxed);
        assert_eq!(model.preview(&preview, &window, LONG, &kept), None);
        model.waiting.fetch_sub(1, Ordering::Relaxed);
        assert!(model.preview(&preview, &window, LONG, &kept).is_some());

        let decoding = model.next_in_turn();
        assert_eq!(model.waiting.load(Ordering::Relaxed), 0);
        assert!(!model.is_free());
        assert_eq!(model.preview(&preview, &window, LONG, &kept), None);
        drop(decoding);
    }

    /// The state weighs several times what a small model does: a parked model keeps only itself.
    #[test]
    fn a_parked_model_gives_back_the_memory_it_decoded_in() {
        let model = Arc::new(decoding_model());
        let has_state = || {
            let backend = lock(&model.inference);
            matches!(&*backend, Backend::InProcess { state: Some(_), .. })
        };
        let decode = engine::Decode {
            threads: 2,
            ..Default::default()
        };
        model
            .decode(&decode, &tone(440.0), &CancellationToken::new())
            .unwrap();
        assert!(has_state());
        ModelCache::default().park(model.clone());
        assert!(!has_state());
    }

    fn dummy_model(
        id: ModelId,
        graphics: bool,
        stamp: Stamp,
        lease: Option<ModelLease>,
        gpu_failure: Option<String>,
    ) -> Arc<LoadedModel> {
        Arc::new(LoadedModel {
            id,
            graphics,
            no_gpu: gpu_failure
                .as_ref()
                .is_some_and(|failure| says_no_gpu(&anyhow::anyhow!(failure.clone()))),
            stamp,
            engine: Mutex::new(Backend::dummy().engine(gpu_failure)),
            inference: Mutex::new(Backend::dummy()),
            waiting: AtomicUsize::new(0),
            vad: None,
            lease: Mutex::new(lease),
            engine_changed: AtomicBool::new(false),
        })
    }

    #[test]
    fn model_cache_reuses_matching_model_and_releases_lease_while_parked() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(ModelId::Base.file());
        std::fs::write(&path, b"dummy").unwrap();
        let manager = ModelManager::default();
        let lease = manager.lease(dir.path(), ModelId::Base).unwrap();
        let stamp = lease.stamp().unwrap();
        assert!(
            manager
                .list(dir.path())
                .iter()
                .any(|m| m.id == ModelId::Base && m.in_use)
        );

        let cache = ModelCache::default();
        let model = dummy_model(ModelId::Base, true, stamp, Some(lease), None);
        cache.park(model);
        // Parking releases the file lease so Settings does not report it as in use.
        assert!(manager.list(dir.path()).iter().all(|m| !m.in_use));

        // Wrong model or graphics setting misses and clears the older parked entry.
        assert!(cache.take_matching(ModelId::Small, true, stamp).is_none());
        assert!(lock(&cache.0.slot).is_none());

        // Matching id, graphics and stamp hits.
        let lease2 = manager.lease(dir.path(), ModelId::Base).unwrap();
        let model2 = dummy_model(ModelId::Base, true, stamp, Some(lease2), None);
        cache.park(model2);
        let reused = cache.take_matching(ModelId::Base, true, stamp).unwrap();
        let lease3 = manager.lease(dir.path(), ModelId::Base).unwrap();
        reused.attach_lease(lease3);
        assert!(
            manager
                .list(dir.path())
                .iter()
                .any(|m| m.id == ModelId::Base && m.in_use)
        );
    }

    /// #373: removing a model as a session ends. Whatever the order, a copy that is parked is
    /// evicted before the file goes, and none can be parked or leased after.
    #[test]
    fn removing_a_model_evicts_a_copy_parked_just_before() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(ModelId::Tiny.file());
        std::fs::write(&path, b"dummy").unwrap();
        let manager = ModelManager::default();
        let lease = manager.lease(dir.path(), ModelId::Tiny).unwrap();
        let cache = ModelCache::default();
        let model = LoadedModel::dummy(ModelId::Tiny, Some(lease));

        // Still the session's: refused before anything is evicted or deleted.
        let refused = manager.remove(dir.path(), ModelId::Tiny, || panic!("evicted in use"));
        assert!(refused.is_err());
        assert!(path.is_file());

        cache.park(model);
        manager
            .remove(dir.path(), ModelId::Tiny, || {
                assert!(path.is_file(), "evicted before the file goes");
                assert!(manager.lease(dir.path(), ModelId::Tiny).is_err());
                cache.evict(ModelId::Tiny);
            })
            .unwrap();
        assert!(lock(&cache.0.slot).is_none());
        assert!(!path.exists());
        // The removal is over: a new download may start.
        std::fs::write(&path, b"dummy").unwrap();
        assert!(manager.lease(dir.path(), ModelId::Tiny).is_ok());
    }

    #[test]
    fn model_cache_evicts_clears_and_unloads_after_idle_timeout() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(ModelId::Tiny.file()), b"dummy").unwrap();
        let manager = ModelManager::default();
        let lease = manager.lease(dir.path(), ModelId::Tiny).unwrap();
        let stamp = lease.stamp().unwrap();

        let cache = ModelCache::default();
        // A model whose GPU failed is never parked.
        let failed = dummy_model(
            ModelId::Tiny,
            true,
            stamp,
            None,
            Some("vulkan failed".into()),
        );
        cache.park(failed);
        assert!(lock(&cache.0.slot).is_none());

        // One on a computer with no graphics processor to use is: the next start would be
        // refused the same way, after hashing and loading the model again.
        let none_usable = helper_common::protocol::NO_USABLE_DEVICE;
        let no_gpu = dummy_model(
            ModelId::Tiny,
            true,
            stamp,
            None,
            Some(format!("{none_usable} (found: [\"Adreno\"])")),
        );
        cache.park(no_gpu);
        assert!(cache.take_matching(ModelId::Tiny, true, stamp).is_some());

        // Healthy model expires once IDLE_UNLOAD has elapsed.
        let healthy = dummy_model(ModelId::Tiny, false, stamp, Some(lease), None);
        cache.park(healthy);
        let parked_at = lock(&cache.0.slot).as_ref().unwrap().parked_at;
        cache.sweep_at(parked_at + IDLE_UNLOAD - Duration::from_secs(1));
        assert!(lock(&cache.0.slot).is_some());
        cache.sweep_at(parked_at + IDLE_UNLOAD);
        assert!(lock(&cache.0.slot).is_none());

        // Evict drops only the matching model; clear drops any.
        cache.park(dummy_model(ModelId::Tiny, false, stamp, None, None));
        cache.evict(ModelId::Small);
        assert!(lock(&cache.0.slot).is_some());
        cache.evict(ModelId::Tiny);
        assert!(lock(&cache.0.slot).is_none());

        cache.park(dummy_model(ModelId::Tiny, false, stamp, None, None));
        cache.clear();
        assert!(lock(&cache.0.slot).is_none());
    }
}
