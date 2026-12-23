# Kalamu parity checklist

Tracks transcription, local-runtime and reliability improvements compared between Live
Translation and its sibling project [Kalamu](https://github.com/fmadore/Kalamu) (see
[issue #364](https://github.com/fmadore/Live-translation/issues/364)). Items are adopted only
where they fit continuous live captioning.

## Adopted in Live Translation

### High priority

- **Resumable model downloads & free-space check** (`src-tauri/src/whisper/models.rs`,
  `docs/local-whisper.md`): keep `.part` files on cancel or network drop, resume via HTTP
  `Range` requests with SHA-256 verification and single automatic restart on bad ranges or
  corrupted partials, clean stale `.part`/`.tmp*` files, and require remaining bytes + 256 MiB
  free space before starting (`error.whisperNoSpace`).
- **Speech joined across pauses inside a window** (`src-tauri/src/whisper/vad.rs`,
  `reconcile.rs`, `pipeline.rs`): extract every Silero speech stretch with a 0.2 s margin, join
  stretches with 0.1 s silence gaps (`Speech::join`), and map decoded segment timestamps back to
  real session time via `Speech::original_ms`.
- **Keep computer and display awake during active sessions** (`src-tauri/src/awake.rs`,
  `session/mod.rs`): RAII sleep-inhibition guard held by `ActiveSession` and released on stop or
  exit (`PowerCreateRequest`/`PowerSetRequest` on Windows, `IOPMAssertionCreateWithName` on
  macOS, `systemd-inhibit` on Linux).

### Medium priority

- **Mistral spoken-language hint** (`src-tauri/src/mistral/`, `src/lib/providers.ts`,
  `LanguageStep.svelte`): send optional two-letter ISO 639-1 `language` on Realtime 3 (mapping
  Whisper's `jw` to `jv`, omitting three-letter `haw` and omitting on Realtime 2602).
- **Real provider usage in the cost meter** (`src-tauri/src/types.rs`, `realtime/`, `gemini/`,
  `mistral/`, `src/lib/billing.ts`, `sessionStatus.ts`): parse Mistral `transcription.done`
  `usage.prompt_audio_seconds`, emit `usage` events, and feed `ledgerCost` (and the spending
  guard) with real cost for the time each report covers plus time estimates for the rest. Gemini's
  `usageMetadata` was read this way too until it proved unclear
  [what it counts](gemini-live-api.md#what-the-token-counts-mean).
- **180 s idle local model cache** (`src-tauri/src/whisper/backend.rs`, `session/mod.rs`,
  `commands.rs`): park healthy loaded Whisper/Cohere models (and their helper processes) for up
  to 180 seconds after Stop while releasing the file lease, reusing them on quick restarts and
  evicting before re-download, removal or quit.
- **Unix helper cleanup & macOS Metal exit release** (`src-tauri/src/whisper/helper.rs`,
  `lifecycle.rs`, `lib.rs`): `PR_SET_PDEATHSIG` on Linux, active helper PID tracking and
  `end_all_helpers()` on exit, and bounded stop + cache clear on `RunEvent::Exit` so Metal
  contexts release cleanly before process teardown.
- **Honour HTTP `Retry-After` at handshake & REST prepare** (`src-tauri/src/realtime/policy.rs`,
  `deepl/session.rs`): parse numeric `Retry-After` on HTTP 429/503 responses (capped at 300 s,
  +1 s margin + per-connection jitter) before reconnecting.
- **Gemini Transcribe detected `languageCode`** (`src-tauri/src/gemini/transcribe.rs`,
  `types.rs`, `LiveRail.svelte`, `LiveTurns.svelte`, `TranscriptLog.svelte`, overlay): normalize
  reported BCP-47 locales (`fr-FR` → `fr`, `cmn-Hans-CN` → `zh`, `ar-EG` → `ar`), display the
  detected language in the live rail's Auto chip, and drive caption `lang` and RTL direction.

## Deferred or intentionally not adopted

- **Optional AGC / gain boost on quiet microphones**: unmeasured on live room mics; risk of
  boosting room noise or speaker bleed.
- **Quietest-100 ms window boundary search**: unmeasured against Live Translation's existing
  overlap reconciler and Silero `Speech::join`.
- **Make-before-break Gemini socket handover at `goAway`**: current drain + 7 s handover backlog
  (`HANDOVER_BACKLOG = 70`) already prevents lost words; dual-socket handover remains a future
  option if handover latency becomes noticeable.
- **Nemotron + Cohere dual-engine local stack**: Cohere Transcribe 2 (`transcribe-helper`) and
  Whisper already cover fast 14-language and broad 99-language offline transcription.
- **Hardware GPU speed benchmarks**: left out until measured directly on target machines.
