# Caption languages

Which spoken and translation languages each engine supports, how to find and pin the ones you use, and
what happens when an engine does not have yours. Current for the version after 2.6.0; 2.6.0 itself has 42
of DeepL's 48 languages.

The numbers are those that each provider or model gives. For subtitles, two providers publish no list:
Mistral, which counts 46 languages and dialects, and OpenAI, which stops the source when it does not
know the language you chose. Accuracy varies a lot from one language to another, and most have not been
tried with real speech in this app ([what has been](release-checks.md#caption-languages)): try yours
before an event.

| Engine | Caption language control |
| --- | --- |
| Gemini Live Translate | 78 searchable translation targets |
| OpenAI Realtime Translate | 13 searchable targets |
| DeepL Voice | 48 searchable targets; spoken language detected automatically |
| Qwen LiveTranslate | 60 searchable targets; spoken language detected automatically |
| On this computer — Whisper (subtitles) | 99 spoken languages or automatic detection; same-language subtitles |
| On this computer — Cohere Transcribe (subtitles) | 14 spoken languages or automatic detection; same-language subtitles |
| On this computer — Whisper (translation) | English only, translated from 99 spoken languages or automatic detection |
| Built-in demo | English/French script buttons only |
| Gemini Transcribe | 71 of Whisper's spoken languages or automatic detection; same-language subtitles |
| Mistral | Optional two-letter ISO 639-1 spoken-language hint (98 of Whisper's 99 languages, excluding Hawaiian), or automatic detection; same-language subtitles |
| OpenAI transcription | Optional spoken-language hint from the 99 Whisper languages, or automatic detection; same-language subtitles |

Choosing a caption language never changes the language of the app itself, which is English, French or
German (**Settings → App**).

Unsupported favourites stay visible in the list, disabled with a brief explanation. Searching also
turns up languages the current engine does not offer, listed below supported matches and disabled
with the same explanation—so typing "zul" under DeepL explains why rather than showing "No
matching languages". Switching engines preserves your chosen target: Start and Rehearse stay
blocked until you pick a supported language. Subtitles do not use the translation target but the
spoken language, which every subtitle engine lets you choose; switching back to translation restores
your earlier target.

Gemini subtitles offer the 71 of Whisper's languages that Google lists (see
[the spoken-language hint](gemini-live-api.md#the-spoken-language-hint)); a language outside that set
stays saved for Whisper and becomes automatic detection under Gemini. With automatic detection, the
live rail shows the language Gemini heard.

F2 swaps your first two pinned favourites while translation is stopped (or selects the first if
neither is active). With fewer than two pins, or if either pin is unsupported by the current
engine, F2 does nothing. In translation, Rehearse plays French for an English target and English
for all other targets. In subtitles, it plays French when the spoken language is French and
English otherwise, automatic detection included. Demo scripts and rehearsal audio are English and
French only.

## Speech already in the caption language

In a bilingual room, part of what is said needs no translation. Gemini Live Translate captions it as
it was said. OpenAI leaves it out: its guide says that the model tries not to translate speech that
is already in the output language, so there are no captions while someone speaks it. For such a room
choose Gemini. DeepL and Qwen do not document what they do with it.

## Finding and pinning a language

![The caption language field with eng typed: the languages that match, EN · English first with its star lit, and British English greyed out because Gemini does not support it, above the F2 hint and the closed Second caption language and Names and terms.](assets/guides/language-picker.webp)

- Focus/click opens the combobox and selects its displayed text for replacement.
- Type to filter; Up/Down navigate, Home/End jump, Enter selects a supported row.
- Escape discards the query and restores the selected value. Clicking outside or moving
  focus out closes the list. Tab does not trap focus.
- Tab from the input reaches the active row's pin button; Enter/Space toggles it. Other pin
  buttons remain clickable without adding 78 stops to the keyboard sequence.
- Accents and capitals do not matter, and a language can be found by its code, its English or
  localised name, its own name or another name it has.
