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
4. Stream audio with `input_audio_buffer.append`.
5. Receive `conversation.item.input_audio_transcription.delta` / `.completed` into `acc.source`,
   and `response.text.delta` into `acc.text`. Because continuous speech keeps one response open
   until 2.5 s of silence or `session.finish`, the client closes a caption line on
   `response.inference_unit_finished` whenever `ends_sentence(&acc.text)` holds, with
   `response.text.done` and a 1.2 s idle timer as fallbacks.
6. On Pause or Stop, send `{"type":"session.finish"}` and drain until `session.finished`.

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
