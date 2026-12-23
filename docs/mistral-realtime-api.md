# Mistral Voxtral Mini Transcribe Realtime 3.1 API

Cloud subtitle integration. For local subtitles without an account or key, see
[Whisper](local-whisper.md).

Moved to Realtime 3.1 on 21 December 2026, the day Mistral released it, from its
[release note](https://docs.mistral.ai/resources/release-notes/2026-12-21-voxtral-3-1-audio-family),
the [3.1 model page](https://docs.mistral.ai/models/voxtral-mini-transcribe-realtime-3-1), the
guides below as they read that day and the `mistralai` Python SDK 3.13.0. **No session has run on
3.1 yet**: every measurement on this page is Realtime 3.0's
([what to check](#live-check-pending-on-31)).

Realtime 3.0 was verified 21 October 2026 against Mistral's Voxtral 3 documentation:
[realtime transcription](https://docs.mistral.ai/studio/audio/speech-to-text/transcribe-in-realtime),
[turn detection](https://docs.mistral.ai/studio/audio/speech-to-text/turn-detection),
[context biasing](https://docs.mistral.ai/studio/audio/speech-to-text/bias-context-and-vocabulary),
[diarization](https://docs.mistral.ai/studio/audio/speech-to-text/diarize-speakers),
[troubleshooting](https://docs.mistral.ai/studio/audio/speech-to-text/troubleshooting),
[limits](https://docs.mistral.ai/studio/audio/specs-and-limits/limits),
[migration from Voxtral 2](https://docs.mistral.ai/studio/audio/migrate-from-voxtral-2) and the
[model card](https://docs.mistral.ai/models/voxtral-mini-transcribe-realtime-3-0). Also checked:
the realtime models generated in the `mistralai` Python SDK 3.2.0 and the official
[`mistralai` realtime connection source](https://github.com/mistralai/client-python/blob/main/src/mistralai/extra/realtime/connection.py).
The same day, a [live check](#live-check-21-october-2026) ran both models. The 1 August 2026
verification of Realtime 2602 used Mistral's earlier guide, which Mistral now files under
[deprecated pages](https://docs.mistral.ai/studio/audio/deprecated/speech_to_text/realtime_transcription),
and its [client-auth page](https://docs.mistral.ai/studio/audio/deprecated/speech_to_text/realtime_transcription/client_auth).

**What Mistral may do with the audio** (read 23 December 2026). It may use API input and output to
improve its services, and in free mode to train its models; the customer can refuse at any time, in
the Admin panel under *Privacy*, *Anonymous improvement data*
([opting out](https://help.mistral.ai/en/articles/455207-can-i-opt-out-of-my-input-or-output-data-being-used-for-training),
[training](https://help.mistral.ai/en/articles/347617-do-you-use-my-user-data-to-train-your-artificial-intelligence-models)).
The consent dialog, the home page and the [privacy policy](privacy.md#third-party-processing) say so.

## Scope

`voxtral-mini-transcribe-realtime-3-1` (Voxtral Mini Transcribe Realtime 3.1, released 21
December 2026) produces same-language realtime transcription. It does **not** translate, so the UI
exposes it under **Subtitles**. Mistral lists it as a Public Preview Premier model at
$0.008 per minute of audio ($0.48 an hour), the price of 3.0, and counts 46 languages and dialects
for it without publishing the list. The app sends 16 kHz mono signed 16-bit little-endian PCM with a default
target streaming delay of 480 ms, Mistral's recommended starting point. Override the delay with
`MISTRAL_TARGET_STREAMING_DELAY_MS` to test the latency/accuracy trade-off. Realtime 3 accepts
a multiple of 80 from 80 to 1200, or 2400. Any other value gets an `error` event ("must be one of
the trained values") that stops the source.

Two earlier models speak the same protocol. Set `MISTRAL_TRANSCRIBE_MODEL` in the environment to
compare them (model overrides work in any build; `.env` loading, keys from the environment and
`*_WS_HOST` / `*_API_HOST` overrides are restricted to debug builds):

- `voxtral-mini-transcribe-realtime-3-0`, released 20 October 2026: same price, not deprecated.
- `voxtral-mini-transcribe-realtime-2602`: $0.006 per minute ($0.36 an hour), 13 languages, open
  weights under Apache 2.0. Deprecated since 31 October 2026; Mistral retires it on **30 April
  2027**, and the code that serves only 2602 can go then.

Realtime 3.0 and 3.1 have no open weights: their pages list no licence and no weights.

### What 3.1 adds

The release note names one change to realtime sessions, the flush on demand, and two that apply to
the whole family. The app uses none of them yet:

- **Flush on demand.** `{ "type": "input_audio.flush_now" }` asks for every word spoken so far
  without waiting for the streaming delay; the remaining deltas are followed by
  `{ "type": "transcription.flush_done" }` and the session goes on. Sent at `turn.end`, it could
  close a line on the answer rather than a fixed 480 ms later. Nothing says whether it works
  beside `turn_detection`, so that needs a live check first.
- **Candidate languages.** `languages` takes 2 to 5 codes to choose between, instead of one
  `language`, except `hi`, `ur`, `pa`, `mr` and `gu`. It would suit a meeting held in two known
  languages; the setup has a single spoken-language choice.
- **Cantonese** (`yue`). The spoken-language list is Whisper's, which has no Cantonese in this app.

## Connection and setup

```text
wss://api.mistral.ai/v1/audio/transcriptions/realtime?model=voxtral-mini-transcribe-realtime-3-1
Authorization: Bearer <MISTRAL_API_KEY>
```

Mistral's examples use the alias `voxtral-mini-transcribe-realtime-3`, and the 3.0 page lists
`voxtral-mini-transcribe-realtime-latest`; the 3.1 page lists no alias. The app pins `-3-1`, so a
moved alias cannot change the model under a release. `session.created` names the checkpoint
being served: `voxtral-mini-transcribe-realtime-3-0-4` on 21 October, for 3.0.

```json
{
  "type": "session.update",
  "session": {
    "audio_format": { "encoding": "pcm_s16le", "sample_rate": 16000 },
    "target_streaming_delay_ms": 480,
    "context_bias": ["Université Joseph Ki-Zerbo", "IWAC"],
    "turn_detection": {},
    "language": "fr"
  }
}
```

`turn_detection: {}` turns on end-of-turn detection with Mistral's default thresholds:
`start_threshold` 0.5, `eager_end_threshold` 0.5, `end_threshold` 0.33, `min_silence_ms`
500 and `end_timeout_ms` 3000. `context_bias` carries the operator's
[glossary](#glossary) and is left out when the glossary is empty. `language` carries an optional
two-letter ISO 639-1 spoken-language hint when the operator picks a language (mapping Whisper's
`jw` to `jv`, and omitted under automatic detection). Realtime 2602 refuses turn detection,
context bias and language hints with code 3051, so the client omits all three on a 2602 model
(`MistralConfig::is_realtime_2602`). On `transcription.done`, any `usage.prompt_audio_seconds`
reported by Mistral is converted at the model's list rate ($0.48/hr for Realtime 3, $0.36/hr for
2602) and sent to the running cost meter.

Realtime 3 fixes a session's settings when the first audio chunk arrives. A later
`session.update` gets the error `Session fields cannot be changed after audio has started.` The
app sends its only `session.update` straight after the handshake, before any audio. It does not
wait for `session.created`, which Mistral's guide asks for, but the server applies the early
update: on 21 October `session.updated` echoed the 480 ms delay on both models, and the turn
detection and glossary on Realtime 3. 2602 has accepted the same order since 0.4.0.

Each audio chunk is base64 encoded:

```json
{ "type": "input_audio.append", "audio": "<base64 PCM16>" }
```

The server emits `session.created`, `session.updated`, incremental `transcription.text.delta`
events whose `text` is displayed directly, and the turn events `turn.start`,
`turn.eager_end`, `turn.resume` and `turn.end`. Deltas only append: one never corrects earlier
text, and each carries its own spaces and punctuation. Turn events carry `time_s`, the position
in the audio in seconds, and `turn.end` also has an `end_reason` of `threshold` (the model
judged the turn over) or `timeout` (the pause reached `end_timeout_ms`). Most pauses between
sentences send a `turn.eager_end` followed by a `turn.resume`.

## How a subtitle line closes

A subtitle line, and so a transcript entry and an export cue, closes on whichever of these
comes first ([architecture](architecture.md#provider-contracts) has the runner's side):

1. **End of turn.** A `turn.end` closes the line one streaming delay later (480 ms by
   default), however much text arrives meanwhile. Turn events follow the audio, but text runs
   a streaming delay behind it. So the turn's last words can still arrive after `turn.end`,
   while anything spoken after it arrives later than that delay. Mistral's guide also suggests
   closing at the next `turn.start`. The client does not: at longer delays, the last words of
   the previous turn can arrive after a quick `turn.start`.
2. **Idle boundary.** The line closes once text has stopped for 900 ms, as before Realtime 3.
3. **Mid-sentence hold.** At the idle boundary the line stays open if the last turn event was
   `turn.start` or `turn.resume` and the text does not end a sentence (`.`, `?`, `!`, `…` and
   their CJK, Arabic and Devanagari forms, closing quotes and brackets aside). The boundary
   checks again after another 900 ms. The line closes anyway once its text has been still
   for four seconds. Text stalls for more than 900 ms inside sentences on both models: on the
   rehearsal recordings, `Une | oratrice` and `Utilisez cet | enregistrement`. A line that
   ends a sentence still closes at the idle boundary.
4. **Long line.** Sentences less than 900 ms apart reach neither boundary, and Mistral sends no
   `turn.end` for a speaker who goes on: the English rehearsal recording has a single one, at its
   very end. Until 23 December 2026 such a speaker filled one line for as long as they spoke. Now a
   line of 160 characters (80 of Chinese or Japanese) closes where its last sentence ended, as
   soon as the next one begins: the runner's rule for every engine whose text is never revised.

A line closed at the idle boundary can lack its full stop, which Mistral may write only after the
`turn.end`. The runner leaves out one that comes alone once its line has closed; through 2.6.0 it
was a line of its own, in the transcript and the exports too.

All of it follows audio: a word is written once a streaming delay of audio has come after it, and
turn detection needs silence to hear a pause. A Windows system source delivers none when nothing
plays, so half a second after its audio stops the runner sends three seconds of silence, as a
microphone would, or less if audio is back sooner (`silence_after_audio`). Without it the last
words waited for the next speaker and opened that line. The silence is billed like any audio, about
$0.0004 a pause. 3.1's `input_audio.flush_now` asks for the words at once, but its effect beside
turn detection is not documented (see [the pending check](#live-check-pending-on-31)).

## Glossary

Step 03 of the setup sheet has a **Names and terms** list (see `GlossaryList.svelte`): speaker
names, institutions, acronyms and jargon to favour for the whole session. Voxtral receives it as
`context_bias`. The same list goes to Gemini Transcribe as `customVocabulary` and Gemini Live
Translate as `setup.systemInstruction` ([Gemini notes](gemini-live-api.md)), to OpenAI's
transcription as `keywords` ([OpenAI notes](openai-transcribe-api.md#the-engine)), to Qwen
LiveTranslate as `translation.corpus.phrases` ([Qwen notes](qwen-livetranslate.md)) and to local
Whisper as its decoder prompt ([Whisper notes](local-whisper.md#names-and-terms)); OpenAI
translation and DeepL take none (`Provider::takes_glossary`).

- **Limits:** up to 1,000 entries of up to 200 characters each, as many as Gemini Transcribe
  takes. Duplicates are compared regardless of case. The setup sheet enforces these limits
  (`glossary.ts`), and the core checks them again at Start (`glossary::validate`), whichever
  engine it is sent to.
- **What each engine is sent:** Gemini Transcribe the whole list; Gemini Live Translate, Voxtral,
  OpenAI's transcription and Qwen its first 100 entries (`glossary::engine_limit`,
  `glossaryEngineLimit`); local Whisper as many as fit its prompt. The setup says so once the list
  is longer than the selected engine takes.
- **Many at once:** several lines pasted into the field, or a `.txt` or `.csv` file (first
  column, RFC 4180 quoting) read in the interface, are added by the rules of one entry, and the
  app counts what it left out. **Export…** writes one entry per line through the transcript Save
  dialog (`save_transcript`, `.txt`); no new command. See the
  [user guide](names-and-terms.md).
- **Storage:** the list is saved with the last setup and in meeting profiles, and kept when
  another engine is selected.
- **Context window:** the entries share Realtime 3's 65,536-token window with the audio, and an
  overflow is refused with a 400, nothing cut. A hundred entries are a few thousand tokens. An
  overflow during setup (an oversized glossary) stays fatal; one that arrives mid-session after
  `session.updated` hands over to a fresh session so long meetings continue without stopping.
- **Keyphrases or descriptions:** an entry may be a description of the talk, but in realtime
  Mistral finds keyphrases more reliable, so the hint asks for one name or term per entry.
- **Changes:** settings are fixed once audio starts, so a change applies from the next Start.

The rehearsal recordings contain no name that the model gets wrong, so the glossary's effect
on spelling is not measured yet. The live check confirms only that Realtime 3 accepts the
glossary and echoes it.

## Session features not used yet

| Field | Shape and default | What it adds |
| --- | --- | --- |
| `diarize` | Boolean; `false` | Replaces `transcription.text.delta` with `transcription.segment` events: `{ text, speaker_id, start: null, end: null }`, labels `speaker_1`, `speaker_2`… The client must read these events before diarization is switched on, or every caption goes blank. Labels hold within one session only, so a reconnect renumbers speakers. Cannot share a session with `turn_detection`, so it would cost the end-of-turn line closing above. |
| `speaker_references` | `{ name: base64 clip }`; unset | Names known speakers: up to 8 clips of 3 to 15 seconds. Requires `diarize`. |

`session.created` also reports an undocumented `verbatim: false` on both models.

## Graceful stop

Like the official SDK, the client sends `input_audio.flush`, then `input_audio.end`, and drains
through `transcription.done` (or a four-second safety timeout) before closing. In a quiet room,
with no turn open, it waits at most 1.5 seconds: no text is still to come, but the billed seconds
arrive only with `transcription.done`. Remaining
accumulated text is finalized and included in exports. Mistral's Voxtral 3 guide shows only
`input_audio.end`, but Realtime 3.0 still accepted the flush: the live check sent both, and the
SDK of 3.1's release keeps it, as the message that ends the segment (`flush_now` does not). A
`transcription.done` carries `text`, `segments`, `language` (null in every run so far, whatever
was spoken), `model` and `usage`.

## Errors and the end of a session

A `transcription.done` that arrives mid-stream, outside a close drain, still finalizes its
caption, and the source then moves to a new session instead of ending.

The SDK types an `error` event's payload as `{ message, code }`: `message` a string or an
object, `code` an integer it describes only as an internal code for debugging. No list of codes
is published, so the classification is deliberately narrow: codes in HTTP's transient range
(408, 429, 500, 502–504), or a `type`/`code` of `server_error`, `rate_limit_error`,
`rate_limited`, `timeout` or `session_expired` inside an object `message`, reconnect with
backoff; a 429 whose message mentions a quota, billing, payment or credit does not. A failure
inside Mistral's own backend also reconnects, recognised by its wording rather than its code: a
gRPC `UNAVAILABLE` or `DEADLINE_EXCEEDED`, `grpc_status:14`, "gRPC connection error",
"connection reset by peer", "timeout waiting for response", "gRPC streaming transcription
error", `EngineDeadError` or "no new audio received" (a bare "unavailable", which could describe
a model the key cannot use, or a bare "timeout", which could be a limit the request broke, does
not count). Everything else, including any code not listed, stops the source with Mistral's
message, as every error did before 1.7.0.

Four mid-session payloads have been seen live, each pinned by a test with its exact text:

- **3803**, on 7 October 2026 in 1.6.0: a gRPC `UNAVAILABLE` ("Connection reset by peer") from
  an internal Mistral service. It ended the source then; since
  [#122](https://github.com/fmadore/Live-translation/pull/122) it reconnects.
- **3804**, on 11 November 2026 during a live stream: "Timeout waiting for response from
  streaming transcription." The recogniser stalled; since 1.14.0 the source reconnects and the
  new session gets another.
- **3401**, on 17 November 2026 on the system source of a quiet meeting: "No new audio received
  for 30s: the client was idle." System audio delivers no chunks while nothing plays, and
  Mistral ends a session after 30 seconds of that. Since
  [#230](https://github.com/fmadore/Live-translation/pull/230) the client asks the runner for a
  keepalive, as DeepL does: after 10 seconds without audio it sends 100 ms of silence (16 kHz
  mono PCM16), so the session should not go idle. A 3401 that still arrives reconnects.
- **3800**, on 17 November 2026 in the same meeting: "gRPC streaming transcription error" with
  an `EngineDeadError`: the recogniser behind the session had died. Since #230 it reconnects,
  like 3803 and 3804, and the new session gets a live recogniser.

The classifier matches the wording, not the code, so another code carrying the same wording
reconnects too.

Realtime 3 documents its session errors, all with code 3051: a setting changed after audio
started, a delay outside the accepted values, an invalid `language`, `diarize` together with
`turn_detection`, speaker references without `diarize`, out-of-order turn thresholds, and a
field it does not accept (`Extra inputs are not permitted`). Each needs a setting changed, so
they stay fatal; a test pins two of them. A model the key cannot use is refused at the
handshake with HTTP 403, which the runner already treats as permanent ("check the API key and
model access"). **Live check pending:** record further mid-session error payloads here and
widen the rules from them.

Long-lived keys are safe here because the Rust backend, not a web page, opens the WebSocket.
Mistral's short-lived `rt_*` / `Sec-WebSocket-Protocol` flow is for browser clients that
cannot set an `Authorization` header.

## Live check pending on 3.1

A key and a few minutes of audio settle it; nothing here runs in tests or CI. Compare with 3.0:

- The session opens, although `session.update` goes out before `session.created`, and
  `session.updated` echoes the delay, turn detection, glossary and language.
- Lines close at `turn.end` and at the idle boundary as below
  (`realtime_3_closes_a_sentence_at_its_detected_end`, ignored by default, drives the whole client).
- `input_audio.flush` then `input_audio.end` still drain to `transcription.done` with
  `usage.prompt_audio_seconds`.
- `input_audio.flush_now` at `turn.end` with `turn_detection` on: accepted or refused, and how soon
  `transcription.flush_done` follows.

If any of the first three fails, `MISTRAL_TRANSCRIBE_MODEL=voxtral-mini-transcribe-realtime-3-0`
goes back to the model measured here.

## Live check, 21 October 2026

The check ran two sessions per model, delay and language on the bundled rehearsal recordings,
`rehearsal-en.wav` (20.8 s) and `rehearsal-fr.wav` (23.2 s). Each session followed the app's
sequence: `session.update` straight after the handshake, 100 ms chunks of 16 kHz PCM16 at
real-time pace, then flush and end. The recordings are Windows text-to-speech, so they test the
protocol and relative timing, not accuracy on real speakers.

- **Protocol:** unchanged. Both models sent `session.created`, `session.updated`, append-only
  deltas and `transcription.done`, and no errors.
- **Accuracy:** every run of both models, at every delay, returned the script word for word.
  These recordings cannot tell the models apart.
- **Latency:** at a given delay, Realtime 3's words arrived within 0.03 s of 2602's (the
  median over a run's words). The delay shifts both models by about the same amount.
- **End of the drain:** Realtime 3 sent `transcription.done` 0.5 to 1.4 s after
  `input_audio.end`, against 0.25 to 0.6 s for 2602. Both are well inside the four-second
  timeout.

| Model | Delay | Word timing against 2602 at 480 ms, EN / FR | First text, EN / FR | `done` after `end` |
| --- | --- | --- | --- | --- |
| 2602 | 240 ms | −0.21 s / −0.24 s | 0.8 s / 1.1 s | 0.25–0.3 s |
| 2602 | 480 ms | 0.00 s / 0.00 s | 1.0 s / 1.3 s | 0.3–0.45 s |
| 2602 | 960 ms | +0.50 s / +0.49 s | 1.5 s / 1.8 s | 0.4–0.6 s |
| Realtime 3 | 240 ms | −0.18 s / −0.25 s | 0.8 s / 1.0 s | 0.45–0.8 s |
| Realtime 3 | 480 ms | +0.02 s / +0.02 s | 1.0 s / 1.3 s | 0.7–1.05 s |
| Realtime 3 | 960 ms | +0.53 s / +0.50 s | 1.5 s / 1.8 s | 0.6–1.4 s |

First text counts from the first audio chunk, so it includes each recording's silence before
the first word. The default stays at 480 ms. A shorter delay would bring words 0.2 s sooner, but
its accuracy cost is unmeasured, since the synthetic voices are too clean to show one. A
real-speech comparison is still to do: French and English conference audio, with names and
room acoustics, at 240, 480 and 960 ms.

### Turn detection and the glossary

The same day, with `turn_detection: {}` and a three-entry glossary on Realtime 3:

- **Turn events:**
  - The French recording ends one turn after its first sentence and another at its close.
  - The English recording ends a turn only at its close. Every pause between sentences sent
    a `turn.eager_end` and `turn.resume` pair instead.
  - A sentence's closing full stop arrived together with `turn.end` or up to 0.3 s after it.
    The next sentence's first word came 0.9 to 1.1 s after `turn.end`.
- **The whole client:** the ignored test
  `mistral::client::tests::realtime_3_closes_a_sentence_at_its_detected_end` streams the French
  recording through the real runner:

  ```bash
  cargo test --lib realtime_3_closes -- --ignored --nocapture
  ```

  - In three runs, all four sentences closed as four whole-sentence captions.
  - The first sentence closed 0.48 to 0.49 s after its last word, through `turn.end`.
  - Without the mid-sentence hold, an earlier run cut captions at `Ceci | est un
    enregistrement de` and `Utilisez cet | enregistrement`.
- **2602:** refuses both fields; see [connection and setup](#connection-and-setup).
