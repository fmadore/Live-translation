# Live Translation & Subtitles 2.5.0

Adds an optional **StoreKit 2 tip jar** to the Mac App Store build
([#203](https://github.com/fmadore/Live-translation/issues/203),
[#406](https://github.com/fmadore/Live-translation/pull/406)), brings consistent toolbar styling to
the compact transcript export-format selector, adds a five-second macOS System Audio Recording
stall hint, and refreshes the Mac App Store screenshots and French/German listings
([#407](https://github.com/fmadore/Live-translation/pull/407)). Saved setups, profiles and
transcripts carry over unchanged.

## Optional StoreKit 2 tip jar (Mac App Store)

- **Three voluntary consumable tips.** In the Mac App Store build only, **Settings → App → Support
  development** (and the idle start-screen footer link **Leave a tip…**, hidden while a session
  runs) offers Small, Medium and Large tips processed strictly by Apple via StoreKit 2
  (`StoreKitBridge.swift` / `src-tauri/src/tips.rs`). Every feature stays free; tips unlock
  nothing, never interrupt a session, and hide silently when offline or when purchases are
  restricted ([#406](https://github.com/fmadore/Live-translation/pull/406)).
- **Direct builds unchanged.** Windows, Linux and the notarised macOS disk image keep the existing
  optional Buy Me a Coffee link and do not link StoreKit.
- **Verified live on TestFlight.** Build 33 (`app-store.yml` run `50811677430`) loaded all three
  products from Apple's servers (`$1.99` / `$4.99` / `$9.99`) and completed a Sandbox purchase on
  macOS 27.2 on 21 December 2026.

## Interface and macOS reliability

- **Consistent transcript export-format dropdown.** The compact export-format selector
  (`Markdown (.md)`, `Plain text (.txt)`, `SubRip (.srt)`, `WebVTT (.vtt)`) now shares the custom
  `<Select compact>` styling with the Copy-window dropdown (`Last 10 minutes`) and toolbar buttons,
  fixing the smaller native WebKit popup pill on macOS
  ([#407](https://github.com/fmadore/Live-translation/pull/407)).
- **Five-second macOS System Audio Recording stall hint.** When macOS withholds the System Audio
  Recording prompt and leaves `AudioDeviceStart` waiting in `coreaudiod`, a five-second watchdog
  (`start_tap_with_stall_hint`) now emits silenced meter events so the interface immediately names
  *System Settings → Privacy & Security → Screen & System Audio Recording* instead of sitting on
  *Listening…* ([#407](https://github.com/fmadore/Live-translation/pull/407)).
- **Refreshed Mac App Store screenshots and listings.** Ten Light-theme 1280 × 800 screenshots
  captured from the sandboxed Apple silicon build, a full ten-step Mac tour on the
  [public website](https://live-translation.frederickmadore.com/), and complete English, French and
  German Mac App Store listings in
  [mac-app-store.md](https://github.com/fmadore/Live-translation/blob/main/docs/mac-app-store.md).

## Under the surface

- New operator-only `list_tips` and `purchase_tip` commands and `tip-completed` event
  (`src-tauri/src/tips.rs`, `src-tauri/macos/StoreKitBridge.swift`), which do nothing outside the
  sandboxed Mac App Store build: the app checks for the sandbox as it runs.
- The [privacy policy](https://live-translation.frederickmadore.com/privacy.html) was updated
  (effective 21 December 2026) to document that optional Mac App Store tips are processed by Apple
  through StoreKit with no developer receipt server or analytics. Windows/MSIX capabilities and
  App Sandbox entitlements are unchanged.
- Not tried before release: Windows (x64/ARM64) and Linux live runs beyond CI builds, unit tests
  and Edge computed-style snapshots; macOS sandboxed StoreKit 2 tip jar, Cohere helper, Whisper
  Metal, single-app capture, export and compact dropdown were verified live on Apple silicon
  (macOS 27.2).

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_2.5.0.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v2.5.0/Live.Translation_2.5.0.msixbundle),
  with native x64 and ARM64 packages at version **2.5.0.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** install from the
  [Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754) (once 2.5.0
  passes review), via Homebrew (`brew install --cask fmadore/tap/live-translation`), or download
  `Live.Translation_2.5.0_aarch64.dmg`, signed with the developer's Developer ID and notarised by
  Apple.
- **Linux, x64:** `Live.Translation_2.5.0_amd64.deb`,
  `Live.Translation_2.5.0_x86_64.rpm` or `Live.Translation_2.5.0_amd64.AppImage` (unsigned);
  [installing](https://live-translation.frederickmadore.com/linux.html#installing).

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-250-handoff)
and [Mac App Store notes](https://github.com/fmadore/Live-translation/blob/main/docs/mac-app-store.md)
record the package checks and the Store submission steps.
