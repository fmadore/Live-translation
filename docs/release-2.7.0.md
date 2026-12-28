# Live Translation & Subtitles 2.7.0

Turn a recording into a transcript, save it as a Word document, and put captions on a second display.
Most of the rest comes from a
[review of the whole app](https://github.com/fmadore/Live-translation/blob/main/docs/app-review-2026-12-23.md)
on 23 December 2026. Saved setups, profiles and transcripts carry over unchanged.

## Download

| Your computer | Recommended | Or a file from this page |
| --- | --- | --- |
| **Windows 11**, Intel or AMD | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) | [Installer](https://github.com/fmadore/Live-translation/releases/download/v2.7.0/Live.Translation_2.7.0_x64-setup.exe), or the [MSI](https://github.com/fmadore/Live-translation/releases/download/v2.7.0/Live.Translation_2.7.0_x64_en-US.msi) for a PC you manage |
| **Windows 11**, ARM (Snapdragon) | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) | None: both installers are made for Intel and AMD |
| **macOS 15 or later**, Apple silicon | [Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754), or `brew install --cask fmadore/tap/live-translation` | [Disk image](https://github.com/fmadore/Live-translation/releases/download/v2.7.0/Live.Translation_2.7.0_aarch64.dmg), signed and notarised |
| **Linux**, x64 | | [.deb](https://github.com/fmadore/Live-translation/releases/download/v2.7.0/Live.Translation_2.7.0_amd64.deb) for Debian and Ubuntu, [.rpm](https://github.com/fmadore/Live-translation/releases/download/v2.7.0/Live.Translation_2.7.0_x86_64.rpm) for Fedora and openSUSE, or the [AppImage](https://github.com/fmadore/Live-translation/releases/download/v2.7.0/Live.Translation_2.7.0_amd64.AppImage) |

The two stores offer a new version once they have approved it, some days after this page. The Windows
installers and the Linux packages are not signed, so Windows shows a warning first:
[installing, step by step](https://live-translation.frederickmadore.com/installing.html).

The `.msixbundle` and `.msix` files listed under *Assets* are for the Microsoft Store, which signs
them. They are not for installing: Windows refuses them.

## New

- **Transcribe a recording.** An audio or video file becomes a transcript with times, by Whisper or
  Cohere on your computer: no key, no cost, nothing sent
  ([guide](https://live-translation.frederickmadore.com/recordings.html)).
- **Word export.** A `.docx` file with headings and styles. A session in two languages is a table, one
  beside the other ([guide](https://live-translation.frederickmadore.com/transcript-export.html)).
- **Captions on a second display**, off by default: the same captions, or one of two caption languages
  on each ([guide](https://live-translation.frederickmadore.com/caption-layout.html)).
- **Whisper on Snapdragon's Hexagon NPU** *(Windows ARM64 Microsoft Store package).* On Snapdragon
  X laptops, Whisper Tiny, Base and Small run automatically on the Hexagon NPU through the bundled
  `whisper-npu` helper when *Use the graphics processor* is on, freeing the processor for video
  calls and falling back to the processor for Large v3 Turbo or if the NPU is unavailable
  ([guide](https://live-translation.frederickmadore.com/local-whisper.html#graphics-processor)).
- **Test this computer** finds out which of your downloaded models keep up with live speech, and whether
  the graphics processor or Hexagon NPU helps
  ([guide](https://live-translation.frederickmadore.com/local-whisper.html#test-this-computer)).
- **Times in the transcript,** in the window, in the history and, if you want them, in exports.
- **DeepL** translates into 48 languages in place of 42, and follows a glossary and spoken terms from
  your DeepL account. It is still experimental.
- **A lost microphone or output is named,** with a button for the default device and, on Windows and
  macOS, one that opens the system's settings.

## Captions

- They stay readable over a white slide: the backing is even behind every row.
- A speaker who does not pause gets a new line every two or three sentences with Mistral and OpenAI.
- **With Whisper or Cohere on the computer, words appear while they are spoken** and are corrected as the
  sentence goes on. Until now a caption came whole, ten seconds or more after its first words. A switch
  under the model turns this off.
- Those captions also stay until the next one comes, cut a sentence in two less often, and no longer fall
  far behind when a video call or another program keeps the processor busy.
- With filler words hidden, an *um* on its own no longer takes the caption before it off the screen.
- A full stop that a cloud service sends late is no longer a caption of its own, and the next sentence
  keeps its original.
- **Windows:** showing hidden captions again no longer takes the keyboard from the slides, and the last
  words before a call goes quiet are captioned at once.
- **macOS and Linux:** rows are no longer cut in half, in the first caption or in *Stable reading*.

## Sessions

- F5 and Ctrl+R no longer reload the window, which lost the transcript. A window that is loaded again
  all the same finds the running session.
- If a cloud engine fails, the app offers to go on with offline Whisper in every case.
- A network that stands still for a moment delays the captions instead of losing words.
- The running cost of a **Gemini** session goes by its published price and the time. It could be far
  too low before. Every rate says on which day it was checked.
- Two sources with Whisper on the processor, or on a Mac, take about half the memory.
- **Only a key saved in the app counts.** One set in the environment for another tool is no longer used,
  nor billed.
- *Get a key* and the other links open in the browser.

## Transcript and history

- **Save and close** writes every caption on screen. With Whisper or Cohere far behind, one that came while
  you chose the file could be missing from it. The question now says how much sound is left, and **Cancel**
  waits for it.
- SRT files have no place for markers, and the app now says so before you save.
- The history keeps the spoken language you chose for subtitles, so its language filter finds them and Word
  checks the spelling in it.

## Linux

- System audio no longer stops after about three minutes, and follows a new default output.
- **A headset or webcam plugged in during a session no longer takes the place of system audio.** On a
  computer without a microphone, the app went on with the headset's.
- Under X11, captions stay in front of a full-screen presentation.
- The `.rpm` installs on openSUSE.

## Privacy and licences

- The first session with Gemini or Mistral now says what the company may do with the audio beyond the
  captions.
- An installed Windows app keeps a small log of its own problems on the computer. It is never sent and
  holds no captions, audio or keys, but a line can name an audio device or a folder.
- On Windows ARM64 (Microsoft Store package), `whisper-npu` bundles ONNX Runtime (MIT, telemetry
  disabled) and Qualcomm's QNN HTP runtime libraries under Qualcomm's AI Stack License (notices in
  `npu-runtime/Qualcomm_LICENSE.pdf` and `licenses/onnxruntime-qnn.txt`; turning off *Use the
  graphics processor* runs Whisper on the processor without loading QNN). Downloading Whisper Tiny,
  Base or Small on a Snapdragon laptop with a Hexagon NPU fetches Qualcomm AI Hub's verified
  precompiled archives (Apache 2.0) from `qaihub-public-assets.s3.us-west-2.amazonaws.com` alongside
  Hugging Face's model file.
- The [privacy policy](https://live-translation.frederickmadore.com/privacy.html), effective 27 December
  2026, covers these changes. No new permission or price.
