# Gemini Live API

Two Gemini models share one `BidiGenerateContent` socket and one API key. For subtitles without a
cloud connection, see [local Whisper](local-whisper.md).

| Model | Status | Mode it serves |
| --- | --- | --- |
| `gemini-4-live-translate` | Stable | Translated captions |
| `gemini-transcribe-live-1` | Stable | Same-language subtitles |

Live Translate re-verified 11 December 2026 against Google's
[Gemini 4 Live Translate model page](https://aistudio.google.com/docs/models/gemini-4-live-translate)
and [Live translation guide](https://aistudio.google.com/docs/live-api/live-translate)
(the `ai.google.dev` guides now redirect to `aistudio.google.com/docs`). `gemini-4-live-translate`
is stable and replaces `gemini-3.5-live-translate-preview` as a drop-in upgrade: same endpoint,
setup, audio format and target languages, token prices unchanged ($3.50 / $21.00 per million,
about $0.0368 a minute), and Google says it roughly halves the wait before the first
translation. Verified live on 11 December 2026 (`gemini::client::live_probe`): first translated
output arrived in 1.7–2.0 s, `setup.systemInstruction` carried names and terms cleanly, and
continuous speech dropped no words mid-stream.

Transcribe re-verified 10 December 2026 against Google's
[Gemini Transcribe Live 1 model page](https://aistudio.google.com/docs/models/gemini-transcribe-live-1)
and the [Live transcription guide](https://aistudio.google.com/docs/live-api/live-transcribe), after the
[10 December 2026 announcement](https://blog.google/innovation-and-ai/models-and-research/gemini-models/gemini-transcribe-1/).
`gemini-transcribe-live-1` is stable and replaces `gemini-3.5-transcribe-live`, which Google
now calls previous-generation (still listed, no shutdown date), as a drop-in upgrade: same
endpoint, setup message, audio frame and server messages; only the model string changes.
Google reports lower latency, better accuracy on noisy and 8 kHz telephone audio, short replies
and spelled-out codes. It is cheaper: $2.50 per million audio tokens in (about $0.0038 a
minute) and $15.00 per million text tokens out (about $0.0026 a minute), against $3.50 and
$21.00, so $0.23–0.38 an hour instead of $0.30–0.54. The probes ran on it on 11 December
2026 ([results](#re-verifying-against-the-live-endpoint)); repeat them before an event.

**Free keys** (terms read 23 December 2026). A key whose project has no active billing account is an
"unpaid service" in [Google's terms](https://aistudio.google.com/docs/terms): Google uses what is
sent and returned to improve its products, human reviewers may read it, and nothing sensitive,
confidential or personal should be sent. In the EEA, Switzerland and the United Kingdom the terms of
the paid service apply to free keys too, without any of that. The consent dialog, the home page and
the [privacy policy](privacy.md#third-party-processing) say so. **Open question, for Google:** the
same terms allow "only Paid Services when making API Clients available to users in the European
Economic Area, Switzerland, or the United Kingdom". They do not say whether that covers an app in
which each user enters a key of their own.

## Gemini 4 Live Translate

### Connection and audio

```text
wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent?key=<API_KEY>
```

- Model: `gemini-4-live-translate`, sent as `models/...` in setup.
- Input: mono PCM16 LE at 16 kHz, base64 in `realtimeInput.audio`.
- Output modality: `AUDIO`. The app discards model audio and displays
  `outputTranscription`; this can still incur audio-output charges.

### Setup

```json
{
  "setup": {
    "model": "models/gemini-4-live-translate",
    "systemInstruction": {
      "parts": [
        {
          "text": "Use these exact spellings for names, institutions, acronyms, and terms when they appear in the speech. Output only the translation with no commentary or explanations:\nIWAC\nUniversité Joseph Ki-Zerbo"
        }
      ]
    },
    "generationConfig": {
      "responseModalities": ["AUDIO"],
      "translationConfig": {
        "targetLanguageCode": "en",
        "echoTargetLanguage": true
      }
    },
    "inputAudioTranscription": {},
    "outputAudioTranscription": {}
  }
}
```

The SDKs flatten both levels into one `LiveConnectConfig`, but on the wire they are distinct:

- `systemInstruction`, `inputAudioTranscription` and `outputAudioTranscription` are fields of
  `BidiGenerateContentSetup` itself ([Live API reference](https://ai.google.dev/api/live)).
  Nested under `generationConfig`, they make the server reject the whole session with
  `Unknown name "inputAudioTranscription" at 'setup.generation_config': Cannot find field.`
- `systemInstruction` is optional and omitted when the **Names and terms** list is empty. It is
  setup-time only on `gemini-4-live-translate`, and the app sends the first 100 entries
  (`glossary::SHORT_LIST_TERMS`) to stay safely inside the model's 16,384-token context window.
  **Live check, 11 December 2026** (`gemini::client::live_probe`, issue #348): setup accepted both
  100 and 1,000 entries; a French clip with proper nouns and acronyms improved from *"Iwak"* /
  *"Joseph Kizerbo University"* without `systemInstruction` to *"IWAC"* / *"Université Joseph
  Ki-Zerbo"* with it, with zero commentary, 1.7–2.0 s first-output latency, and
  `echoTargetLanguage: true` intact on a bilingual French + English stream.
- `translationConfig` *is* a `generationConfig` field, and is Gemini Developer API only —
  the SDKs raise on it in Enterprise/Vertex mode.

Both placements are pinned by `python-genai`'s converter tests (`tests/live/test_live.py`:
`test_bidi_setup_to_api_with_input_transcription`,
`test_bidi_setup_to_api_with_translation_config`). Older revisions used
`realtimeInput.mediaChunks`; that shape is not used here.

### Streaming and events

```json
{
  "realtimeInput": {
    "audio": {
      "mimeType": "audio/pcm;rate=16000",
      "data": "<base64 PCM16>"
    }
  }
}
```

- `serverContent.inputTranscription.text` is source-language monitor text.
- `serverContent.outputTranscription.text` is translated caption text.
- `echoTargetLanguage` stays enabled so speech already in the target language still appears
  in the caption stream; this is essential for bilingual meetings.
- `gemini-4-live-translate` streams continuous ~1 s translation deltas without emitting
  `serverContent.turnComplete` during speech (verified live 11 December 2026), so the client
  closes a caption line whenever a translation delta ends a sentence (`ends_sentence`) and sets a
  2.5 s idle safety-net timer (`finalize_after`) for unpunctuated pauses, while still honouring
  `turnComplete` whenever the server sends one. When the deltas keep ending inside sentences, the
  runner closes a long line between two of them
  ([architecture](architecture.md#provider-contracts)).
- `goAway` triggers an immediate planned reconnect. Google documents continuous 60-minute
  sessions for `gemini-4-live-translate` (against [the ten-minute cap](#the-ten-minute-cap) for
  live transcription), and a 120-second client inactivity timeout (`1008`, not reset by WebSocket
  pings); both Gemini clients send 100 ms of silence after 60 quiet seconds and treat a `1008`
  inactivity close as retryable.
- System audio on Windows stops arriving when nothing plays. After a second of that the client
  sends `audioStreamEnd`, which Google's Live API guide asks for "when the audio stream is paused
  for more than a second" to flush cached audio; audio may follow at any time. Before 23 December
  2026 it sent nothing, and the end of the last sentence waited for more speech or the keepalive.
- A transient provider `error` reconnects with backoff; any other ends the source with a status the
  operator sees.

### Closing

Pause and Stop send `{"realtimeInput":{"audioStreamEnd":true}}`, then drain until a
`turnComplete`, or until the translation has been still for 1.5 seconds with no source text
waiting for its own (at most four seconds), before closing — unless no turn is open
and nothing has been captioned for three seconds, when they close at once. Closing at once, as the
client did through 1.6.1, discards whatever translation of the last one to three seconds of
speech is still in flight. **Live check, 11 December 2026** (`continuous_speech_turn_boundaries`,
issue #281): streaming 42 s of continuous English speech (twice with no silence between) into
`gemini-4-live-translate` translated continuously with ~1 s deltas and dropped no words mid-stream;
unlike Transcribe Live, `gemini-4-live-translate` did not emit `turnComplete` frames during
continuous speech or on `audioStreamEnd: true`, so client-side Hybrid VAD pause cuts are kept on
Transcribe Live only. The close drain remains safe: any `error` or close ends it quietly and the
accumulated turn is still finalized.

## Gemini Transcribe Live 1

Same endpoint, audio frame and key; a subtitle engine rather than a translator, so the setup
message and transcription fields differ.

### Setup

```json
{
  "setup": {
    "model": "models/gemini-transcribe-live-1",
    "generationConfig": {
      "responseModalities": ["TEXT"]
    },
    "inputAudioTranscription": {
      "languageCodes": [],
      "mode": "VERBATIM"
    }
  }
}
```

- `responseModalities: ["TEXT"]` separates the transcription pipeline from a live agent: no
  generated audio to discard, no output sidecar to read.
- `inputAudioTranscription` is a `BidiGenerateContentSetup` field here too, and carries
  configuration rather than being an empty marker.
- `languageCodes: []` enables automatic language identification across utterances, including
  code-switching — the right default for a bilingual room. Google says Transcribe Live 1
  recognises **88 languages**, but the guide's table, introduced with "including", still lists
  the same **83 distinct BCP-47 codes and 77 distinct languages** as for 3.5 once locale
  variants collapse (`en-US`/`en-GB`/`en-IN`, `bn-BD`/`bn-IN`, …), checked 10 December 2026.
  Automatic detection may cover the five languages the table does not name; a language hint
  can only name one it does.
- A chosen spoken language goes in `languageCodes` instead; see
  [the spoken-language hint](#the-spoken-language-hint).
- `mode: "VERBATIM"`, Google's default, returns a literal transcript, one final per speech
  segment, punctuated and cased, fillers and false starts included; the overlay's
  [Hide filler words](caption-layout.md#hide-filler-words) filter takes the fillers out on
  screen. Through 1.15.0 the app sent `SMART`, which cleans the text up but is a dictation
  mode; see [why VERBATIM](#why-verbatim-not-smart). Google's Gemini 3.8 Live models
  ([15 September 2026 announcement](https://blog.google/innovation-and-ai/technology/developers-tools/build-real-time-voice-applications-gemini-audio/))
  are conversational audio models, not replacements for this integration.
- `customVocabulary` carries the setup's **Names and terms** list, inside
  `inputAudioTranscription` beside `languageCodes`, and is left out when the list is empty.
  Google documents up to 1,000 terms (the guide for 3.5 put the best results at up to 100;
  the Transcribe Live 1 guide no longer says so), and the app's list holds and sends that many
  (see [the glossary limits](mistral-realtime-api.md#glossary)). The guide says nothing
  about changing it mid-session, so the app sends it once, in the setup message.
  `transcribe::live_probe` sends two terms, which proves the server accepts the field where the
  client puts it, not how much it helps. Translated captions (`gemini-4-live-translate`) now also
  receive the first 100 entries via `setup.systemInstruction` (see [Setup](#setup), issue #348).

### The spoken-language hint

When a start request carries a spoken language (`StartOptions.spokenLanguage`, issue #249), the
core sends it as `languageCodes`, to steady recognition of short sentences; with none it sends
`[]` and the model detects the language. The
[guide](https://ai.google.dev/gemini-api/docs/live-api/live-transcribe) (read 23 November 2026)
asks for BCP-47 codes "to bias recognition toward specific languages" and lists them by locale
(`fr-FR`, `cmn-Hans-CN`), while the app's spoken-language list (`src/lib/whisperLanguages.json`)
names languages as Whisper does (`fr`, `zh`). `gemini::transcribe::language_codes` maps one onto
the other:

- Only codes from Google's table are sent. A language the table lists under several locales
  gets all of them: `en` → `en-US`, `en-GB`, `en-IN`; `es` → `es-419`, `es-US` (the guide's
  example `es-ES` is not in its table); `pt` → `pt-BR`, `pt-PT`; `bn` and `pa` likewise.
- Whisper's `jw` is Javanese, `jv-ID`; Tagalog (`tl`) is sent as Filipino, `fil-PH`; Norwegian
  (`no`) is Bokmål, `nb-NO`, and Nynorsk has no row; Arabic has one row, Egyptian `ar-EG`.
- 71 of Whisper's 99 languages map. A start with one of the other 28 (Tamil, Urdu, Yoruba,
  Welsh, …) is refused rather than quietly left to automatic detection. Six table rows have no
  Whisper language: Aromanian, Cantonese, Cebuano, Kabuverdianu, Kyrgyz and Oriya.
- `spoken_languages_map_onto_googles_table` pins the table and the mapping, and checks that the
  interface's list (`src/lib/geminiTranscribeLanguages.json`) holds the same 71.

Step 03 of the setup shows Whisper's spoken-language picker for Gemini Transcribe too, with
automatic detection first and only those 71 languages. Both engines share one choice: a language
Whisper knows and Gemini does not stays saved for Whisper, the Gemini picker shows automatic
detection, and that is what the run sends (`spokenLanguageFor` in `providers.ts`, used by the
picker, the running rail and `sessionController.ts`).

**Live check, 23 November 2026** (`transcribe::live_probe`):

- `every_spoken_language_hint_is_accepted` set up a session, without audio, for each of the 71
  code lists: every one was accepted. So were `fr`, `es-ES` and `xx-XX`, which the client never
  sends: **the server does not check the codes at setup**, so acceptance proves the field's
  place, not the codes' validity.
- `the_french_recording_under_a_right_and_a_wrong_hint` streamed the French rehearsal recording
  under `fr-FR`, then under the English codes. Both came back as the same French text, word for
  word; the English hint neither translated it nor garbled it. On twenty seconds of clear speech
  the hint is a bias, not a constraint. What a wrong hint does to a short sentence, where it
  should matter most, was not tried. Both runs returned the whole recording as one finalized
  segment.

**Live check pending:** a real session with the hint, including a short sentence under a wrong
one, before it is advertised.

### Streaming and events

The audio frame is the one live translate uses — 16 kHz mono PCM16 LE, base64 in
`realtimeInput.audio`, 100 ms chunks.

- `serverContent.interimInputTranscription.text` is a speculative partial hypothesis, revised
  as the speaker talks.
- `serverContent.inputTranscription.text` is the finalized, authoritative transcript for one
  speech segment, emitted when the speaker pauses.
- `voiceActivity` (`ACTIVITY_START`, `ACTIVITY_END`), beside an empty `serverContent`, brackets
  each segment. The guide does not mention it.

**Both describe the same segment, so each replaces the caption buffer rather than extending
it.** Live translate appends `inputTranscription` deltas; doing so here would repeat every
revised hypothesis on screen. One finalized segment becomes one transcript line.

### A segment can end without a final

On 23 November 2026, in both VERBATIM runs of the three-passage stream below, the second segment
of the English passage ended (`ACTIVITY_END`) with no `inputTranscription` at all. Its interim
text stayed pending, the next segment's first interim replaced it, and the words were lost. The
client now makes that interim text the segment's caption on `ACTIVITY_END`. A final that still
arrives for it, before the next `ACTIVITY_START` or interim, is not captioned a second time.
`client_tests::verbatim_segments_are_captioned_one_by_one_and_none_is_lost` replays the
recording, and `a_late_final_for_a_stranded_segment_is_not_captioned_twice` covers the late
final, which has not been seen on the wire. When the final comes first, as it does for every
other segment, `ACTIVITY_END` finds nothing pending and does nothing.

The runner can close a line in the middle of its segment as well, when no text has come for three
seconds: after a stall of the network, or when only the final is late. The server says all of a
segment each time, so through 2.6.0 the words then came a second time, alone or with what followed
them. The client now remembers what the segment has in closed lines and captions only the rest
(`a_segment_closed_in_the_middle_is_not_captioned_twice`).

### Why VERBATIM, not SMART

The [guide](https://ai.google.dev/gemini-api/docs/live-api/live-transcribe) says that in SMART
mode `input_transcription` "returns the cumulative, cleaned, and formatted transcript for the
session so far", and that SMART turns on voice editing: the server keeps the text and applies
spoken instructions ("delete that", "make it more professional") to all of it. Through 1.15.0
the client took each final for its own segment, so every caption after the first repeated the
session before it.

`live_probe::smart_finals_across_three_passages` showed it on 23 November 2026, streaming the
French recording, six seconds of silence, the English one, silence, and the French one again.
Four finals came back, each starting with the whole of the one before, and:

- **The repeated passage disappeared.** It was shown as interim text, then dropped from the
  final as a repetition.
- **Spoken edits would apply.** A speaker saying "delete that" edits the text instead of being
  captioned.
- **Finals came late, and later as the session went on:** about 15 seconds after the first
  passage ended and about 30 seconds after the audio ended, against about 2.5 and 8 seconds in
  VERBATIM on the same stream (both measured against the server's own audio offsets). Even the
  `voiceActivity` frames were held back.

The maintainer chose VERBATIM. Its finals are segments, so the client captions each as it comes
and keeps no memory of earlier ones: a segment that opens with the previous one's words keeps
them (`a_segment_sharing_its_first_word_with_the_last_keeps_it`).

**Live check, 23 November 2026** (`captions_across_three_passages_as_the_app_shows_them`, the
production client through the real session runner): five captions, in order: the French
passage; "This is a rehearsal recording for the live caption system."; the stranded segment,
from its interim text ("speaker is presenting to an audience … Captions appear a"); the rest of
the English passage; and the French passage again, whole. Each came within about a second of
its passage's audio, except the last, three seconds after the audio stopped. The stranded
caption has what its interim text had: it misses the segment's first word ("A") and stops at
"Captions appear a", so "moment after the words" reached no caption. Before the fix the whole
segment was lost.

When a message carries both, the finalized text wins. An empty final or a segment close with no
final retracts the speculative caption rather than keeping it as speech, and the front end
discards the pending empty turn (regression-tested). The
local [Hide filler words](caption-layout.md#hide-filler-words) filter is separate.

`{"realtimeInput":{"audioStreamEnd":true}}` is sent on close so a last segment can still
arrive during the shared runner's drain window. The drain ends on the authoritative final that
follows it, rather than always waiting out the four-second window. The server sends no
acknowledgement when there is nothing left to flush, so a close with no turn open and nothing
captioned for three seconds skips the wait altogether.

### What the wire does that the guide does not mention

Found with `live_probe` (below) against the real endpoint on 27 August 2026:

- **Replies arrive as WebSocket _binary_ frames carrying UTF-8 JSON.** The guide's browser
  sample hides the difference; a client matching only text frames has setup accepted and then
  hears nothing. `realtime/socket.rs` decodes `Message::Binary` — check this first if a session
  ever appears to hang.
- **`generationComplete` closes a segment**, not the `turnComplete` the translate path sends.
  It lets the client finalize a segment that produced only a speculative hypothesis.
- **`setupComplete` *is* sent**, although the guide's sample never waits for one. Waiting is
  correct and matches the Live API contract.

### Segmentation is the model's, and it is not sentence-shaped

On the bundled twenty-second recording, continuous speech runs two sentences into one segment
without a space (`…Use this recording toThe overlay before…`), breaks can fall mid-word
(`…every sentence is` / `described and shown on screen…`, from "transcribed"), and segmentation
varies between runs on identical audio. A caption therefore grows until the model closes the
segment — on continuous speech, a paragraph. The client does not re-split: that would invent
sentence boundaries and make text still being revised jump. Voxtral closes a line at a pause
after a sentence, at a detected turn end or, for a speaker who does neither, after two or three
sentences: a fair reason to prefer it for one who rarely pauses.

**Continuous speech, 24 November 2026** (`every_frame_of_continuous_speech`: the English
recording twice with no silence between, as Rehearse loops it, every frame printed). Transcribe
Live closed a segment every 8 to 11 seconds whether or not the speaker paused, and the audio at
each cut reached neither segment's text: "every sentence is" / "scribed and shown", "Use this"
/ "The overlay" ("recording to check" lost), "words and are" / "sentence becomes clear"
("corrected once the" lost). In the app's own Rehearse, three runs on the same day showed the
same losses in the transcript ("every sentence is scribed", "Use this the overlay", "corrected
once the comes clear"), with or without the two mends below. They are the service's: no frame carries the missing words, and no final arrived
after its segment's `ACTIVITY_END`. Two things the client can mend and does:

- **A final shorter than its interim.** The last segment's interim read "sentence becomes clear.
  Use this recording to check the overlay before the room fills up." and its final only the
  part from "Use this". When a final of three words or more is exactly the end of its last
  interim (words compared without case or punctuation), the interim's opening words are kept
  (`keep_dropped_opening`); any other final wins as it is.
- **Sentences run together.** Interims and finals carried "as it is spoken.Captions appear".
  A space goes back after `.`, `!` or `?` that follows a word of two or more lower-case letters
  and precedes a capital (`space_sentences`), so "U.S.Army" and "3.5" stay as they are.

Two setups were tried on `gemini-3.5-transcribe-live` on 24 November 2026 and changed nothing
worth having: `realtimeInputConfig.automaticActivityDetection` with `prefixPaddingMs: 500` and
`silenceDurationMs: 800` was accepted and gave the same cuts, one word lost at each ("transcribed"
became "described"; "check" and "A" were lost); with `disabled: true` and no `activityStart` from
the client nothing at all was transcribed.

**Hybrid VAD on `gemini-transcribe-live-1`, 11 December 2026** (issue #281): re-running
`every_frame_of_continuous_speech` on `gemini-transcribe-live-1` without client cuts kept every
word across the 42-second stream, unlike 3.5, but grouped speech into long 11–17 s multi-sentence
segments (and echoed one overlapping trailing word on a segment interim). The client now uses
Google's documented **Hybrid VAD**:

- Server-side automatic VAD stays enabled so Gemini detects speech starts with its own prefix
  audio padding (no front-word clipping and no `activityStart`/`activityEnd` state machine).
- The bundled local Silero VAD (`whisper/vad.rs`, single-threaded) watches a 1.25 s rolling
  context window of the 16 kHz PCM stream and sends `{"realtimeInput":{"audioStreamEnd":true}}`
  after 400 ms of continuous silence following at least 1.5 s of speech (tightening to 200 ms once
  continuous speech reaches 7 s, to cut in a real micro-pause ahead of any server-forced cut).
- On Windows event-driven WASAPI loopback, when remote audio stops and no silent chunks arrive,
  `on_audio_idle` sends `audioStreamEnd: true` after 400 ms if speech was open.
- On processors lacking ggml's required instruction sets (or if the bundled Silero model is
  missing), Silero is skipped and the client falls back cleanly to server-side automatic VAD, with
  `audioStreamEnd` after a second without audio, as for Live Translate.

**Live check, 11 December 2026** (`hybrid_vad_on_continuous_speech`): on the identical 42-second
continuous stream (`rehearsal-en.wav` twice with no silence between), Hybrid VAD made 9 pause
cuts and produced 9 sentence-shaped finals, each arriving 0.10–0.34 s after the pause, with every
word kept and zero overlapping or lost words (1.52 s total Silero CPU time in debug mode, ~3.6 ms
per chunk).

### The ten-minute cap

> Live transcription sessions support continuous streaming for up to 10 minutes.

Mistral Voxtral has no such limit, so this is the one operational difference between the two
subtitle engines: a room session reconnects several times an hour.

`goAway` arrives before the cut, and both Gemini clients answer it with
`MessageControl::Handover`: a planned move, not a failure. After a connection that lasted at
least 30 seconds the runner finalizes the in-flight turn, keeps the source Running and
reconnects at once with no backoff. While the new socket's TLS handshake and setup round trip
run it keeps reading the capture into a backlog of up to about seven seconds (70 chunks), and sends it in
order once setup completes, so the gap shows up as a moment of extra latency rather than lost
words. A `goAway` straight after connecting still backs off, so a server refusing the session
is never hammered. Opening the new socket before closing the old one would remove even the
latency; the runner holds one socket per client today.

Speaker diarization and word-level timestamps are not available over the Live API (setting
`diarization` returns `400 INVALID_ARGUMENT`); they belong to the non-streaming
`gemini-transcribe-1` model (previously `gemini-3.5-transcribe`), which takes recordings of up
to eight hours and cannot serve this app. Finals (and interims, when present) carry the detected
BCP-47 `languageCode`, which the client normalises (e.g. `fr-FR` → `fr`, `cmn-Hans-CN` → `zh`,
`ar-EG` → `ar`) to show the detected language in the live rail and set caption `lang` and RTL
text direction.

### What the token counts mean

Server messages of both models carry `usageMetadata`, with `promptTokenCount` and
`responseTokenCount`. Google's [reference](https://aistudio.google.com/api-reference/live) does
not say whether they add up over the connection or count one message. From 2.3.0 to 2.6.0 the app
took them for running totals, and let their increase replace the estimate in the cost meter. What
is known (23 December 2026) does not support that:

- The one series published for Live Translate, from the 3.5 preview on
  [8 July 2026](https://discuss.ai.google.dev/t/gemini-3-5-live-translate-preview-usagemetadata-from-the-websocket-doesnt-match-actual-billing-shown-in-cloud-console-ai-studio-how-is-per-turn-cost-really-calculated/174060),
  shows 25 and 25 on message after message. Google [bills](https://aistudio.google.com/docs/pricing)
  "at a rate of 25 tokens per second of audio", so each message counts one second. Added up, an
  hour of them is $2.21, the upper end of the published price; read as running totals, a few
  cents at most, and the spending guard would never speak.
- Its author found that the bill did not match that sum either, and the one answer on the forum
  says that each turn bills its whole context again.

Until a live session settles it, the counts are not billed from: both clients write them to the
debug log, and the cost meter keeps its estimate, the price times the time streamed. Of
[the probes below](#re-verifying-against-the-live-endpoint), `continuous_speech_turn_boundaries`
prints each message's counts beside the seconds of audio sent, then what each reading comes to,
to hold against the console's bill for that session; `every_frame_of_continuous_speech` prints
Transcribe Live's.

## Re-verifying against the live endpoint

Serialization tests pin both clients to the shapes above, and Google's December 2026 live
translation guide now places `inputAudioTranscription` at the top level of `setup` to match the
wire, but documentation alone cannot guarantee runtime behaviour. `gemini::transcribe::live_probe`
sends the production setup, audio frame and response types to Google with the bundled rehearsal
recording and reports the interim and finalized segments.

```powershell
cargo test --manifest-path src-tauri/Cargo.toml --lib the_documented_shape_is_the_shape_the_server_accepts -- --ignored --nocapture
```

It is `#[ignore]`d, so CI never runs it or bills anyone. Run it before an event and after any
change to either setup message; it costs a few cents (about twenty seconds of audio). The key is
the one saved in the app, read in process and never printed; failing that, `GEMINI_API_KEY` from
the environment or a `.env` at the repo root (`dotenvy` walks up from the crate directory; copy
`.env.example`). Its assertions concern the shape of the exchange, not the words: setup is
accepted, `generationComplete` arrives, and speculative updates outnumber finalized segments,
which is what makes replace-don't-append correct.

The same module holds the other probes above. `every_spoken_language_hint_is_accepted` sends no
audio; `the_french_recording_under_a_right_and_a_wrong_hint` streams forty seconds; the three
three-passage probes stream about eighty seconds each:
`captions_across_three_passages_as_the_app_shows_them` (the production client through the
session runner, the one to rerun), `verbatim_finals_across_three_passages` (every frame) and
`smart_finals_across_three_passages` (the old mode, for comparison).
`every_frame_of_continuous_speech` streams the English recording twice without a pause, about
fifty seconds, and prints every frame, interims included: the one to rerun for how segments
end in continuous speech. `hybrid_vad_on_continuous_speech` streams the same continuous audio
through the production client and `run_session` with bundled Silero Hybrid VAD enabled, asserting
every sentence appears twice with no lost words.

For Live Translate (`gemini::client::live_probe`), `system_instruction_glossary_and_echo` checks
`setup.systemInstruction` setup acceptance (100 and 1,000 entries) plus live French-to-English
translation and English echo (`echoTargetLanguage: true`), and
`continuous_speech_turn_boundaries` checks 42 s of continuous English-to-French speech and prints
[the token counts](#what-the-token-counts-mean) of every message.

## Target-language catalog

Rechecked against the [live translation guide](https://ai.google.dev/gemini-api/docs/live-api/live-translate)
on 2026-12-02 for `gemini-4-live-translate`, unchanged since 2026-09-22: 78 languages / 79 codes. The app shows one Norwegian
row and sends `no`; `nb` is a search alias. The canonical catalog, with each code's provider
memberships, is `src/lib/languages.json`; generated Rust and TypeScript types share it. This is
documentation verification, not a live-speech pass; see [language coverage](language-coverage.md).
