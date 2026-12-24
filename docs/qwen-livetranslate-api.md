# Qwen3.8-LiveTranslate Realtime API

Cloud translation integration: speech in, translated text captions and source transcript out, via
Alibaba Cloud Model Studio (`qwen3.8-livetranslate-flash-realtime`), Singapore international
endpoint only.

Verified **3 December 2026** against Alibaba Cloud Model Studio's documentation and a live session
against `wss://dashscope-intl.aliyuncs.com/api-ws/v1/realtime?model=qwen3.8-livetranslate-flash-realtime`:
[qwen3.8-livetranslate-flash-realtime](https://www.alibabacloud.com/help/en/model-studio/qwen3-8-livetranslate-flash-realtime),
[Real-time audio and video translation API reference](https://www.alibabacloud.com/help/en/model-studio/live-translator-api),
[Client events](https://www.alibabacloud.com/help/en/model-studio/live-translator-client-events)
and [Server events](https://www.alibabacloud.com/help/en/model-studio/live-translator-server-events).

## Scope

- **Provider variant:** `Provider::Qwen` (serde `qwen`), `can_translate = true`, `takes_glossary = true`,
  `takes_spoken_language = false` (source language is auto-detected).
- **Region:** Singapore international (`dashscope-intl.aliyuncs.com`) only. No Beijing endpoint,
  and no workspace ID required.
- **Endpoint:** `wss://dashscope-intl.aliyuncs.com/api-ws/v1/realtime?model=qwen3.8-livetranslate-flash-realtime`
- **Authentication:** `Authorization: Bearer <api_key>` header (marked sensitive). Keychain account
  `qwen-api-key`, dev fallback `DASHSCOPE_API_KEY`.
- **Audio:** 16 kHz mono PCM16 little-endian, streamed in 100 ms chunks as base64 in
  `input_audio_buffer.append`.
- **Output:** Text only (`output_modalities: ["text"]`), no synthesised speech.

## Wire lifecycle (confirmed live 3 December 2026)

1. Connect to `wss://dashscope-intl.aliyuncs.com/api-ws/v1/realtime?model=qwen3.8-livetranslate-flash-realtime`
   with `Authorization: Bearer`. The server sends `session.created`.
2. Send `session.update` with `input_modalities: ["audio"]`, `output_modalities: ["text"]`,
   `audio.input.format: { type: "pcm", sample_rate: 16000 }`, `translation.language` (BCP-47, with
   `no` mapped to `nb`), and optional `translation.corpus.phrases` (`{ term: term }`).
3. Wait for `session.updated` (`wait_for_setup_complete = true`) before streaming audio. The
   server defaults to `turn_detection: { type: "speaker_detection", threshold: 0.5, silence_duration_ms: 2500 }`.
4. Stream audio with `input_audio_buffer.append`. When a quiet system source produces no packets
   for 15 seconds, the runner sends a 100 ms 16 kHz silence keepalive to stay within DashScope's
   gateway idle timeout (server-side VAD skips silence for billing); `Gateway:IDLE_TIMEOUT`,
   `idle_timeout` and `Throttling` errors reconnect with backoff rather than ending the source.
   So does every `Throttling.*` code Alibaba lists under 429 as "try again later" (`RateQuota`,
   `BurstRate`, `Concurrency`, `ServiceOverloaded`, `ResourceExhausted`);
   `Throttling.AllocationQuota`, a quota to be raised, ends it.
   When system audio stops, the runner also sends three seconds of silence at the pace of live
   audio, or less if audio is back sooner (`silence_after_audio`): the server ends a response
   after 2.5 s of silence, and gets none from a Windows source that has stopped delivering.
5. Receive `conversation.item.input_audio_transcription.delta` / `.completed` into `acc.source`,
   and `response.text.delta` into `acc.text`. Because continuous speech keeps one response open
   until 2.5 s of silence or `session.finish`, the client closes a caption line on
   `response.inference_unit_finished` whenever `ends_sentence(&acc.text)` holds, with
   `response.text.done`, a 1.2 s idle timer and the runner's rule for a long line as fallbacks.
   `response.text.done` carries the **whole** response's text, not what is left of it. A
   response that streamed deltas has usually had its lines closed already (the idle timer fires
   before the server's 2.5 s silence), so `QwenClient` remembers whether the open response
   streamed text: if it did and the line is empty, `done` closes nothing; if a tail is still
   open, `done` closes the tail; only a response that streamed no delta is filled from `text`.
   `conversation.item.input_audio_transcription.completed` is handled the same way: its
   `transcript` is the whole item, so it fills the source only for an item that streamed no
   delta. Before 4 December 2026 (unreleased), every sentence followed by a pause was shown
   twice, and a session ended on a caption with no translation whose original speech repeated
   the whole passage; `live_session_shows_each_sentence_once_after_a_pause` in `live_probe.rs`
   checks both against the live service.
6. `response.done` ends a response and carries `response.usage`. Its counts are those of the
   session so far, not of the response: Alibaba asks for the last report rather than their sum. The
   client reports what they grew by since the one before (`added_usage`): `audio_tokens` of the
   input at $7.50/M and `text_tokens` of the output at $20/M. The input's `text_tokens` are the
   model's own prompt and not billed. The report replaces the cost estimate for the time since the
   last one, so a quiet hour, whose silence is not billed, no longer costs what an hour of speech
   does. A connection lost before its first pause keeps the estimate.
7. On Pause or Stop, send `{"type":"session.finish"}` and drain until `session.finished`.

Alibaba does not say what this model does with speech that is already in the caption language. The
older `qwen3.5` model has `same_language_skip_options` to leave its text out, for Chinese and English
alone, so it is probably written out unless that is asked for; `qwen3.8` does not take the option.
Not seen live yet. If nothing comes for such speech, the runner lets go of the original as it does
for [OpenAI](openai-realtime-api.md#speech-already-in-the-caption-language).

## Live probe measurements (3 December 2026)

Streaming `resources/fixtures/rehearsal-fr.wav` (23.23 s of continuous French speech) to English:

- **First translation delta:** 4.69 s (including initial speech detection at 1.29 s)
- **Audio input tokens:** 168 (7.23 tokens/s → 26,035 tokens/hr → $0.20/hr at $7.50/M)
- **Output text tokens:** 103 (4.43 tokens/s → 15,962 tokens/hr → $0.32/hr at $20/M)
- **Continuous speech rate:** $0.51/hr; **$0.30–0.51/hr** with typical pauses (silence skipped by server VAD)

Run with a real Singapore Model Studio key (in `.env` or the keychain):

```text
cargo test --manifest-path src-tauri/Cargo.toml --lib qwen::live_probe -- --ignored --nocapture
```
