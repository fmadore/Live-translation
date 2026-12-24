# Names and terms

Speech engines misspell what they have never heard: a speaker's surname, an institution, an
acronym, the jargon of a field. The **Names and terms** list, collapsible under step 04 of the
setup, asks the engine to favour your spellings for the whole session.

![Step 04 showing Names and terms expanded with six sample entries, the Add field, Import from file, Export and Clear all.](assets/guides/names-and-terms.webp)

## Which engines read it

| Engine | How it is sent | Entries it reads |
| --- | --- | --- |
| Gemini subtitles (Transcribe Live 1) | `customVocabulary` | all, up to 1,000 |
| Gemini translation (Gemini 4 Live Translate) | `systemInstruction` | the first 100 |
| Mistral Voxtral | `context_bias` | the first 100 |
| OpenAI subtitles | `keywords` | the first 100 |
| Qwen LiveTranslate | translation phrases | the first 100 |
| Whisper, on this computer | its decoder prompt | as many as fit, often a few dozen ([details](local-whisper.md#names-and-terms)) |
| Cohere, on this computer | — | none |

OpenAI translation takes no list, and DeepL takes [its own](#with-deepl) instead. The list is
saved with your setup and in meeting profiles, and kept when you switch engines, so one list
serves every engine you use. Whisper reads it for [a recording](recordings.md) too.

Gemini subtitles document up to 1,000 terms. Gemini translation shares a 16,384-token context
window between its instructions and the audio, Mistral shares a 65,536-token window and refuses
a session that overflows it, and OpenAI subtitles and Qwen publish no count — so those four are
sent the first 100 entries. The setup says so once your list
is longer than the selected engine reads. **Put the names that matter most at the top.**

## Adding entries

- **One at a time:** type a name or term and press **Add**.
- **Several at once:** paste several lines into the same field. Each line becomes an entry; from
  a spreadsheet, each row's first cell.
- **From a file:** **Import from file…** reads a `.txt` file, one entry per line, or the first
  column of a `.csv` file, whether its cells are separated by commas, semicolons (as Excel saves
  them on a French or German Windows) or tabs; a separator inside quotes stays part of the entry.
  Files saved as UTF-8, UTF-16 or Excel's plain "CSV" keep their accents. A header row is read
  as an entry too: remove it from the list afterwards, or from the file before.

After a paste or an import the app says how many entries were added, and how many were left out
because they were already in the list, longer than 200 characters or beyond the list's 1,000.
Spellings that differ only in capitals are one entry: `UNESCO` and `Unesco` are not both kept.

## Finding, exporting and clearing

- From 30 entries on, a **Find in the list** field narrows what is shown, and the list scrolls in
  its own box.
- **Export…** saves the list as a text file, one entry per line, that **Import from file…** reads
  back: a way to move a list between computers or keep one per conference.
- **Clear all** empties the list after asking once.

The list cannot be changed while a session runs: changes apply from the next Start.

## With DeepL

*From the version after 2.6.0.*

DeepL reads no list from the app. It uses what you keep in your DeepL account, and does more with
it than favour a spelling:

- a **glossary** sets how a term is translated: *board* always becomes *conseil*;
- **spoken terms** set how a name is heard, and so written.

Make both on DeepL's website, signed in to the account your API key belongs to:
[glossaries](https://www.deepl.com/glossary) and
[spoken terms](https://www.deepl.com/en/voice/spoken-terms). With DeepL chosen, step 04 then
offers **Glossary and spoken terms** in place of the list. Opening it asks DeepL for the names of
those in your account; **Read my DeepL account** asks again after you have changed something
there. Choose one of each, or **None**. The choice is saved with your setup and in meeting
profiles, and applies from the next Start.

A glossary works from one language into another, and only for the pairs it has entries for. If it
has none into a caption language you chose, the setup says so, and those captions are translated
without it. Spoken terms are per spoken language, at most 300 characters each: keep them for the
names that matter most.

## Tips

- One name or term per entry. A whole sentence or a description helps less.
- Write each the way it should appear on screen: `Université Joseph Ki-Zerbo`, `IWAC`.
- The list goes to the selected cloud provider at Start, with the audio
  ([privacy policy](privacy.md)). Enter only names you are comfortable sharing with it.
