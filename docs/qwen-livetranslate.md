# Setting up Qwen LiveTranslate

Qwen LiveTranslate, by Alibaba Cloud, translates speech into 60 languages, among them Chinese,
Cantonese, Japanese, Korean, Thai, Vietnamese, Indonesian, Malay, Filipino, Hindi, Bengali and Urdu. It
is the least expensive of the [cloud engines](cloud-engines.md) that translate; the account takes a few
minutes more to set up.

## What you need

1. An **Alibaba Cloud International** account with **Model Studio** activated in the
   **Singapore** (`ap-southeast-1`) region.
2. A **Model Studio API key** created in the Singapore region:
   [Model Studio Console (Singapore)](https://modelstudio.console.alibabacloud.com/ap-southeast-1/?tab=model#/api-key).

## Setup in the app

1. Switch the mode to **Live translation** and select **Qwen LiveTranslate** in step 03 (**Engine**).
2. In the checklist, paste your **Qwen key** and click **Save**. It is kept in Windows Credential
   Manager, the macOS Keychain or your Linux desktop's keyring.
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

## Names and terms

Qwen is given the first 100 entries of your [Names and terms](names-and-terms.md), and uses them to spell
names and to keep terms the same throughout.

## What it costs, and where the sound goes

Speech without a pause costs about **$0.51 an hour**, and an ordinary talk between **$0.30 and $0.51**:
Qwen does not bill silence. Alibaba Cloud's
[prices](https://www.alibabacloud.com/help/en/model-studio/model-pricing) for the Singapore region apply,
as checked on 23 December 2026, on your own account. The app asks for text only, never for a spoken
translation.

The sound goes straight from your computer to Alibaba Cloud in Singapore. The
[privacy policy](privacy.md#third-party-processing) has the details.
