# Live Translation & Subtitles 1.17.0

A text size of its own for the operator window, and a reminder about loudspeakers before a
session that captures both the microphone and the system audio.

## Text size

- **Settings › App › Text size** makes the operator window's text larger or smaller: 90, 100
  (the default), 115, 130 or 150%. On Windows it applies on top of the system's own text size
  (*Settings › Accessibility › Text size*), up to 225% in all, so the window can be enlarged
  without changing every other app. On a Mac, where the window had no way to grow its text,
  it is now the setting that does it. The spacing around the text grows with it, and the
  layout is checked at the window's minimum size from 90 to 225%
  ([#283](https://github.com/fmadore/Live-translation/issues/283)).
- The caption overlay is not affected: its captions keep their own size, set for the room
  under the overlay's appearance.

## Pre-flight: loudspeakers with both sources

- With **Both** sources, a call played through the room's loudspeakers reaches the room
  microphone too, and every line from the remote speaker was captioned twice. The setting that
  leaves out that copy, *Leave out the call heard by the room mic*, has existed since 1.13.0 but
  is off by default and sat only in the source step. The pre-flight checklist now has a
  **Loudspeakers?** row under Both, with a **Leave out the call** button that turns the same
  setting on or off ([#284](https://github.com/fmadore/Live-translation/pull/284)).
- It is a reminder, not a check: the app cannot tell headphones from loudspeakers, so it never
  blocks Start. With headphones, leave it off. On, finished microphone lines reach the
  transcript a few seconds later while the call is sounding. The
  [meeting controls guide](https://fmadore.github.io/Live-translation/usability.html) explains
  when to use it.

## Under the surface

- The release workflow builds the Whisper graphics-processor helper once per architecture
  instead of twice, and publishes only once all six assets are attached
  ([#245](https://github.com/fmadore/Live-translation/issues/245),
  [#293](https://github.com/fmadore/Live-translation/pull/293)).
- Dependency updates: Tauri 2.12 patch releases, Svelte 5.59, SvelteKit 3.4, `keyring-core` 1.1
  (the library behind the keys kept in Credential Manager and the Keychain) and Rust 1.100.1.

No command, event, error id, capability or CSP changes. Nothing new is sent anywhere, and the
[privacy policy](https://fmadore.github.io/Live-translation/privacy.html) is unchanged.

Everything in [1.16.1](https://github.com/fmadore/Live-translation/releases/tag/v1.16.1) and
[1.16.0](https://github.com/fmadore/Live-translation/releases/tag/v1.16.0) is included.

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_1.17.0.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v1.17.0/Live.Translation_1.17.0.msixbundle),
  with native x64 and ARM64 packages at version **1.17.0.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** `Live.Translation_1.17.0_aarch64.dmg`, signed with the
  developer's Developer ID and notarised by Apple.

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-1170-handoff)
records the package checks and the remaining Store steps.
