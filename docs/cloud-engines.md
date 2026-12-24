# Cloud engines and keys

Which cloud service to choose for live captions or translation, how to get a key for it, and what it
costs. If captions in the spoken language are enough, you may not need one:
[Whisper and Cohere](local-whisper.md) write them on your own computer, free and without a connection.

## Choosing one

| Engine | Subtitles, per hour | Translation, per hour | Translates into |
| --- | --- | --- | --- |
| Google Gemini | $0.23–0.38 | $1.25–2.21 | 78 languages |
| Qwen LiveTranslate | — | $0.30–0.51 | 60 languages |
| DeepL (experimental) | — | ≈ $1.85, beyond your plan | 48 languages |
| OpenAI | $1.02 | $3.06 | 13 languages |
| Mistral | $0.48 | — | — |

Rates in US dollars for one hour of sound from one source, checked on 23 December 2026, and on 11
November 2026 for DeepL. They change: the app shows the one it knows, and each provider's page has the
current one.

- **For most uses, start with Gemini.** It has the most languages, translates and subtitles with one
  key, and captions speech that is already in the caption language, which a
  [bilingual room](language-coverage.md#speech-already-in-the-caption-language) needs.
- **For the lowest price, or an Asian language, try Qwen.** Creating the account takes longer
  ([step by step](qwen-livetranslate.md)).
- **If you already pay for a DeepL API plan**, its hours of speech are used first. It is experimental:
  it has not yet run in a real session of this app. It can follow a
  [glossary](names-and-terms.md#with-deepl) that you keep in your DeepL account.
- **OpenAI** translates into 13 languages, and leaves out speech that is already in the caption
  language.
- **Mistral** only writes subtitles in the spoken language, in 46 languages and dialects by its count.

[Caption languages](language-coverage.md) says which engine has yours. Quality depends on the language
and on the voice, so try two of them with the same recording before an event.

## Getting a key

A key is a long password that lets the app use your account with the provider. Each provider asks for an
account, and most for a means of payment.

| Engine | Where to create the key | Good to know |
| --- | --- | --- |
| Gemini | [Google AI Studio](https://aistudio.google.com/api-keys) | One key for subtitles and translation. Without billing it is free, within limits, and [Google may use the sound](#what-happens-to-the-sound). |
| OpenAI | [OpenAI Platform](https://platform.openai.com/api-keys) | One key for both. The account needs credit; a ChatGPT subscription is not one. |
| Mistral | [Mistral Console](https://console.mistral.ai/api-keys) | For subtitles only. |
| DeepL | [Your DeepL account](https://www.deepl.com/your-account/keys) | Needs a paid API plan, Growth or higher. Keys that end in `:fx` belong to the free plan and are refused. |
| Qwen | [Model Studio, Singapore](https://modelstudio.console.alibabacloud.com/ap-southeast-1/?tab=model#/api-key) | A key from another region is refused: see [how to get one](qwen-livetranslate.md). |

Then, in the app:

1. Choose **Subtitles** or **Live translation**, and the engine.
2. Paste the key in its row of the checklist, and click **Save**.
3. Click **Rehearse** to send a sample through it. The first time, the app asks whether to send your
   audio to this provider.

The key is kept by Windows Credential Manager, the macOS Keychain or your Linux desktop's keyring, never
in a file of the app, a profile or a transcript. **Remove** deletes it. If you think that somebody has
seen it, delete it on the provider's site too.

## What an hour costs

You pay the provider, on its own bill. The app takes no part of it and needs no subscription of its own.

- **Each stream counts.** Two sources, or two caption languages, cost twice as much; both together, four
  times. The checklist and the running session show the rate with its multiplier.
- **Silence is billed**, except by Qwen, which skips it. The others count the time that the session is
  open, and Gemini adds the text when somebody speaks. That is why its rate is a range.
- **Pause and Stop end the bill.** Hiding the overlay does not.
- **Rehearsals and dictation** are billed like any session.

The estimate that runs during a session is the app's own. Mistral, Qwen and OpenAI's subtitles report
what they bill, and the app then shows that; the provider's bill is the one that counts. The
[spending guard](usability.md#spending-guard-for-cloud-engines) can pause a silent session and warn you
at an amount, and most providers let you set a monthly limit in your account.

## What happens to the sound

The app sends it straight to the provider you chose, under your account and its terms. There is no
server in between. Two providers may use it for more than your captions:

- **Google, with a key that has no billing**, may use what you send to improve its products, and people
  may review it. This is not so with billing turned on, nor in the European Economic Area, Switzerland
  and the United Kingdom.
- **Mistral** may use it to improve its services, unless you
  [turn that off](https://help.mistral.ai/en/articles/455207-can-i-opt-out-of-my-input-or-output-data-being-used-for-training)
  in your account.

DeepL receives it in Cologne, Germany, and Qwen in Singapore. For anything confidential, a model on your
computer sends nothing. The [privacy policy](privacy.md#third-party-processing) has the details and a link
to the terms of each provider.

## If it does not connect

A refused key, a network that lets nothing through and a connection that drops each have
[a section in Troubleshooting](troubleshooting.md#a-cloud-engine-does-not-work).
