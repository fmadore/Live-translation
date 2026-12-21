# App review and refactoring roadmap — 21 December 2026

Scope: a review of `main` at `3ee35b2` (v2.5.0), and the plan for the work it led to on
`claude/lucid-mayer-s14jp7`. Items the [16 November](app-review-2026-11-16.md) and earlier reviews
fixed or declined are not repeated. This file is also the tracker: each item carries its status.

**How it was done:** four reviewers read the Rust providers, the audio, session and Whisper code,
the Rust shell with CI, and the interface. The orchestrating pass rechecked the main findings in
the source, reproduced the provider defects with throwaway tests against the loopback server, and
drove the operator window in Chromium through the style suite's fake core, in both themes, three
languages and up to 225% text.

**Checked before the work** (Linux): `cargo fmt`, Clippy and 689 Rust tests; 1,309 interface tests
(95% of lines); the overflow, overlay and theme specs (151) in Chromium rather than Edge.

**Not checked:** nothing ran on Windows or on a Mac, and no provider was called.

**Status:** every item is done except A8 and C7, which were dropped for the reasons their rows
give, and E5, which needs a Mac. *Done* means changed, with tests, on Linux: see
[what is left to try](#left-to-try).

## Summary

The structure is sound and needs no rewrite. What matters: a microphone retried during dictation
started a meeting whose captions were dropped (B1); at 150% text the live captions sat below the
window (C1); a provider's transient error left the source showing Running for up to 16 seconds
while audio was dropped (A1); OpenAI subtitles merged sentences (A2); and a Mac quit from the Dock
lost an unsaved transcript (E4). The refactorings are the ones that rule these out by design, or
that stop the same logic from being written twice.

## Order of work

1. **Dictation and sessions** (A1–A7, B1–B6): wrong or lost captions come first.
2. **Interface and speed** (C, D): what an operator sees in every session.
3. **Shell, audio and local engines** (E, F): failures that are rarer or on one system.
4. **Structure** (A8–A11, E10–E12, F6–F9): after the fixes, so that their tests cover the move.
5. **CI** (G).

## A. Sessions and providers

| ID | Finding | Severity | Where | Status |
| --- | --- | --- | --- | --- |
| A1 | A retryable `error` event, a dead path or a send timeout only logged: the source showed Running through the whole backoff (up to 16 s), then Reconnecting without a reason. Each brief Running also restarted the 30 s wait for the offline Whisper offer. Reproduced. | High | `realtime/mod.rs`, `wire.rs`, `sourceFallback.svelte.ts` | Done |
| A2 | OpenAI subtitles: speech heard since the last commit held a finished sentence open, so sentences merged while the speaker went on. Came with the drain fix of #338. Reproduced. | High | `openai/transcribe.rs` | Done |
| A3 | Qwen: `Throttling.RateQuota`, `.BurstRate` and `.Concurrency` ended the source; only a bare `Throttling` was retried. Reproduced. | Medium | `realtime/wire.rs` | Done |
| A4 | A socket dropped during setup, without a Close frame, never counted towards the five failures that end a source. Reproduced. | Medium | `realtime/socket.rs` | Done |
| A5 | Gemini Live Translate: a drain ended at the first finished sentence, losing what followed, and otherwise always waited out its four seconds. | Medium | `gemini/client.rs`, `realtime/socket.rs` | Done |
| A6 | DeepL: audio still waiting in the paced replay was discarded by a Stop, a Pause or another handover. | Low | `realtime/socket.rs` | Done |
| A7 | The two caption languages of one source reconnected at the same moment. | Low | `realtime/policy.rs` | Done |
| A8 | One `connected` hook resets a provider's per-connection state, in place of a different event in each client. | Refactor | `realtime/`, all clients | Not done: it would add code to every client and fix nothing |
| A9 | One audio-frame builder for the seven clients. | Refactor | `realtime/`, all clients | Done |
| A10 | One loopback mechanism for the provider tests, in place of three. | Refactor | `deepl/`, `qwen/`, `openai/` | Done |
| A11 | Usage from seconds and an hourly rate is written once, and the rates in Rust and in `providers.ts` are held together by the contract test. | Refactor | `mistral/`, `openai/`, `contract.test.ts` | Done |

## B. Dictation

| ID | Finding | Severity | Where | Status |
| --- | --- | --- | --- | --- |
| B1 | "Stop and retry" after a microphone failure during dictation started a full session with the meeting's options, whose captions reached neither the transcript, the history nor the recovery copy. Reproduced. | High | `+page.svelte`, `launchController.svelte.ts` | Done |
| B2 | A final caption that arrived just after Stop's answer was left out of the clipboard. Reproduced. | Medium | `+page.svelte`, `dictationController.svelte.ts` | Done |
| B3 | Quitting while dictating could lose the text without a question. | Medium | `quit.ts`, `quitController.svelte.ts` | Done |
| B4 | A dictation that failed to start also said that nothing was heard. Reproduced. | Low | `+page.svelte` | Done |
| B5 | Cancel waited for local Whisper to transcribe a backlog that was then thrown away. | Low | `+page.svelte` | Done |
| B6 | Each run has a kind (live, rehearsal, dictation), set when it starts and cleared when it ends, in place of two sticky flags. | Refactor | `launchController.svelte.ts` | Done |

## C. Interface

| ID | Finding | Status |
| --- | --- | --- |
| C1 | Stacked (150% text in the default window), a running session put the locked setup first: the captions began 1,282 px down an 820 px window. The stage comes first while a session runs. | Done |
| C2 | History: three full-width buttons left two lines for the transcript, and the session titles were centred over left-aligned text. | Done |
| C3 | Transcript toolbar: it wrapped at the default size and separated the format from Save as…. | Done |
| C4 | The recovery preference and its explanation took room under the captions for the whole session; it is in Settings already. | Done |
| C5 | The system-audio hint showed while only the room microphone was chosen. | Done |
| C6 | The line under the toolbar stayed green while the session was in error. | Done |
| C7 | Reading tab: hints in body text rather than the muted hint style. | Not a fault: the rule in the component is already the hint style |
| C8 | Tip jar: its live region was `display: none` while empty, so a thank-you could go unspoken. | Done |
| C9 | Focus fell to the page after Cancel in dictation, saving or replacing a key, showing or clearing a notice, removing a preset, dismissing a dictation and buying a tip. | Done |
| C10 | A source continued with offline Whisper never said that the graphics processor had failed: the listener was mounted after the event. | Done |
| C11 | Home page: the hero shows a waveform rather than captions over a slide. | Done |

## D. Speed

Measured in Chromium with 4,000 logged lines, per finished caption.

| ID | Finding | Status |
| --- | --- | --- |
| D1 | Every row of the transcript was rebuilt for each finished caption: 38 ms with three lines to a speaker's turn, 92 ms with one. Keeping unchanged rows measured 11 and 26 ms in a prototype. | Done |
| D2 | Each opening of the History tab read, sent and decoded every saved session again. | Done |
| D3 | The history reader laid out every line of a long session at once. | Done |

Not worth changing: the resampler, the spool, the level meters, the overlay, and the recovery
copy's whole-file rewrite (4 ms at 5,000 lines).

## E. Shell

| ID | Finding | Severity | Where | Status |
| --- | --- | --- | --- | --- |
| E1 | A keychain that was locked, or that refused, read as "no key saved". | Medium | `secrets.rs` | Done |
| E2 | An application closed before Start or a test gave a generic error with English detail. | Medium | `commands.rs`, `audio/applications.rs` | Done |
| E3 | macOS: Settings… and Quit in the application menu were always in English. | Low | `lifecycle.rs` | Done |
| E4 | macOS: Quit from the Dock, a log-out or a restart ended the app without asking about an unsaved transcript. | High | `lifecycle.rs` | Done, to try on a Mac |
| E5 | macOS: with displays at different scales, the overlay's saved place is read in the wrong units. | Medium | `placement.rs` | Open: needs a Mac with two displays |
| E6 | An empty App Store tip list left nothing in the log. | Low | `tips.rs` | Done |
| E7 | A tip finished at launch could be announced before the window listened. | Low | `tips.rs`, `lib.rs` | Done |
| E8 | Linux (X11): dictated text could leave the clipboard when the app quit. | Low | `clipboard.rs` | Done |
| E9 | Three documents name an `appstore` Cargo feature that does not exist: the check is made at run time. | Docs | `docs/` | Done |
| E10 | A test that the Swift bridge and `tips.rs` agree on symbols, status codes and JSON keys. | Test | `tips.rs` | Done |
| E11 | One helper for the 26 blocking commands. | Refactor | `commands.rs`, `history.rs`, `recovery.rs`, `update.rs` | Done |
| E12 | Exit cleanup and the tip callbacks written once. | Refactor | `lifecycle.rs`, `lib.rs`, `tips.rs` | Done |

## F. Audio and local engines

| ID | Finding | Severity | Where | Status |
| --- | --- | --- | --- | --- |
| F1 | Linux: the device watcher stopped for good when the sound server restarted, or if it was not up at launch. | Medium | `audio/devices.rs` | Done |
| F2 | Reporting where Whisper decodes waited for the window being decoded, on an async worker. | Low | `whisper/backend.rs` | Done |
| F3 | A failure the Vulkan helper answered lost its cause ("out of device memory"). | Low | `whisper/helper.rs` | Done |
| F4 | A caught panic in the macOS tap silenced it for good; a refused `systemd-inhibit` was not logged; the Whisper spool used `/tmp`, which is memory on several distributions. | Low | `audio/tap.rs`, `awake.rs`, `whisper/spool.rs` | Done |
| F5 | macOS: a tapped output that changes rate mid-session is not noticed. | Medium | `audio/tap.rs` | Done, to try on a Mac |
| F6 | One capture supervisor for the open, wait and reopen logic written twice, which gives system audio on macOS and Linux the recovery Windows has. The ground for [#386](https://github.com/fmadore/Live-translation/issues/386). | Refactor | `audio/` | Done |
| F7 | `loopback.rs` split by system. | Refactor | `audio/` | Done |
| F8 | The two local helpers share one serve loop. | Refactor | `helper-common/` | Done |
| F9 | Small leftovers: names of files and functions that moved, a duplicated `hex` and `truncate`. | Refactor | several | Done |

## G. CI

| ID | Finding | Status |
| --- | --- | --- |
| G1 | `app-store.yml` imported the store's signing identities before the third-party build ran; they are imported after it. | Done |
| G2 | A pull request that changes nothing Rust reads skips the four Rust lanes. | Done |
| G3 | The macOS and Linux test builds run for changes to `vite.config.js` and `tsconfig.json`, and not for tests alone. | Done |
| G4 | Formatting, lint, knip and the audit run on one Node version rather than three. | Done |

## Added during the work

Mistral released Voxtral Realtime 3.1 on 21 December 2026, and the subtitles moved to it
([notes](mistral-realtime-api.md)). The other engines' models and prices were read again the same
day on Google's, OpenAI's and Alibaba's pages: the pinned models are still current, none has a
shutdown date, and the listed rates hold. DeepL's changelog could not be read.

## Left to try

- **On a Mac:** Quit in the Dock and a log-out with something to lose (E4), the translated
  application menu (E3), an output that changes its sample rate during a session (F5), one
  unplugged and plugged in again (F6), and tips in the sandboxed build (E7). The steps are in
  [the macOS checklist](macos.md).
- **On Windows:** a Bluetooth headset that connects during a session (F6), and an application
  closed just before Start (E2).
- **With a provider key:** Voxtral 3.1
  ([what to check](mistral-realtime-api.md#live-check-pending-on-31)), and the last sentence of a
  Gemini Live Translate session when it is stopped in mid-speech (A5).
- **In Edge:** the style snapshots were updated from the difference between two Chromium runs. CI
  compares them in Edge on the pull request.

## Open issues

- [#203](https://github.com/fmadore/Live-translation/issues/203): C8, E6 and E7 come before the tips
  are submitted for review.
- [#386](https://github.com/fmadore/Live-translation/issues/386): after F6.
- [#314](https://github.com/fmadore/Live-translation/issues/314) stays ahead of
  [#392](https://github.com/fmadore/Live-translation/issues/392).
- [#250](https://github.com/fmadore/Live-translation/issues/250) and
  [#390](https://github.com/fmadore/Live-translation/issues/390) are one decision, after the Soniox
  test. [#247](https://github.com/fmadore/Live-translation/issues/247) waits for a first live DeepL
  session. [#391](https://github.com/fmadore/Live-translation/issues/391) and
  [#393](https://github.com/fmadore/Live-translation/issues/393) are unchanged.
