# Checks before a release

What the automated tests cover of each feature, and what to try by hand in the installed app before a
version goes to the stores. How a feature works is in its user guide. Other checks have a page of
their own: [accessibility](accessibility-checks.md), [audio devices](audio-device-testing.md),
[Whisper](local-engines.md#validation), the
[installed Windows package](packaging-msix.md#verify-under-package-identity),
[macOS](macos.md#test-checklist-a-day-on-a-scaleway-mac) and [Linux](linux.md#first-run-checklist).

## One application

[Capturing one application](application-capture.md).

Automated tests cover mode preservation, missing, unsupported or stale selections, pre-flight
forwarding, selector behaviour and command capability boundaries. Windows tests enumerate
application windows, open a process-loopback client against a silent child process, and verify
process exit and stale creation times. Linux tests play from two programs to a sound server: the one
captured has to be heard whole and alone, and again after a pause, and the capture has to end with it.

Manual acceptance testing (introduced in 1.2.3, issue #27) remains open for full isolation and
device-change behaviour in development, NSIS and MSIX builds. Run the isolation and exit checks
with both local Whisper and a cloud engine, letting Whisper's backlog finish draining after Stop
before inspecting the transcript.

| Scenario | Expected result |
| --- | --- |
| Teams/Zoom plus unrelated media | Only the selected application's process tree is captured |
| Browser with multiple tabs | Scope is explained; verify which tabs share the selected tree |
| Microphone + application | Both meters and captions work; an app failure leaves the mic running |
| App exit and restart | Capture stops; explicit reselection required; transcript preserved |
| Default-output or Bluetooth/dock change | Application scope stays selected; verify capture continuity |
| Minimised app, multiple windows | Selection remains stable; no duplicate entry for one PID |
| No application audio | Silence, without a false disconnection |
| Unsupported Windows | Explanatory message; all-output capture only after explicit selection |
| Demo and rehearsal | Bundled fixture behaviour remains unchanged |

The silent-process smoke test does not replace live isolation checks in Teams, Zoom or browsers.

## Captions in Zoom

[The guide](zoom-captions.md).

Tested in a real meeting on 27 October 2026 on a free (Basic) Zoom account: the caption API token
is available on Basic accounts and captions arrived in Zoom's caption bar. The remaining checks
below are open for recording with the Zoom client version, account type and date:

- [x] Host setup on a Basic (free) account (27 October 2026).
- [ ] Host setup on a licensed account.
- [ ] Start check against a meeting that has not started, one in progress, and an expired link.
- [ ] Attendees on Windows, macOS, mobile and the web client see captions with accents and
      right-to-left scripts intact.
- [ ] Reading pace: how many lines Zoom's caption bar displays and whether 120 characters reads
      comfortably.
- [ ] End-to-end delay from overlay to Zoom's caption bar with local Whisper and a cloud engine.
- [ ] Pause and resume, Stop and Start while sharing, Wi-Fi dropout recovery, and a long meeting.
- [ ] Interaction with Zoom's built-in captions and with another manual captioner.

## Meeting controls and profiles

[The guide](usability.md).

Automated tests cover interim batching without starvation, independent sources, immediate
finalisation, stop cancellation, preference validation, profile round trips and hardware checks,
profile controls, safe placement, the placement remembered per display layout (its signature,
saving, the eight-layout cap and the launch restore), concurrent history renames, search,
keyboard guards and live status classification. Gemini tests cover final/interim
precedence, empty finals and a segment that ends without a final.
German date regressions cover valid and invalid dates, leap years, calendar event handling,
inclusive bounds and filter reset.

Impeccable browser checks on 19 September 2026 used the real components with a temporary
synthetic backend at 1280×800 and 800×600, in French and German and at 200% text scaling:
appearance previews, the Large room preset, profile save/load, history search and title
editing, input statuses, the stop shortcut and the two-source stable overlay at 1000×400. On
20 September, Settings kept identical dialog and tab-bar positions across all four tabs at
1280×800 and in a narrow preview. Browser checks do not exercise native storage, the native
calendar popup, installed MSIX behaviour or cloud services; native mixed-DPI placement,
keyboard operation in the packaged app and a fresh paid provider probe still require release
acceptance.

## Caption layout

[The guide](caption-layout.md).

Repeat this matrix against the current release's x64 and ARM64 MSIX packages. The last recorded
browser and native pass was for 1.2.4 (14 September 2026).

| Check | Expected result |
| --- | --- |
| Clean preferences | Fit window is selected; compact width is hidden. |
| Wider, same height and font | Longer lines use the available width without horizontal clipping. |
| Taller, same width and font | More available recent context is visible; newest words remain visible. |
| Shrink and enlarge again | Oldest words disappear first; retained context returns when space permits. |
| Short turns and long continuous speech | Recent short turns accumulate; long text remains bounded and responsive. |
| Microphone, system, then Both | Each source works alone; simultaneous rows remain labelled and fit together. |
| One source expires | Its row clears; the other source gains the available space. |
| Long words, URLs, punctuation and emoji | No horizontal overflow or broken Unicode in shortened tokens. |
| Caption fonts at 20, 38 and 96px | Text refits after size/typeface changes; no partly clipped lines. |
| The first caption after launch | It is in the chosen font from its first moment, with no row cut off. On a Mac above all, with offline Whisper and a sentence of more than two rows. |
| *Stable reading* after thirty sentences | The rows are whole, and the newest one is at the bottom of the strip. On a Mac above all. |
| Windows scaling | Check 100%, 150%, 200% display scaling and moving between monitors with different DPI. |
| Compact and reset | Width is adjustable only in Compact; switching retains it; reset returns to Fit window. |
| Relaunch | Layout and appearance persist; the fresh session does not resurrect old captions. |
| Placement and locking | Move/resize, Enter, Escape and click-through still work; the move-mode preview stays readable over a white slide (1.6.1); Done in the operator window marks the overlay placed (1.7.0). |
| Placement across launches | Placed on the projector, it reopens there; launched without the projector it opens fully on the laptop, and with the projector reconnected it is back on it. With the laptop at 150% and the projector at 100%, the size is kept, not scaled. No visible jump from the centre at launch. |
| Display changes while running (#137) | With the overlay on the projector, unplug the projector without quitting: within a couple of seconds the overlay is fully on the laptop, and **Move overlay** shows it there, draggable. Plug the projector back in: the overlay returns to its projector placement. Repeat with the overlay hidden (it stays hidden, then shows on the laptop), in move mode (Escape leaves it on the laptop), with a projector to the left of or above the laptop, and by switching Windows projection mode (Win+P: PC screen only, Extend, Second screen only). A running session keeps captioning throughout. |
| The slides keep the keyboard | With slides in full screen and **Use shortcuts while other apps are in front** on, hide the captions with Ctrl+Alt+Shift+O during a session and show them again, twice: the arrow keys and the clicker turn the slides after each press. Again after moving the overlay. |
| Captions on a second display | Turned on with a projector connected, a second overlay is along the bottom of the display the first is not on, without taking the keyboard from a slide show there, and clicks pass through it. With two caption languages, each display can show one of them, and the other way round. **Move second overlay** moves that one only, also between a 150% and a 100% display. Hide and Show apply to both. Unplug its display, also while it is being moved: it is gone, not on the laptop; plug it in: it is back where it was. Turned off, it is gone, and turned on again it is back. |
| Idle and export | Existing fade-out works; full transcript remains available and exports correctly. |
| Stable reading, long session | Past 180 hidden lines the context trims with no visible re-wrap; changing Hide filler words or its word list changes the live turn and new captions only. |
| English and French | Labels, keyboard access and layout choice work in both the rail and settings. |
| Light/dark content | Current text and dimmed history remain readable over slides and video calls. |

The built-in demo provides a free first check. Use live speech for continuous long-turn,
two-source and meeting tests; those use the operator's chosen provider and account.
See [accessibility](accessibility-checks.md#release-checklist-manual-on-windows) and
[the release route](store-updates.md) for the remaining release gates.

## Caption languages

[The guide](language-coverage.md).

### What has been tried

The dated notes record the latest live checks rather than fresh endpoint probes.

- 2026-09-22: Gemini's table rechecked (78 languages, `no`/`nb` on one row; see
  [Gemini API notes](gemini-live-api.md#target-language-catalog)). OpenAI's cookbook still
  lists 13; the configuration probe found no saved key and a rerun with user-assisted
  credentials is pending (see [OpenAI API notes](openai-realtime-api.md#target-language-catalog)).
- 2026-10-04: local ARM64 Whisper fixture inference passed in English with detection and in
  French with an explicit language. That does not establish accuracy in all 99 languages;
  see the [Whisper acceptance plan](local-engines.md#validation).
- 2026-10-21 (updated 2026-12-14): Mistral subtitles moved from Voxtral Realtime 2602 (13 languages) to Realtime 3,
  which Mistral counts at 45 languages and dialects without publishing the list. Realtime 3 now
  receives the operator's optional two-letter ISO 639-1 `language` hint (mapping Whisper's `jw`
  to `jv`, omitted on 2602); see the [Mistral API notes](mistral-realtime-api.md#connection-and-setup).
- 2026-12-21: Mistral subtitles moved to Realtime 3.1, which Mistral counts at 46 languages and
  dialects, again without publishing the list. Not tried live yet.
- 2026-11-11: DeepL Voice added for translation with 42 of DeepL's 48 Voice targets, from
  [DeepL's supported-languages page](https://developers.deepl.com/docs/voice/supported-voice-languages)
  (`sources.deepl` in the catalogue). Not in the catalogue yet: Irish, Maltese, Tagalog, and the
  Canadian French, Latin American Spanish and British English variants. DeepL detects the
  spoken language automatically among the languages it transcribes itself; spoken languages it
  transcribes through a partner are not auto-detected. Real speech through DeepL has not been
  tried yet; see the [DeepL Voice API notes](deepl-voice-api.md).
- 2026-12-23: DeepL Voice completed to all 48 of its translation targets. New for DeepL: British
  English, Canadian French, Filipino (which DeepL calls Tagalog), Irish, Latin American Spanish and
  Maltese. Canadian French and Latin American Spanish left beta on 1 October, per
  [DeepL's changelog](https://developers.deepl.com/docs/resources/roadmap-and-release-notes). None
  of the six has been tried with a key.
- 2026-11-23: OpenAI transcription (`gpt-live-transcribe`) added for subtitles. OpenAI
  publishes no language list for it. The spoken-language selector's choice goes as the one
  entry of `languages` (Whisper's `jw` as ISO `jv`); OpenAI rejects codes it does not support,
  which stops the source with its message, and no code beyond `en` and `fr` has been tried.
  See the [OpenAI transcription notes](openai-transcribe-api.md).
- Tests cover generated catalogue parity, persistence and defaults, search ranking, favourites,
  F2, keyboard controls, unsupported options, history and caption direction. Rust tests
  verify provider memberships and every demo script's packaged WAV.
- Browser checks at 980×660 in English, French and German: the open selector fits the rail,
  pinned Swahili survives the Gemini → OpenAI switch with a disabled reason, and the selected
  value is preserved. Japanese and Arabic preview glyphs render, and Arabic stable reading aligns
  at the right edge with `dir="rtl"`. Reproduce with `/overlay?language=ja` or
  `/overlay?language=ar`; `he`, `fa` and `ur` previews are also available.
- 2026-12-02: Gemini translation moved to Gemini 4 Live Translate (`gemini-4-live-translate`).
  Google's table for it was compared code by code with the app's: the same 78 languages, with
  `no`/`nb` on one row, so nothing changed in the selector (see
  [Gemini API notes](gemini-live-api.md#target-language-catalog)). No live speech has run on the
  new model yet.
- 2026-12-03: Qwen LiveTranslate (`qwen3.8-livetranslate-flash-realtime`) added for translation
  with all 60 of its text-output languages, from
  [Alibaba Cloud's model page](https://www.alibabacloud.com/help/en/model-studio/qwen3-8-livetranslate-flash-realtime)
  (`sources.qwen` in the catalogue). Norwegian goes out as `nb`, mapped from the catalogue's `no`.
  Qwen detects the spoken language. A live check streamed the French rehearsal recording into
  English; no other target has been tried with real speech. See the
  [Qwen LiveTranslate API notes](qwen-livetranslate-api.md).
- **Pending:** real speech into a non-EN/FR target across the cloud translation engines, native
  Narrator announcements and final MSIX checks. Keep #78 open and complete the live code probe and
  real-speech checks before Store submission.

### To try with real speech

1. Save OpenAI and Gemini keys in the app; never put keys in screenshots or test reports.
2. Run the [OpenAI code probe](openai-realtime-api.md#target-language-catalog). Record every
   accepted and rejected code, including all Portuguese and Chinese variants, and regenerate the
   catalogue if its memberships change.
3. In a native development build, choose Live translation → German → Gemini → microphone.
   Start, speak a new English or French sentence, confirm German in the overlay and transcript,
   then Stop. Repeat with OpenAI. Record the input sentence, output and provider/date; a
   fixture or synthetic speech run does not satisfy this check.
4. Choose Japanese, then Arabic on Gemini. Check actual glyph fallback, wrapping and stable
   reading's right-hand start edge for Arabic. Repeat in Fit window and Compact layouts.
   Verify Hebrew/Persian/Urdu direction. The system font fallback must render readable glyphs.
5. At 980×660, check the open selector in English/French/German. Navigate and pin with only
   the keyboard, switch providers with an unsupported target, and confirm Start is blocked.
6. Run Narrator through the combobox; verify active option, selected/disabled state and
   the unsupported reason. Complete the existing packaged accessibility checklist.

## Transcript export

[The guide](transcript-export.md).

Automated tests cover cancelled saves and quits, captions arriving while the dialog is open,
atomic replacement and failed-write clean-up, format persistence, untimed recovery, overlapping
sources, session restarts, escaping and durations past 24 hours. For Word they cover the pairing of
two languages, right-to-left text, characters the file format does not allow, and the package's
parts. On 23 December 2026 sample documents in one, two and three columns also passed a check
against the Word schema and opened correctly in LibreOffice; they have not been opened in Word.

Native manual checks (issue #26, introduced in 1.2.3) remain part of release verification for
development, NSIS and Store MSIX builds:

- Save each format to a chosen folder, including paths with accents and spaces.
- Reopen Save As and restart the app; confirm the last successful folder is remembered.
- Pick an existing filename, decline overwriting, then overwrite on a second attempt.
- Cancel from both the toolbar and the quit prompt; confirm nothing is written and the app stays
  open.
- Try an unwritable destination; confirm the previous file and unsaved indicator survive.
- With history off and a local model far behind (Large v3 Turbo on the processor, say), quit during
  speech. After about eight seconds the question says how much sound is left. **Cancel** lets it finish;
  **Save and close** opens the dialog within a few seconds, and the file has every line on screen.
- Open exported SRT and WebVTT files in a subtitle player and check two-source captions.
- Open a Word export in Word, of one language and of two with the original speech.

## Transcript history

[The guide](transcript-history.md).

Automated tests cover opt-in behaviour, progressive writes, raw text preservation, separate
session timelines, trailing partials, duration finalisation, restart readback, atomic replacement,
interrupted writes, retry, corruption, deletion races, path validation, operator-only permissions
and History UI actions.

Native release checks run the built-in demo with history enabled, restart the packaged app, reopen
two sessions, export and delete one, and confirm the other survives — plus ending a disposable demo
run abruptly to verify its last saved snapshot.
