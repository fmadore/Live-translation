# Microsoft Store submission

What the Microsoft Store asks of the app, and how to check that a package meets it. Which version the
Store has, and since when, is in [Releases](release-notes.md#published-releases). A submission follows
[the release route](store-updates.md), with the [text to paste](store-listing.md) and the
[screens of Partner Center](partner-center-walkthrough.md).

The English, French and German listings are live. The Store's page gives English as the only supported
language, because the package's manifest declared `en-us` alone up to 2.6.0; 2.7.0 declares
the three.

Two choices made for earlier versions still shape every submission:

- **The support link** (1.11.0): an optional Buy Me a Coffee link that unlocks nothing. Its Product
  declaration stays ticked and the certification notes explain it
  ([walkthrough](partner-center-walkthrough.md#product-declarations-the-support-link)).
- **Captions in Zoom** (1.12.0): the first feature that can send caption text to a third party the
  user names, so the privacy policy has a Zoom section, the certification notes a paragraph, and
  each description a trademark line.

## Product and certification approach

Whisper gives real local speech recognition without an account or API key: the user downloads
a verified multilingual model once, then captions microphone or system audio offline, in the
spoken language or translated into English. Processor or graphics-processor speed, model choice
and language affect latency and accuracy. Optional cloud translation and subtitles
need the user's provider account, key and network connection, with possible usage charges.
Every localized description discloses these dependencies at the start.

New installations open on **Whisper**, with Base and automatic language detection selected.
The user chooses Download Base and then Start; no download or capture starts automatically.
Existing saved setups are preserved on upgrade. The English/French scripted demo remains a
setup-free way to check the overlay and export flow, and must always be labelled as a demo,
never as speech recognition.

1.0.3 failed certification because Start Subtitles did not work on the review device. 1.0.5
removed Windows AI Speech/ML and the Windows speech recognizer, and introduced the demo. Whisper
(1.6.0) is a different implementation, so those failures do not describe it.

Since 1.7.0, Whisper is built for AVX2 on x64 and for dot-product instructions on ARM64, and
checks the processor before any of its code runs. On an x64 processor without AVX2, such as
some budget Celeron and Pentium Silver PCs, Whisper is listed as unavailable with the reason, and
a selected Whisper, including the first-launch default, becomes the built-in demo. A clean
install on a reviewer's PC therefore always opens on something that starts. The listing
requirements and certification notes say so; see
[processor requirements](local-engines.md#processor-requirements).

Review the current [Microsoft Store policies](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies)
when submitting: metadata must describe dependencies and costs accurately, advertised features
must work on supported devices, and reviewers need a usable test path. The certification notes
provide Whisper setup and the demo fallback. Resolve the access needed to test cloud features
before submission; a passing local check does not imply certification.

## Store identity (assigned)

| Manifest element | Value |
| --- | --- |
| `Package/Identity/Name` | `49346FMadore.LiveTranslationSubtitles` |
| `Package/Identity/Publisher` | `CN=5D0ECC96-3998-452E-B7E9-29BE9B576F86` |
| `Package/Properties/PublisherDisplayName` | `FMadore` |

| Store value | Value |
| --- | --- |
| Package Family Name | `49346FMadore.LiveTranslationSubtitles_6yxybgjxsxtpc` |
| Product ID | `9PFB8LR3RR9X` |
| Store URL | <https://apps.microsoft.com/detail/9PFB8LR3RR9X> |

## Acceptance checklist

- [ ] Manifests and lockfiles agree on the version; both MSIX manifests and the combined bundle
  report it, with a last segment of 0, and the assigned identity, and both packages carry the
  wave-to-words icon assets introduced in 1.6.1.
- [ ] The taskbar, Start and Alt+Tab show the installed app's icon without a plate, with the
  taskbar in the dark and the light theme; each package carries `resources.pri` and the
  [icon variants](packaging-msix.md#icon-variants-and-resourcespri).
- [ ] Both signed native packages are installed and exercised on their target hardware.
- [ ] Clean-install Whisper model download, verification, cancellation/removal and offline
  restart work without API keys. Test English and French; record non-Latin language checks.
- [ ] First launch selects Whisper / Base / automatic detection without starting a download
  or audio capture. An upgrade preserves an existing cloud or scripted-demo selection. On an
  x64 PC without AVX2, if one is available, Whisper is listed as unavailable and the demo is
  selected.
- [ ] Whisper translation into English with Small works offline on x64 and ARM64; any caption
  language but English is refused, and Large v3 Turbo is not offered for translation.
- [ ] From 1.13.0: the package carries `whisper-vulkan.exe` beside the app and
  `models/ggml-silero-v5.1.2.bin`; on a PC with a usable graphics processor the log names it
  (`Whisper model loaded device=vulkan: …`), and with *Use the graphics processor* off it says
  `cpu`. A quiet room produces no invented captions; Large v3 Turbo downloads and transcribes.
- [ ] From 2.7.0 (ARM64 only): the ARM64 package carries `whisper-npu.exe` beside the app and all
  13 files under `npu-runtime/` (the eight ONNX Runtime + Qualcomm QNN runtime binaries plus
  `Qualcomm_LICENSE.pdf` and the four upstream licence/notice files). On a Snapdragon X laptop with
  a Hexagon NPU, Tiny, Base and Small download Qualcomm AI Hub's verified NPU archives alongside
  the GGML file and decode on the NPU (`Latest session: NPU (Qualcomm Hexagon NPU)`); turning
  *Use the graphics processor* off or picking Large v3 Turbo runs on the processor without loading
  QNN. Partner Center's **Copyright and trademark info**, **Additional license terms**, and each
  description's closing line include Qualcomm's AI Stack License disclosure and trademark notices.
- [ ] From 1.13.0: the first session or rehearsal with each cloud provider asks before audio is
  sent, with Cancel in focus, once per provider; Whisper and the demo are never asked about.
  Names and terms reach Gemini subtitles and Whisper.
- [ ] From 1.14.0: a free DeepL key (ending in `:fx`) is refused when saved, with its own
  sentence; with a key from a paid DeepL API plan, a DeepL translation session captions real
  speech (or the submission goes ahead with DeepL untested and labelled experimental, by the
  maintainer's decision). With both sources in a 160 px overlay strip, each row shows a line.
- [ ] From 1.15.0: the Store package shows no new-version question or notice and sends nothing
  to GitHub (read with a proxy). The system-wide keys, once turned on, pause and show or hide
  the overlay over full-screen PowerPoint, only while a session runs, and the refusal line
  appears when another app holds a combination. The spending guard pauses an idle cloud session
  and warns once; Add marker and Find work on the Transcript tab, with Ctrl+F keeping
  WebView2's own find bar shut; the overlay notice replaces the captions and clears. With both
  sources and two caption languages in the default strip, all four rows show a line.
- [ ] From 2.0.0: the package carries `transcribe-helper.exe`, and Cohere Nano downloads and
  transcribes offline.
- [ ] From 2.4.0: Dictate copies plain text on Stop & copy and leaves the overlay, Zoom and the
  transcript untouched; after a lost microphone, *Stop and retry* carries on the dictation (2.6.0).
- [ ] From 2.6.0: a disabled Start shows what it waits for; Export opens over the running
  transcript and saves; two speakers in two caption languages are each named once on the overlay; a
  Bluetooth headset connected during a session does not end it.
- [ ] Real microphone, system and application capture work; a failed source preserves captions.
- [ ] Whisper Pause admits no new audio; the existing backlog can finish. Stop drains; confirmed
  discard shows the incomplete-transcript notice. Export after completion contains the tail.
- [ ] Cloud transcription and translation work with suitable credentials, including a
  non-EN/FR target, two targets, original speech where supplied, and Pause/Resume. Mistral
  subtitles on Voxtral Realtime 3.1 start with a names-and-terms list, and close lines at the
  speaker's turn ends rather than mid-sentence.
- [ ] The Transcript tab shows the whole session during a run; Copy writes each time window as
  plain text, during a session and after Stop.
- [ ] Settings › App › Theme: Light, Dark, and System while Windows' app mode is switched;
  the title bar follows an explicit choice; a light desktop never shows a dark first frame; a
  contrast theme still takes over. The caption overlay and its move toolbar look the same in
  every theme.
- [ ] Alt+F4 while placing the overlay hides it, the toggle and the tray say so, and Show
  overlay brings it back; an API key with a space or an invisible character is refused when
  saved.
- [ ] Overlay move mode under package identity: drag, edge resize, nudge, Snap to bottom and
  Escape's undo, now that they run through the overlay's own commands.
- [ ] System audio with local Whisper running keeps up without gaps; System audio and the
  microphone list no applications until One application is chosen.
- [ ] The support link in Settings › App and at the foot of the start screen opens
  `https://buymeacoffee.com/fmadore` in the default browser under package identity, not in a
  window of the app, and is not shown during a session; the operator window does not scroll as
  a whole with the names-and-terms list shown.
- [ ] Partner Center: the Product declaration for purchases outside the Microsoft Store
  commerce system is ticked, and the certification notes explain the support link (Store
  Policy 10.8.2).
- [ ] Scripted demo starts with no hardware, network or credentials, in English and French.
- [ ] Overlay placement, its restore across launches and mixed-DPI displays, all reading
  modes, RTL text, filler list, profiles and shortcuts pass the
  [layout](release-checks.md#caption-layout) and [accessibility](accessibility-checks.md) checks.
- [ ] Text/Markdown/SRT/VTT export, history, recovery, quit prompts and tray behaviour work under package identity.
- [ ] Windows App Certification Kit passes on the final packages.
- [ ] EN/FR/DE copy, final-package screenshots and the public privacy policy match this version.

What could not be tried goes in the roadmap's
[open verification](https://github.com/fmadore/Live-translation/blob/main/ROADMAP.md#open-verification).
Previous release checks are historical evidence, not sign-off for new binaries.

## Package identity and signing

The Store signs accepted packages. Local testing needs signed inner MSIX packages and a
trusted matching certificate; signing only the outer bundle is insufficient. Follow
[MSIX packaging](packaging-msix.md) and use a test account/machine if a Store-signed install
would conflict. Do not remove an existing Store installation or its data as a build step.
