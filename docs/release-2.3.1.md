# Live Translation & Subtitles 2.3.1

Reliability fixes from an audit of 2.3.0: local captions that could stop on Linux, words
and times lost around pauses, device recovery, switching engines mid-session, and the running
cost. No new feature, permission or data flow
([#380](https://github.com/fmadore/Live-translation/pull/380)).

## Offline captions

- **Linux helpers stay alive.** Whisper on a graphics processor and Cohere run in helper
  processes that Linux could end after about ten seconds, with the app still captioning. They now
  live as long as the app, and still end with it
  ([#369](https://github.com/fmadore/Live-translation/issues/369)).
- **No lost last words.** A short final sentence timed at the very end of a passage ("Ça va ?
  Oui") was dropped; it is now kept. Caption times no longer stretch across the silence cut out
  between two sentences, so SRT and WebVTT exports follow the speech
  ([#371](https://github.com/fmadore/Live-translation/issues/371)).
- **Each source keeps its own model.** Switching one source to another engine loads the model you
  chose, refuses an engine that cannot write the caption language, and leaves nothing running when
  it fails or is discarded ([#375](https://github.com/fmadore/Live-translation/issues/375)).
  Removing or downloading a model can no longer collide with a session starting on it
  ([#373](https://github.com/fmadore/Live-translation/issues/373)).

## Audio devices and the overlay

- **Device recovery.** A default microphone that the system names but does not list no longer makes
  the app reopen it every few seconds. When a playback device cannot be recovered on Windows, the
  app releases it before trying again and shows the real reason
  ([#372](https://github.com/fmadore/Live-translation/issues/372)).
- **Overlay on Windows.** Changes to click-through, focus and always-on-top are made one at a
  time, so quick changes cannot leave the overlay catching clicks
  ([#377](https://github.com/fmadore/Live-translation/issues/377)).
- **Keep-awake on Linux.** The hold ends with the session and leaves no process behind
  ([#374](https://github.com/fmadore/Live-translation/issues/374)).

## Cloud engines

- **Running cost.** Usage reported by Gemini or Mistral replaces the estimate only for the time it
  covers, so a stretch that ended without a report keeps its estimate. Mistral's last report is
  waited for, briefly, when you pause or stop in a quiet room
  ([#370](https://github.com/fmadore/Live-translation/issues/370)).
- **Pause and Stop.** OpenAI subtitles no longer take up to four seconds to pause or stop when
  nothing is being said, and a resume during a reconnection no longer skips the wait before the
  next attempt ([#376](https://github.com/fmadore/Live-translation/issues/376)).
- **Detected languages.** Pashto, Yiddish and older or regional language codes are laid out right
  to left, and a code the system does not know is shown as it is
  ([#378](https://github.com/fmadore/Live-translation/issues/378)).

## Under the surface

- Documentation, configuration and dead code from the same audit
  ([#379](https://github.com/fmadore/Live-translation/issues/379)).
- No command, capability, CSP or network recipient is added: the
  [14 December 2026 privacy policy](https://live-translation.frederickmadore.com/privacy.html)
  stands.
- Not tried before release: a live Mistral session paused in a quiet room, a Bluetooth headset
  connected mid-session on real hardware, and these fixes on a Mac beyond the automated build and
  tests.

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_2.3.1.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v2.3.1/Live.Translation_2.3.1.msixbundle),
  with native x64 and ARM64 packages at version **2.3.1.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** `Live.Translation_2.3.1_aarch64.dmg`, signed with the
  developer's Developer ID and notarised by Apple.
- **Linux, x64:** `Live.Translation_2.3.1_amd64.deb`,
  `Live.Translation_2.3.1_x86_64.rpm` or `Live.Translation_2.3.1_amd64.AppImage` (unsigned);
  [installing](https://live-translation.frederickmadore.com/linux.html#installing).

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-231-handoff)
records the package checks and the remaining Store steps.
