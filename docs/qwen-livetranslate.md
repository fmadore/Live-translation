# Qwen LiveTranslate (Alibaba Cloud Model Studio)

Live Translation & Subtitles supports Alibaba Cloud's **Qwen3.8-LiveTranslate**
(`qwen3.8-livetranslate-flash-realtime`) in **Live translation** mode, through the international
**Singapore** (`dashscope-intl.aliyuncs.com`) endpoint of Alibaba Cloud Model Studio. It hears and
writes text captions in 60 languages — including Chinese, Cantonese, Japanese, Korean, Thai,
Vietnamese, Indonesian, Malay, Filipino, Hindi, Bengali and Urdu — and streams the original
source-language transcript to the operator's monitor alongside the translation.

## What you need

1. An **Alibaba Cloud International** account with **Model Studio** activated in the
   **Singapore** (`ap-southeast-1`) region.
2. A **Model Studio API key** created in the Singapore region:
   [Model Studio Console (Singapore)](https://modelstudio.console.alibabacloud.com/ap-southeast-1/?tab=model#/api-key).

## Setup in the app

1. Switch the mode to **Live translation** and select **Qwen LiveTranslate** in step 03 (**Engine**).
2. In the pre-flight checklist, paste your **Qwen key** and click **Save**. The key is stored in
   Windows Credential Manager, the macOS Keychain or, on Linux, the desktop's keyring (Secret
   Service), and is read only by the native Rust core.
3. Pick your target caption language (and an optional second caption language) and press **Start**.

## How the captions behave

- **The spoken language is detected.** There is no spoken-language choice for Qwen: pick only
  the caption language.
- **A line ends with its sentence.** Qwen translates in short bursts; the app closes a caption
  line when a burst ends a sentence, or after about a second of silence, so captions break into
  sentences instead of growing into paragraphs.
- **The original speech can show under the translation.** Qwen streams its transcript of what
  was said, which the operator window shows, and the overlay too when **Show the original speech
  under translations** is on ([caption layout](caption-layout.md#original-speech-under-translations)).
- **Translation only.** Qwen has no same-language subtitles mode; for subtitles, use Whisper,
  Cohere Transcribe, Gemini, Mistral or OpenAI.
- **Two caption languages, two sessions.** A second caption language opens a second Qwen session
  for each audio source, and each session is billed.
- **If Qwen stops mid-session** (a refused key, exhausted quota or a network failure that does
  not recover), the app offers to continue that source with offline Whisper or Cohere
  ([when a cloud engine stops](local-whisper.md#when-a-cloud-engine-stops-continue-with-whisper)).

## If the key is refused

Model Studio keys belong to one region. The app connects only to the Singapore endpoint, so a
key created in another region (Beijing, for example) is refused there: create one in the
Singapore console linked above.

## Glossary (names and terms)

Any names, acronyms or terms you enter in **Names and terms** are sent to Qwen at session start
as `translation.corpus.phrases`, helping keep speaker names and domain terms consistent. Qwen
is sent the list's first 100 entries; see [Names and terms](names-and-terms.md).

## Privacy and pricing

Audio is streamed directly to Alibaba Cloud Model Studio in Singapore
(`wss://dashscope-intl.aliyuncs.com`) under your own account, API key and terms. Text-only output
is requested (no synthesised speech is generated or billed). Server-side speech detection filters
out silence so quiet periods are not billed as audio input. On a live rehearsal check (3 December
2026), continuous speech used 7.23 audio input tokens/s ($0.20/hr at $7.50/M) and 4.43 output
text tokens/s ($0.32/hr at $20/M), about **$0.51/hr** for non-stop speech and **$0.30–0.51/hr**
with typical pauses. See the [privacy policy](privacy.md) and
[Alibaba Cloud Model Studio pricing](https://www.alibabacloud.com/help/en/model-studio/model-pricing).
