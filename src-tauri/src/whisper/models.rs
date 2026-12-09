//! Pinned multilingual model downloads. No arbitrary URLs or renderer-supplied paths.
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::sync::lock;

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};
use tokio_util::sync::CancellationToken;

const REVISION: &str = "5359861c739e955e79d9a303bcbc70fb988958b1";
/// The GGUF conversions of Cohere Transcribe 2 for transcribe.cpp, by Handy's authors (Apache
/// 2.0, as Cohere's weights): each repository at the revision its file was checked against.
const COHERE_NANO: (&str, &str) = (
    "handy-computer/cohere-transcribe-2.0-nano-gguf",
    "e964315c3683c5c767418452ccce0819f455ac11",
);
const COHERE: (&str, &str) = (
    "handy-computer/cohere-transcribe-2.0-gguf",
    "c5ee570b152bafdede71a08da15a10526d889209",
);

/// The languages Cohere Transcribe 2 was trained on, in Whisper's codes (the same for these
/// fourteen). Read from the models' `general.languages`.
pub const COHERE_LANGUAGES: [&str; 14] = [
    "en", "fr", "de", "it", "es", "pt", "el", "nl", "pl", "zh", "ja", "ko", "vi", "ar",
];

/// No overall deadline: Cohere 2B is 1.3 GiB, and a slow or proxied network is still a network.
/// A connection that stops delivering is what fails, after this long without a byte.
const STALL: Duration = Duration::from_secs(60);

/// How much of the body is gathered before it is written. Every write goes to the blocking
/// pool rather than a runtime worker, so one per network chunk — a few kilobytes — would be
/// thousands of round trips per model; a mebibyte makes it a couple of hundred.
const WRITE_BATCH: usize = 1 << 20;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModelId {
    Tiny,
    #[default]
    Base,
    Small,
    /// Large v3 Turbo: far more accurate than Small, and fast enough to follow speech on a
    /// graphics processor. It was trained without the translate task, so it only transcribes.
    Turbo,
    /// Cohere Transcribe 2 Nano (Q8_0): as accurate as Turbo on clean speech and far more in
    /// noise, many times faster on the processor, in fourteen languages; transcription only.
    /// Decoded by the Cohere helper (`transcribe-helper`), never in the app.
    #[serde(rename = "cohere-nano")]
    CohereNano,
    /// Cohere Transcribe 2 (2B, Q4_K_M): more accurate again, above all in noise, for nearly
    /// three times the download and twice the processor time.
    Cohere,
}

impl ModelId {
    pub const ALL: [Self; 6] = [
        Self::Tiny,
        Self::Base,
        Self::Small,
        Self::Turbo,
        Self::CohereNano,
        Self::Cohere,
    ];

    /// Whether the model can run Whisper's translate task (`whisper-translate`).
    pub fn translates(self) -> bool {
        matches!(self, Self::Tiny | Self::Base | Self::Small)
    }

    /// Whether the model is Cohere Transcribe 2's, decoded by the Cohere helper.
    pub fn is_cohere(self) -> bool {
        matches!(self, Self::CohereNano | Self::Cohere)
    }

    /// Whether the model transcribes `language` (a Whisper code); every Whisper model knows
    /// all of Whisper's.
    pub fn knows(self, language: &str) -> bool {
        !self.is_cohere() || COHERE_LANGUAGES.contains(&language)
    }

    pub fn file(self) -> &'static str {
        match self {
            Self::Tiny => "ggml-tiny-q5_1.bin",
            Self::Base => "ggml-base-q5_1.bin",
            Self::Small => "ggml-small-q5_1.bin",
            Self::Turbo => "ggml-large-v3-turbo-q5_0.bin",
            Self::CohereNano => "cohere-transcribe-2.0-nano-Q8_0.gguf",
            Self::Cohere => "cohere-transcribe-2.0-Q4_K_M.gguf",
        }
    }

    pub fn bytes(self) -> u64 {
        match self {
            Self::Tiny => 32_152_673,
            Self::Base => 59_707_625,
            Self::Small => 190_085_487,
            Self::Turbo => 574_041_195,
            Self::CohereNano => 527_797_280,
            Self::Cohere => 1_404_711_296,
        }
    }

    pub(super) fn sha256(self) -> &'static str {
        match self {
            Self::Tiny => "818710568da3ca15689e31a743197b520007872ff9576237bda97bd1b469c3d7",
            Self::Base => "422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898",
            Self::Small => "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
            Self::Turbo => "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
            Self::CohereNano => "2afb16bce03e75f2c25aefc3dbc0eaba8734a98a6ddb3bba50147d6b6fcbcd89",
            Self::Cohere => "27ce7f9d9a69bf00353e8d69a17a4a79f070fad993a3e836ab76514589da8890",
        }
    }

    /// The fixed name a download is written under until it has been verified. Fixed rather than
    /// random so the next download can find and delete what an interrupted one left behind:
    /// quitting mid-download exits the process without running destructors.
    fn partial(self) -> String {
        format!("{}.part", self.file())
    }
}

/// Where a download comes from and what it must turn out to be. Always the pinned Hugging Face
/// file in the app; the tests point it at a local server with a small payload.
struct Transfer {
    url: String,
    bytes: u64,
    sha256: String,
    stall: Duration,
}

impl Transfer {
    fn pinned(id: ModelId) -> Self {
        let (repository, revision) = match id {
            ModelId::CohereNano => COHERE_NANO,
            ModelId::Cohere => COHERE,
            _ => ("ggerganov/whisper.cpp", REVISION),
        };
        Self {
            url: format!(
                "https://huggingface.co/{repository}/resolve/{revision}/{}",
                id.file()
            ),
            bytes: id.bytes(),
            sha256: id.sha256().to_owned(),
            stall: STALL,
        }
    }
}

#[derive(Clone, Default)]
pub struct ModelManager(Arc<Mutex<ModelState>>);

#[derive(Default)]
struct ModelState {
    download: Option<(ModelId, CancellationToken, u64)>,
    leases: Vec<ModelId>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    id: ModelId,
    bytes: u64,
    installed: bool,
    downloading: bool,
    downloaded_bytes: u64,
    in_use: bool,
}

pub fn directory(app: &AppHandle) -> Result<PathBuf> {
    let dir = app.path().app_local_data_dir()?.join("whisper-models");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Delete whatever earlier downloads left in the models folder: our own `.part` files, and the
/// random `.tmp*` names releases up to 1.6.1 used. Only one download runs at a time and only
/// this app writes here, so nothing matching is in use. Best effort: a file that cannot be
/// deleted now is tried again next time.
fn remove_partials(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if (name.ends_with(".part") || name.starts_with(".tmp"))
            && entry.file_type().is_ok_and(|t| t.is_file())
        {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// The download in progress. Removed on every way out except a verified install, including an
/// error, a cancellation or an unwind.
///
/// Its file work runs on the blocking pool, not on the runtime worker the download is awaited
/// on: creating the file, each write and the closing `sync_all` of 190 MB can each stall for
/// seconds on a slow disk or under an antivirus scan, and that worker may be carrying a cloud
/// session's audio meanwhile.
struct Partial {
    path: PathBuf,
    /// Shared with the write in flight, if any, which holds it only for that write.
    file: Option<Arc<File>>,
    /// Received but not yet written; see `WRITE_BATCH`.
    pending: Vec<u8>,
}

impl Partial {
    /// Clear what earlier downloads left behind, then start this one's file.
    async fn create(dir: &Path, id: ModelId) -> Result<Self> {
        let dir = dir.to_owned();
        tokio::task::spawn_blocking(move || {
            remove_partials(&dir);
            let path = dir.join(id.partial());
            let file = File::create(&path)?;
            Ok(Self {
                path,
                file: Some(Arc::new(file)),
                pending: Vec::with_capacity(WRITE_BATCH),
            })
        })
        .await?
    }

    async fn write(&mut self, bytes: &[u8]) -> Result<()> {
        self.pending.extend_from_slice(bytes);
        if self.pending.len() >= WRITE_BATCH {
            self.flush().await?;
        }
        Ok(())
    }

    async fn flush(&mut self) -> Result<()> {
        if self.pending.is_empty() {
            return Ok(());
        }
        let file = self
            .file
            .clone()
            .context("The partial download was already closed")?;
        let bytes = std::mem::replace(&mut self.pending, Vec::with_capacity(WRITE_BATCH));
        tokio::task::spawn_blocking(move || (&*file).write_all(&bytes)).await??;
        Ok(())
    }

    /// Write what is left, flush, close, then rename over the final name: a reader sees either
    /// no model or a complete, verified one.
    async fn install(mut self, destination: PathBuf) -> Result<()> {
        self.flush().await?;
        // Moved to the blocking pool whole, so a failure there removes the file there too.
        tokio::task::spawn_blocking(move || {
            let file = self
                .file
                .take()
                .context("The partial download was already closed")?;
            file.sync_all()?;
            drop(file);
            fs::rename(&self.path, destination).context("Could not install the verified model")
        })
        .await?
    }
}

impl Drop for Partial {
    fn drop(&mut self) {
        // Close first: Windows only finishes deleting a file once its last handle is gone. The
        // delete itself stays here, on whichever thread drops this: it is one metadata call,
        // and the error paths that reach it must not return before the file has gone.
        drop(self.file.take());
        let _ = fs::remove_file(&self.path);
    }
}

impl ModelManager {
    pub fn list(&self, dir: &Path) -> Vec<ModelInfo> {
        let state = lock(&self.0);
        ModelId::ALL
            .into_iter()
            .map(|id| {
                let download = state.download.as_ref().filter(|d| d.0 == id);
                ModelInfo {
                    id,
                    bytes: id.bytes(),
                    installed: fs::metadata(dir.join(id.file()))
                        .is_ok_and(|m| m.len() == id.bytes()),
                    downloading: download.is_some(),
                    downloaded_bytes: download.map_or(0, |d| d.2),
                    in_use: state.leases.contains(&id),
                }
            })
            .collect()
    }

    pub fn cancel_download(&self) {
        if let Some((_, token, _)) = &lock(&self.0).download {
            token.cancel();
        }
    }

    pub fn remove(&self, dir: &Path, id: ModelId) -> Result<()> {
        let state = lock(&self.0);
        ensure!(
            !state.leases.contains(&id),
            "The model is being used by a session"
        );
        ensure!(state.download.is_none(), "A model download is in progress");
        let path = dir.join(id.file());
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    /// Pins the file against deletion or replacement for the lifetime of the context.
    pub fn lease(&self, dir: &Path, id: ModelId) -> Result<ModelLease> {
        let mut state = lock(&self.0);
        ensure!(
            state.download.as_ref().is_none_or(|d| d.0 != id),
            "The model is still downloading"
        );
        let path = dir.join(id.file());
        ensure!(
            path.is_file(),
            "Download the selected Whisper model before starting"
        );
        state.leases.push(id);
        Ok(ModelLease {
            manager: self.clone(),
            id,
            path,
            verified: Mutex::new(None),
        })
    }

    pub async fn download(&self, dir: &Path, id: ModelId) -> Result<()> {
        self.download_from(dir, id, &Transfer::pinned(id)).await
    }

    async fn download_from(&self, dir: &Path, id: ModelId, transfer: &Transfer) -> Result<()> {
        let token = CancellationToken::new();
        {
            let mut state = lock(&self.0);
            ensure!(
                state.download.is_none(),
                "Another model download is in progress"
            );
            ensure!(
                !state.leases.contains(&id),
                "The model is being used by a session"
            );
            state.download = Some((id, token.clone(), 0));
        }
        // RAII clears the operation even on error/unwind; `Partial` does the same for the file.
        let _operation = DownloadGuard(self.clone());
        let mut partial = Partial::create(dir, id).await?;
        let client = reqwest::Client::builder()
            // Plain HTTP exists only for the local test server.
            .https_only(cfg!(not(test)))
            .connect_timeout(Duration::from_secs(15));
        // A developer's own proxy setting must not intercept the tests' loopback server.
        #[cfg(test)]
        let client = client.no_proxy();
        let client = client.build()?;
        let mut response = tokio::select! {
            _ = token.cancelled() => anyhow::bail!("Model download cancelled"),
            response = tokio::time::timeout(transfer.stall, client.get(&transfer.url).send()) =>
                response.context("The model download stopped responding")??.error_for_status()?,
        };
        if let Some(length) = response.content_length() {
            ensure!(
                length <= transfer.bytes,
                "The model exceeds its expected size"
            );
        }
        let mut hash = Sha256::new();
        let mut total = 0u64;
        loop {
            // Cancellation also interrupts a stalled connection, not only a successful read.
            let chunk = tokio::select! {
                _ = token.cancelled() => anyhow::bail!("Model download cancelled"),
                chunk = tokio::time::timeout(transfer.stall, response.chunk()) =>
                    chunk.context("The model download stopped responding")??,
            };
            let Some(chunk) = chunk else {
                break;
            };
            total += chunk.len() as u64;
            ensure!(
                total <= transfer.bytes,
                "The model exceeds its expected size"
            );
            hash.update(&chunk);
            partial.write(&chunk).await?;
            if let Some(download) = &mut lock(&self.0).download {
                download.2 = total;
            }
        }
        ensure!(!token.is_cancelled(), "Model download cancelled");
        ensure!(
            total == transfer.bytes && hex(&hash.finalize()) == transfer.sha256,
            "Whisper model integrity check failed; remove and download it again"
        );
        partial.install(dir.join(id.file())).await
    }
}

struct DownloadGuard(ModelManager);
impl Drop for DownloadGuard {
    fn drop(&mut self) {
        lock(&self.0.0).download = None;
    }
}

pub struct ModelLease {
    manager: ModelManager,
    id: ModelId,
    pub path: PathBuf,
    /// The file as it was when this session last found it to be the pinned model, by its own
    /// digest or by the Vulkan helper's: a second load in the same session (the fallback from
    /// the graphics processor) then skips hashing it again, unless the file has changed since.
    verified: Mutex<Option<Stamp>>,
}

/// What can be told of a file without reading it: its length and when it was last written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    bytes: u64,
    modified: Option<std::time::SystemTime>,
}

fn stamp(path: &Path) -> Result<Stamp> {
    let metadata = fs::metadata(path)?;
    Ok(Stamp {
        bytes: metadata.len(),
        modified: metadata.modified().ok(),
    })
}

impl ModelLease {
    pub fn id(&self) -> ModelId {
        self.id
    }

    /// The model file as it is now, to hand to [`Self::verified`] once something has checked it.
    pub fn stamp(&self) -> Result<Stamp> {
        stamp(&self.path)
    }

    /// Record that the file, as it was at `before`, has been checked against the pinned digest
    /// (the Vulkan helper refuses to load anything else). Ignored if it has changed since.
    pub fn verified(&self, before: Stamp) {
        if self.stamp().is_ok_and(|now| now == before) {
            *lock(&self.verified) = Some(before);
        }
    }

    /// The model's bytes, provided they are the pinned model: a corrupt or replaced local file
    /// must never reach native inference. Hashed once a session; a later read whose file has
    /// the same length and write time as the one that was checked only reads it.
    pub fn read_verified(&self) -> Result<Vec<u8>> {
        let before = self.stamp()?;
        if *lock(&self.verified) == Some(before) && before.bytes == self.id.bytes() {
            let data = fs::read(&self.path)?;
            if data.len() as u64 == before.bytes && self.stamp()? == before {
                return Ok(data);
            }
        }
        let data = read_verified(&self.path, self.id)?;
        self.verified(before);
        Ok(data)
    }
}
impl Drop for ModelLease {
    fn drop(&mut self) {
        let mut state = lock(&self.manager.0);
        if let Some(i) = state.leases.iter().position(|id| *id == self.id) {
            state.leases.remove(i);
        }
    }
}

/// The whole file at `path`, provided it is exactly the pinned model `id`. The size is checked
/// first, so a wrong file is refused before it is read into memory.
pub(super) fn read_verified(path: &Path, id: ModelId) -> Result<Vec<u8>> {
    let bytes = fs::metadata(path)?.len();
    ensure!(
        bytes == id.bytes(),
        "Model size is wrong; remove and download it again"
    );
    let data = fs::read(path)?;
    verify_digest(id, data.len() as u64, &hex(&Sha256::digest(&data)))?;
    Ok(data)
}

/// Lowercase hex, the form the pinned digests are written in.
fn hex(digest: &[u8]) -> String {
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn verify_digest(id: ModelId, bytes: u64, digest: &str) -> Result<()> {
    ensure!(
        bytes == id.bytes() && digest == id.sha256(),
        "Whisper model integrity check failed; remove and download it again"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;
    use std::time::Instant;

    #[test]
    fn rejects_wrong_size_and_hash() {
        assert!(
            verify_digest(ModelId::Base, ModelId::Base.bytes(), ModelId::Base.sha256()).is_ok()
        );
        assert!(verify_digest(ModelId::Base, 2, ModelId::Base.sha256()).is_err());
        assert!(verify_digest(ModelId::Base, ModelId::Base.bytes(), "corrupt").is_err());
    }

    #[tokio::test]
    async fn active_model_cannot_be_removed_or_replaced() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(ModelId::Tiny.file()), b"not a model").unwrap();
        let manager = ModelManager::default();
        let lease = manager.lease(dir.path(), ModelId::Tiny).unwrap();
        assert!(lease.read_verified().is_err());
        assert!(manager.remove(dir.path(), ModelId::Tiny).is_err());
        assert!(manager.download(dir.path(), ModelId::Tiny).await.is_err());
        drop(lease);
        manager.remove(dir.path(), ModelId::Tiny).unwrap();
    }

    /// E2: a file this session already checked is not hashed again, but one that changed since
    /// is, and is refused.
    #[test]
    fn a_checked_model_is_trusted_until_it_changes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(ModelId::Tiny.file());
        let size = usize::try_from(ModelId::Tiny.bytes()).unwrap();
        let file = File::create(&path).unwrap();
        file.set_len(ModelId::Tiny.bytes()).unwrap();
        drop(file);
        let manager = ModelManager::default();
        let lease = manager.lease(dir.path(), ModelId::Tiny).unwrap();
        // Zeros are not the model: never checked, so refused.
        assert!(lease.read_verified().is_err());
        // As the Vulkan helper's successful load records it.
        let checked = lease.stamp().unwrap();
        lease.verified(checked);
        assert_eq!(lease.read_verified().unwrap().len(), size);
        // Written since: checked again, and refused.
        let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
        file.set_modified(std::time::SystemTime::now() + Duration::from_secs(60))
            .unwrap();
        drop(file);
        assert!(lease.read_verified().is_err());
        // A stamp taken before a change is never recorded.
        lease.verified(checked);
        assert!(lease.read_verified().is_err());
    }

    #[test]
    fn production_downloads_are_pinned_https() {
        let transfer = Transfer::pinned(ModelId::Small);
        assert!(transfer.url.starts_with("https://huggingface.co/"));
        assert!(transfer.url.contains(REVISION));
        assert_eq!(transfer.bytes, ModelId::Small.bytes());
        assert_eq!(transfer.stall, STALL);
        let nano = Transfer::pinned(ModelId::CohereNano);
        assert_eq!(
            nano.url,
            "https://huggingface.co/handy-computer/cohere-transcribe-2.0-nano-gguf/resolve/e964315c3683c5c767418452ccce0819f455ac11/cohere-transcribe-2.0-nano-Q8_0.gguf"
        );
        assert!(Transfer::pinned(ModelId::Cohere).url.contains(COHERE.1));
    }

    #[test]
    fn cohere_models_transcribe_their_fourteen_languages_only() {
        for id in [ModelId::CohereNano, ModelId::Cohere] {
            assert!(id.is_cohere() && !id.translates());
            assert!(id.knows("fr") && id.knows("zh") && !id.knows("sw"));
        }
        assert!(ModelId::Small.knows("sw") && !ModelId::Small.is_cohere());
        assert_eq!(
            serde_json::to_string(&ModelId::CohereNano).unwrap(),
            r#""cohere-nano""#
        );
        assert_eq!(
            serde_json::to_string(&ModelId::Cohere).unwrap(),
            r#""cohere""#
        );
    }

    const PAYLOAD: &[u8] = b"a small stand-in for a model";

    /// What the loopback server sends after the request: a status line and headers, then body
    /// pieces, each optionally preceded by a pause. `hang` keeps the socket open, silent, at
    /// the end — a stalled connection rather than a finished one.
    struct Script {
        head: String,
        body: Vec<(Duration, Vec<u8>)>,
        hang: bool,
    }

    fn ok(body: Vec<(Duration, Vec<u8>)>, length: Option<usize>, hang: bool) -> Script {
        let length = length.map_or(String::new(), |n| format!("Content-Length: {n}\r\n"));
        Script {
            head: format!("HTTP/1.1 200 OK\r\n{length}Connection: close\r\n\r\n"),
            body,
            hang,
        }
    }

    /// A one-request HTTP server on a loopback port. A plain thread, so it keeps answering
    /// while the test's runtime is busy with the client.
    fn serve(script: Script) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 0) && line != "\r\n" {
                line.clear();
            }
            if stream.write_all(script.head.as_bytes()).is_err() {
                return;
            }
            for (pause, piece) in script.body {
                std::thread::sleep(pause);
                if stream
                    .write_all(&piece)
                    .and_then(|()| stream.flush())
                    .is_err()
                {
                    return;
                }
            }
            if script.hang {
                std::thread::sleep(Duration::from_secs(30));
            }
        });
        format!("http://{address}/model.bin")
    }

    fn transfer(url: String) -> Transfer {
        Transfer {
            url,
            bytes: PAYLOAD.len() as u64,
            sha256: hex(&Sha256::digest(PAYLOAD)),
            stall: Duration::from_millis(500),
        }
    }

    /// Everything left in the models folder, sorted.
    fn files(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[tokio::test]
    async fn a_verified_download_is_installed_under_its_final_name_only() {
        let dir = tempfile::tempdir().unwrap();
        let url = serve(ok(
            vec![
                (Duration::ZERO, PAYLOAD[..10].to_vec()),
                (Duration::from_millis(50), PAYLOAD[10..].to_vec()),
            ],
            Some(PAYLOAD.len()),
            false,
        ));
        let manager = ModelManager::default();
        manager
            .download_from(dir.path(), ModelId::Tiny, &transfer(url))
            .await
            .unwrap();
        assert_eq!(files(dir.path()), [ModelId::Tiny.file()]);
        assert_eq!(
            fs::read(dir.path().join(ModelId::Tiny.file())).unwrap(),
            PAYLOAD
        );
        assert!(manager.list(dir.path()).iter().all(|m| !m.downloading));
    }

    /// A model is hundreds of write batches; the stand-in above is less than one. Several
    /// batches, the last one partial, must land whole and in order.
    #[tokio::test]
    async fn a_body_of_several_write_batches_is_installed_whole() {
        let body: Vec<u8> = (0..WRITE_BATCH * 2 + 12_345)
            .map(|i| u8::try_from(i % 251).unwrap())
            .collect();
        let pieces = body
            .chunks(64 * 1024)
            .map(|piece| (Duration::ZERO, piece.to_vec()))
            .collect();
        let dir = tempfile::tempdir().unwrap();
        let large = Transfer {
            url: serve(ok(pieces, Some(body.len()), false)),
            bytes: body.len() as u64,
            sha256: hex(&Sha256::digest(&body)),
            stall: Duration::from_secs(10),
        };
        ModelManager::default()
            .download_from(dir.path(), ModelId::Tiny, &large)
            .await
            .unwrap();
        assert_eq!(files(dir.path()), [ModelId::Tiny.file()]);
        assert!(fs::read(dir.path().join(ModelId::Tiny.file())).unwrap() == body);
    }

    #[tokio::test]
    async fn a_hash_mismatch_installs_nothing_and_leaves_no_partial_file() {
        let dir = tempfile::tempdir().unwrap();
        let mut corrupt = PAYLOAD.to_vec();
        corrupt[0] ^= 1;
        let url = serve(ok(
            vec![(Duration::ZERO, corrupt)],
            Some(PAYLOAD.len()),
            false,
        ));
        let error = ModelManager::default()
            .download_from(dir.path(), ModelId::Tiny, &transfer(url))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("integrity"), "{error:#}");
        assert!(files(dir.path()).is_empty(), "{:?}", files(dir.path()));
    }

    #[tokio::test]
    async fn an_oversized_body_is_refused_with_or_without_a_declared_length() {
        let mut long = PAYLOAD.to_vec();
        long.push(b'!');
        for declared in [Some(long.len()), None] {
            let dir = tempfile::tempdir().unwrap();
            let url = serve(ok(vec![(Duration::ZERO, long.clone())], declared, false));
            let error = ModelManager::default()
                .download_from(dir.path(), ModelId::Tiny, &transfer(url))
                .await
                .unwrap_err();
            assert!(error.to_string().contains("expected size"), "{error:#}");
            assert!(files(dir.path()).is_empty());
        }
    }

    #[tokio::test]
    async fn a_stalled_connection_fails_after_the_stall_timeout_not_a_total_deadline() {
        // Real time, so the 150 ms gaps get a timeout far longer than a busy machine can stretch
        // them to; 500 ms could flake.
        const STALL: Duration = Duration::from_secs(2);
        let stalling = |url| Transfer {
            stall: STALL,
            ..transfer(url)
        };
        let dir = tempfile::tempdir().unwrap();
        // Slower in total than the stall timeout (14 gaps of 150 ms), but never silent for
        // that long.
        let pieces = PAYLOAD
            .chunks(2)
            .map(|piece| (Duration::from_millis(150), piece.to_vec()))
            .collect();
        let url = serve(ok(pieces, Some(PAYLOAD.len()), false));
        let manager = ModelManager::default();
        let started = Instant::now();
        manager
            .download_from(dir.path(), ModelId::Tiny, &stalling(url))
            .await
            .unwrap();
        assert!(started.elapsed() > STALL);

        // Then a server that goes quiet half-way.
        let dir = tempfile::tempdir().unwrap();
        let url = serve(ok(
            vec![(Duration::ZERO, PAYLOAD[..5].to_vec())],
            Some(PAYLOAD.len()),
            true,
        ));
        let error = manager
            .download_from(dir.path(), ModelId::Tiny, &stalling(url))
            .await
            .unwrap_err();
        assert!(
            error.to_string().contains("stopped responding"),
            "{error:#}"
        );
        assert!(files(dir.path()).is_empty());
    }

    #[tokio::test]
    async fn cancelling_a_download_removes_its_partial_file() {
        let dir = tempfile::tempdir().unwrap();
        let url = serve(ok(
            vec![(Duration::ZERO, PAYLOAD[..5].to_vec())],
            Some(PAYLOAD.len()),
            true,
        ));
        let manager = ModelManager::default();
        let mut slow = transfer(url);
        slow.stall = Duration::from_secs(20);
        let download = {
            let manager = manager.clone();
            let dir = dir.path().to_owned();
            tokio::spawn(async move { manager.download_from(&dir, ModelId::Tiny, &slow).await })
        };
        // Wait until the first bytes have arrived, so the cancel lands mid-transfer.
        let deadline = Instant::now() + Duration::from_secs(10);
        while manager
            .list(dir.path())
            .iter()
            .all(|m| m.downloaded_bytes == 0)
        {
            assert!(Instant::now() < deadline, "the download never started");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(files(dir.path()), [ModelId::Tiny.partial()]);
        manager.cancel_download();
        let error = download.await.unwrap().unwrap_err();
        assert!(error.to_string().contains("cancelled"), "{error:#}");
        assert!(files(dir.path()).is_empty());
        assert!(manager.list(dir.path()).iter().all(|m| !m.downloading));
    }

    #[tokio::test]
    async fn a_new_download_clears_what_interrupted_ones_left_behind() {
        let dir = tempfile::tempdir().unwrap();
        for stale in [
            ModelId::Small.partial().as_str(),
            ".tmpA1b2C3",
            ModelId::Base.file(),
            "notes.txt",
        ] {
            fs::write(dir.path().join(stale), b"left over").unwrap();
        }
        // The download itself fails; the clean-up happens regardless.
        let url = serve(Script {
            head: "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                .to_owned(),
            body: Vec::new(),
            hang: false,
        });
        assert!(
            ModelManager::default()
                .download_from(dir.path(), ModelId::Tiny, &transfer(url))
                .await
                .is_err()
        );
        assert_eq!(files(dir.path()), [ModelId::Base.file(), "notes.txt"]);
    }
}
