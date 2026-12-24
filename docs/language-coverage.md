# Caption languages

Which languages each engine understands and writes, how to find yours in the list, and what happens when an
engine does not have it.

## Translation

| Engine | Writes captions in |
| --- | --- |
| Google Gemini | 78 languages |
| Qwen LiveTranslate | 60 languages |
| DeepL | 48 languages, or 42 up to version 2.6.0 |
| OpenAI | 13 languages |
| Whisper, on your computer | English, from any of 99 languages |

The home page has [the whole list](https://live-translation.frederickmadore.com/#languages), with the services
that translate into each. The four cloud engines recognise the language spoken by themselves. For Whisper you
can choose it or leave it to be detected.

## Subtitles in the language spoken

| Engine | Languages you can choose |
| --- | --- |
| Whisper, on your computer | 99 |
| Cohere Transcribe, on your computer | 14 |
| Google Gemini | 71 |
| Mistral | 98 |
| OpenAI | 99 |

Each of them can also detect the language. Choose it when you know it: short sentences come out better.
Leave it to be detected when the speakers change from one language to another. With Gemini, the window then
shows the language it hears.

Mistral and OpenAI publish no list of what they understand. Mistral counts 46 languages and dialects, and
OpenAI ends the session when it does not know the language you chose.

**Try yours before the event.** The numbers are those of each provider or model. Accuracy varies a lot from
one language to another, and most have not been tried with real speech in this app
([what has been](release-checks.md#caption-languages)).

## Speech already in the caption language

In a bilingual room, part of what is said needs no translation. Gemini captions it as it was said. OpenAI
leaves it out: its guide says that the model tries not to translate speech that is already in the output
language, so there are no captions while someone speaks it. For such a room choose Gemini. DeepL and Qwen do
not say what they do with it.

## Finding and pinning a language

![The caption language field with eng typed: the languages that match, EN · English first with its star lit, and British English greyed out because Gemini does not support it, above the F2 hint and the closed Second caption language and Names and terms.](assets/guides/language-picker.webp)

Click the caption language and type. A language is found by its code, by its name in English or in the
language of the app, or by its own name; capitals and accents do not matter. **Enter** takes the one that is
marked, and **Escape** keeps the one you had.

Languages that the engine does not have are greyed out below the others, with the reason: type "zul" under
DeepL, and Zulu is there to say so.

The star pins a language to the top of the list. From the keyboard, **Tab** goes from the field to the star
of the marked language, and **Enter** or **Space** pins it. **F2** changes between your first two pinned
languages while nothing is running, if the engine has both.

## When you change engine

Your caption language stays chosen. If the new engine does not have it, **Start** and **Rehearse** wait until
you choose another one. A spoken language that it does not know is detected instead. Subtitles are written in
the language spoken, so they leave your choice for translation as it was.

The language of the app itself is another setting: **Settings → App**, in English, French or German.

**Rehearse** and the built-in demo speak only French and English. A rehearsal of a translation plays the
French talk when you caption in English, and the English one otherwise. A rehearsal of subtitles plays French
if that is the spoken language you chose, and English otherwise.
