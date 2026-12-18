# Live Translation & Subtitles 2.3.2

Reliability and housekeeping fixes since 2.3.1: mid-session device-loss recovery banners, Zoom
echo filtering, accurate OpenAI subtitle usage metering, stable history durations, quiet Linux
`whisper.cpp` logging, a shared Rust crate for the local helpers, and Node 26 support. No new
feature, permission or data flow
([#394](https://github.com/fmadore/Live-translation/pull/394),
[#397](https://github.com/fmadore/Live-translation/pull/397),
[#398](https://github.com/fmadore/Live-translation/pull/398)).

## Audio recovery and live status

- **Recovery banner for every lost source.** Closing a captured application, disconnecting a
  playback output or losing a microphone mid-session now shows the recovery banner so you can
  restart or fall back cleanly instead of sitting in silence
  ([#394](https://github.com/fmadore/Live-translation/pull/394)).
- **Consistent missing-output errors.** A saved playback output that is absent at Start is now
  reported as a disconnected output on Windows, macOS and Linux alike
  ([#394](https://github.com/fmadore/Live-translation/pull/394),
  [#386](https://github.com/fmadore/Live-translation/issues/386)).
- **Reconnecting status cleared.** Once every active track recovers from a drop, the reconnecting
  status message clears cleanly
  ([#397](https://github.com/fmadore/Live-translation/pull/397)).

## Zoom, OpenAI subtitles and history

- **Zoom echo suppression.** When capturing both the room microphone and remote audio over
  loudspeakers while sharing captions to Zoom, echoes picked up by the room microphone are kept out
  of Zoom ([#394](https://github.com/fmadore/Live-translation/pull/394)).
- **OpenAI subtitle metering.** OpenAI subtitles (`gpt-live-transcribe`) now meter usage by the
  audio duration each completion bills
  ([#394](https://github.com/fmadore/Live-translation/pull/394)).
- **History durations.** A saved history entry's duration stops advancing once its session has
  ended ([#394](https://github.com/fmadore/Live-translation/pull/394)).

## Offline engines, helpers and under the surface

- **Quiet `whisper.cpp` logging.** Both the in-process Whisper/VAD path and `whisper-vulkan` now
  install `whisper_rs::install_logging_hooks()` (routed through `tracing` in the core and silenced
  in the Vulkan helper), stopping `whisper.cpp` progress lines from flooding the Linux desktop
  journal ([#389](https://github.com/fmadore/Live-translation/issues/389),
  [#398](https://github.com/fmadore/Live-translation/pull/398)).
- **Shared helper crate and Greek-only semicolon rule.** Extracted `src-tauri/helper-common`
  (`protocol`, `verify`, `sentence`) shared by `live-translation`, `whisper-vulkan` and
  `transcribe-helper`, renamed `whisper/gpu.rs` to `whisper/helper.rs`, and scoped ASCII `;` as a
  sentence ender to Greek text so Latin semicolons do not split Cohere Transcribe sentences
  ([#387](https://github.com/fmadore/Live-translation/issues/387),
  [#398](https://github.com/fmadore/Live-translation/pull/398)).
- **Node 26 and documentation housekeeping.** Added Node 26 to `engines.node` and CI, silenced
  Node 25+ `localStorage` warnings in Vitest
  ([#388](https://github.com/fmadore/Live-translation/issues/388)), updated Cohere Transcribe
  references (`CITATION.cff`, `SECURITY.md`, `README.md`, `docs/index.html`, macOS Cohere build
  notes, `docs/soniox-realtime-api.md`, `ROADMAP.md`), and merged routine dependency updates
  ([#381](https://github.com/fmadore/Live-translation/pull/381),
  [#382](https://github.com/fmadore/Live-translation/pull/382),
  [#385](https://github.com/fmadore/Live-translation/pull/385),
  [#395](https://github.com/fmadore/Live-translation/pull/395),
  [#396](https://github.com/fmadore/Live-translation/pull/396),
  [#398](https://github.com/fmadore/Live-translation/pull/398)).
- No command, capability, CSP or network recipient is added: the
  [14 December 2026 privacy policy](https://live-translation.frederickmadore.com/privacy.html)
  stands.
- Not tried before release: live hardware verification of these fixes on a Mac or a native Linux
  desktop beyond CI builds, tests and headless launches, nor a live OpenAI subtitles session on a
  paid key.

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_2.3.2.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v2.3.2/Live.Translation_2.3.2.msixbundle),
  with native x64 and ARM64 packages at version **2.3.2.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** `Live.Translation_2.3.2_aarch64.dmg`, signed with the
  developer's Developer ID and notarised by Apple.
- **Linux, x64:** `Live.Translation_2.3.2_amd64.deb`,
  `Live.Translation_2.3.2_x86_64.rpm` or `Live.Translation_2.3.2_amd64.AppImage` (unsigned);
  [installing](https://live-translation.frederickmadore.com/linux.html#installing).

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-232-handoff)
records the package checks and the remaining Store steps.
