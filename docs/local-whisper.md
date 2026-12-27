# Offline captions with Whisper and Cohere

Caption speech on your own computer, with no account, no API key and, once a model is downloaded, no
connection. Whisper's models know 99 languages and can translate any of them into English.
[Cohere's](#cohere-transcribe) know 14, and are more accurate and faster in those. The same models
[transcribe recordings](recordings.md), and take over when a
[cloud engine stops](#when-a-cloud-engine-stops-continue-with-whisper).

## Using it

1. Choose **Subtitles**, the source of the sound, and **On this computer**. A new installation opens on
   this, with the Base model.
2. Choose the spoken language, or leave **Detect automatically**. Naming it helps with short sentences,
   and no time is lost guessing.
3. In the checklist, click the download button, which names the model and its size: **Download Base
   (57 MB)**. This is the only step that needs a connection. **Remove model**, under the list of models,
   frees the space again.
4. Click **Start**. Captions reach the overlay, the transcript and Zoom like those of any other engine.
5. At the end, click **Stop captions** and wait until **Finishing the transcript** is done: the last sentences may
   still be on their way. The counter shows how much sound is left, not how long it will take.

![The checklist before Start: Local transcription is required and offers Download Base (57 MB), System audio and Overlay placement can be tried, and the running cost reads Free.](assets/guides/whisper-download.webp)

Closing the app is not the same as Stop: it waits a few seconds for what is left and then drops the
rest. Click Stop first when you need the whole transcript. *From 2.7.0*, if the app asks whether to save
the transcript, it also says how much sound is left, and **Cancel** lets it finish.

## Which model

| Model | Download | Choose it when |
| --- | ---: | --- |
| Tiny | 31 MB | The computer is old or slow |
| Base | 57 MB | You want to start: it is a fair balance of speed and accuracy |
| Small | 182 MB | Base makes too many mistakes, or you translate into English |
| Large v3 Turbo | 547 MB | There is a [graphics processor](#graphics-processor), or time to spare, as with a recording |
| Cohere Nano | 503 MB | Your language is one of Cohere's 14: about as accurate as Large v3 Turbo, and much faster without a graphics processor |
| Cohere 2B | 1,340 MB | The same 14 languages in a noisy room, on a fast processor |

A model that is too heavy for the computer falls behind: the captions come later and later, though
nothing is lost. [Test yours](#test-this-computer) before the event, and
[go one size down](troubleshooting.md#captions-come-late) if the delay grows during one. The 99 languages
are not all understood equally well, and the smaller the model, the more it shows.

An interrupted download goes on where it stopped. If models cannot be downloaded from your network,
see [Troubleshooting](troubleshooting.md#the-model-does-not-download).

## Test this computer

*From 2.7.0*, **Test this computer**, under the model, finds out which of the models that you have
downloaded keep up with live speech on yours. Each transcribes a short recording that comes with the app.
That takes up to a minute per model, and nothing is sent or kept. The app then names the best model for
live captions, with a button that chooses it, and the best one for recordings. A table shows for each:

- **what it keeps up with:** two sources at once, as with *Both*, one source, or only recordings;
- **how long an hour of recording takes.**

Below it, you read how the [graphics processor](#graphics-processor) does here: whether it is faster than
the processor, writes the wrong words or fails. You also read how many threads the processor is best
given, which sessions use from then on. Where there is room for a better model than those you have, the
app names it.

![The panel after a test: Small is named best for live captions and Large v3 Turbo for recordings, above a button that chooses Small. In the table, Base and Small keep up with two sources, Large v3 Turbo with recordings only. The graphics processor is 2.1 times as fast as the processor.](assets/guides/computer-test.webp)

Before you test, close what else is working hard, and plug the laptop in if it will be plugged in at the
event: many are slower on battery. **Stop the test** ends one that is still running, and so does
**Start**. A large model may need some seconds to stop.

## Cohere Transcribe

Cohere Transcribe 2 is an open model by Cohere, in two sizes. It knows English, French, German, Italian,
Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese and Arabic. In a
trial with recordings of read speech in seven of them, Cohere Nano made about a third of the errors of
Whisper's Small, and wrote ten seconds of speech in half a second where Small took four.

Everything else about a session is the same, with these differences:

- It does not translate, and does not read [Names and terms](names-and-terms.md).
- It always runs on the processor, not on the graphics processor.
- A language that it does not know reads as automatic detection.

## Translation into English

Whisper can write in English what is said in any of its 99 languages. Choose **Live translation** and,
as the engine, **On this computer**.

- **English only.** For any other caption language, use a [cloud engine](cloud-engines.md). There is no
  second caption language.
- **Use Small.** Tiny and Base often mistranslate. Large v3 Turbo and Cohere's models cannot translate,
  and are not offered.
- **No original text.** Whisper returns the English alone, so neither the overlay nor the transcript can
  show what was said.

## When a cloud engine stops: continue with Whisper

An exhausted quota, a refused key or a lost connection can end a cloud session in the middle of an event.
A banner then offers to go on with the model on your computer, in the same session and the same
transcript.

- **It appears** when the provider ends the session, or after 30 seconds of **Reconnecting**. If the
  provider comes back first, the banner goes away.
- **Download a model beforehand.** The one you have chosen takes over if it can do the task, and
  otherwise the most accurate that you have.
- **The language may change.** Whisper translates only into English. For any other caption language the
  button reads **Continue in the spoken language**: the audience then reads what is said, not a
  translation.
- **The transcript says so**, with a marker at the moment of the change.
- **Afterwards**, that source stays on your computer and costs nothing. Your saved setup is unchanged.

It is not offered with two caption languages, during a rehearsal, or when no downloaded model knows the
spoken language.

## Graphics processor

**Use the graphics processor**, under the model, is on by default. It speeds up Whisper, Large v3 Turbo
above all, on every Mac with Apple silicon and on Windows and Linux computers with a graphics card or
integrated graphics. On Snapdragon X Windows laptops (Microsoft Store ARM64 package), it runs Whisper
Tiny, Base and Small on the Qualcomm Hexagon NPU automatically; downloading one of those models fetches
the NPU files alongside it (132 MB for Tiny, 230 MB for Base, 728 MB for Small), or you can click
**Download NPU files** beside **Remove model** after upgrading. Where no suitable graphics processor or
NPU is found, or if it fails, Whisper goes on with the processor, and the line under the switch says
which device the latest session used, and why.

Large v3 Turbo and Cohere's models run on the processor on Snapdragon laptops. On Windows ARM64,
the Qualcomm QNN runtime libraries bundled for the Hexagon NPU carry Qualcomm's AI Stack License
([terms summary](https://github.com/fmadore/Live-translation/blob/main/src-tauri/resources/licenses/onnxruntime-qnn.txt);
full text in the package under `npu-runtime/Qualcomm_LICENSE.pdf`); turning off **Use the graphics
processor** runs Whisper on the processor without loading them.

## What your computer needs

A processor with AVX2, which nearly every Intel Core and AMD Ryzen has, or, on ARM, a Snapdragon 850 or
later. Some inexpensive Celeron and Pentium laptops lack it. The app checks, and lists the
engines on your computer as unavailable if they cannot run; cloud engines work all the same.

## What to expect of the captions

- **Words appear while they are spoken** *from 2.7.0*, and are corrected as the sentence goes on. The first
  ones come within a second or two if you have chosen the spoken language, and after about four if the app
  detects it, since it needs to hear three seconds first. The finished caption takes their place ten
  seconds or more after its first words, and it is the one that the transcript and Zoom get. Up to 2.6.0,
  nothing is shown before it. A computer that is too slow for this shows finished captions only. To have
  only those, or to leave more of the processor to other programs, turn off **Show words as they are
  spoken**, under the model.
- **Silence and music are left out**, and so are most of the phrases that Whisper invents over noise.
  Some still get through: check a transcript before you share it.
- **A room that alternates between two languages** is followed when the language is left to be detected.
  A very short answer takes the language of the sentence before it.
- **With two sources**, the computer deals with them in turn, so it has twice the work.

[How the local engines run](local-engines.md) describes all of this for developers.
