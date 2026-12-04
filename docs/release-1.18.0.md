# Live Translation & Subtitles 1.18.0

Qwen LiveTranslate joins the translation engines: live captions in 60 languages, Asian languages
among them, through Alibaba Cloud Model Studio with your own key.

## Qwen LiveTranslate

- **A fifth translation engine.** Under Live translation, step 04 (**Engine**) now offers
  **Qwen LiveTranslate**, Alibaba Cloud's `qwen3.8-livetranslate-flash-realtime`, beside Gemini,
  OpenAI, DeepL and offline Whisper
  ([#302](https://github.com/fmadore/Live-translation/issues/302),
  [#303](https://github.com/fmadore/Live-translation/pull/303)). It writes text captions in
  60 languages, including Chinese, Cantonese, Japanese, Korean, Thai, Vietnamese, Indonesian,
  Malay, Filipino, Hindi, Bengali and Urdu, and detects the spoken language on its own: pick
  only the caption language.
- **Your own Model Studio key, Singapore region.** Create the key in the Singapore console of an
  Alibaba Cloud International account and save it in the pre-flight checklist; it is kept in
  Windows Credential Manager (the Keychain on a Mac). The app connects only to the Singapore
  endpoint, `dashscope-intl.aliyuncs.com`, so a key from another region is refused. The
  [setup guide](https://live-translation.frederickmadore.com/qwen-livetranslate.html) has the
  steps.
- **About $0.30 to $0.51 an hour.** Qwen bills audio in and text out by the token, and its
  server skips silence; a live check on 3 December 2026 measured $0.51 an hour for non-stop
  speech. The cost estimate counts $0.41 an hour, between the two.
- **Captions in sentences.** A caption line ends with its sentence, or after about a second of
  silence, so Qwen's short bursts read as sentences rather than one growing paragraph. A
  sentence followed by a pause is shown once, and a session no longer ends on a line repeating
  the whole original speech untranslated
  ([#304](https://github.com/fmadore/Live-translation/pull/304)).
- **What works with it.** The original speech can show under the translation, as with Gemini
  and OpenAI; the **Names and terms** list is sent to Qwen to keep names and acronyms
  consistent; a second caption language opens a second Qwen session per audio source; Captions
  in Zoom can send its captions; and if Qwen stops mid-session (a refused key, exhausted quota or
  a lost connection), the app offers to continue with offline Whisper. Qwen has no
  same-language subtitles mode.
- **Asked first.** Before the first session with Qwen, the app asks once whether to send audio
  to Alibaba Cloud, as it does for every provider.

## Privacy

The [privacy policy](https://live-translation.frederickmadore.com/privacy.html), effective
3 December 2026, names Alibaba Cloud Model Studio (Singapore) as a recipient: with Qwen, the
audio of the chosen sources, the caption language and any names and terms go to Alibaba Cloud
under your own key. Nothing changes for the other engines.

## Under the surface

- The names-and-terms and filler-word lists share one component, so they behave alike.
- No new capability or CSP change: Qwen is called from the Rust core like every provider, and
  its key never reaches the interface.

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_1.18.0.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v1.18.0/Live.Translation_1.18.0.msixbundle),
  with native x64 and ARM64 packages at version **1.18.0.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** `Live.Translation_1.18.0_aarch64.dmg`, signed with the
  developer's Developer ID and notarised by Apple. Qwen has not yet been tried in the Mac app.

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-1180-handoff)
records the package checks and the remaining Store steps.
