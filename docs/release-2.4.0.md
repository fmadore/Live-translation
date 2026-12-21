# Live Translation & Subtitles 2.4.0

Adds **quick dictation to clipboard** with any local or cloud engine, automatic **Homebrew cask**
updates for macOS releases, and the live **Mac App Store** listing and badge across the README and
website ([#400](https://github.com/fmadore/Live-translation/pull/400),
[#404](https://github.com/fmadore/Live-translation/pull/404)). Saved setups, profiles and
transcripts carry over unchanged.

## Quick dictation to clipboard

- **Dictate into any app via the clipboard.** A Store-safe **Dictate** button
  (`Ctrl+Shift+D` on Windows/Linux, `⇧⌘D` on macOS) beside **Rehearse** captures the microphone
  using your chosen local engine (Whisper or Cohere Transcribe 2) or cloud engine — including live
  translation into another language — and writes clean plain text to the system clipboard on
  **Stop & copy** ([#404](https://github.com/fmadore/Live-translation/pull/404)).
- **Private and isolated from meetings.** Dictation routes captions only to the operator window so
  dictated text never appears on the presentation overlay, never goes to Zoom captions, and leaves
  your meeting transcript, history and crash recovery untouched.
- **Store-safe clipboard write.** Uses a new operator-only `write_clipboard` command backed by
  `arboard` 3.7.0 (text-only features, no synthetic typing, no keyboard hook and no Accessibility
  permission), so copying works reliably even if you switch straight to the target application while
  final words finish draining. Localised in English, French and German, with macOS `⌘V` wording.

## macOS distribution and Mac App Store

- **Live on the Mac App Store.** Version 1.16.0 passed App Review and is now live on the
  [Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754). The README
  and [public website](https://live-translation.frederickmadore.com/) now carry the Mac App Store
  badge and link, and [mac-app-store.md](https://github.com/fmadore/Live-translation/blob/main/docs/mac-app-store.md)
  has refreshed 2.4.0 listing text, What's new and review notes for the next Mac App Store update
  (bringing every release from 1.17.0 through 2.4.0 to Mac App Store users).
- **Homebrew cask automation.** The release workflow now includes a `homebrew` job that computes the
  published macOS disk image's SHA-256 and updates `Casks/live-translation.rb` in
  [`fmadore/homebrew-tap`](https://github.com/fmadore/homebrew-tap) so
  `brew install --cask fmadore/tap/live-translation` and `brew upgrade` track new releases
  automatically ([#400](https://github.com/fmadore/Live-translation/pull/400)).

## Under the surface

- Routine Cargo, npm dev and GitHub Actions (`taiki-e/install-action` 2.91.2) dependency updates
  ([#401](https://github.com/fmadore/Live-translation/pull/401),
  [#402](https://github.com/fmadore/Live-translation/pull/402),
  [#403](https://github.com/fmadore/Live-translation/pull/403)).
- No new network recipient, MSIX capability, App Sandbox entitlement or product declaration is
  added: the [14 December 2026 privacy policy](https://live-translation.frederickmadore.com/privacy.html)
  stands.
- Not tried before release: live hardware verification of quick dictation on a Mac (direct and Mac
  App Store sandboxed builds) and native Linux desktops beyond CI builds, unit tests and headless
  starts, and a first live tag run of `release.yml`'s `homebrew` job.

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_2.4.0.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v2.4.0/Live.Translation_2.4.0.msixbundle),
  with native x64 and ARM64 packages at version **2.4.0.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** install from the
  [Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754) (once 2.4.0
  passes review), via Homebrew (`brew install --cask fmadore/tap/live-translation`), or download
  `Live.Translation_2.4.0_aarch64.dmg`, signed with the developer's Developer ID and notarised by
  Apple.
- **Linux, x64:** `Live.Translation_2.4.0_amd64.deb`,
  `Live.Translation_2.4.0_x86_64.rpm` or `Live.Translation_2.4.0_amd64.AppImage` (unsigned);
  [installing](https://live-translation.frederickmadore.com/linux.html#installing).

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-240-handoff)
and [Mac App Store notes](https://github.com/fmadore/Live-translation/blob/main/docs/mac-app-store.md)
record the package checks and the Store submission steps.
