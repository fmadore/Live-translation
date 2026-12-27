# Trial: Whisper on a Snapdragon laptop's NPU

A trial, not a feature. On a laptop with a Snapdragon processor, the app runs Whisper on the
processor, because Vulkan computes wrong answers on its graphics processor
([Whisper notes](../../docs/local-engines.md#graphics-processor)). These laptops also have an NPU,
a processor made for neural networks. The trial asks whether it could run Whisper Tiny, Base and
Small for the app: how fast, with what text, and what the app would have to ship. Nothing here is
built into the app.

Qualcomm publishes the three models ready for the NPU of the Snapdragon X Elite. `trial.py` runs
them on the app's two rehearsal recordings, in English and in French, and prints a report. What was
checked earlier without a Snapdragon is [below](#what-was-checked-without-the-laptop).

## Results

Snapdragon X Elite (`X1E80100`, 12 logical processors), Windows 11 build 26300, Qualcomm Hexagon NPU
driver `30.0.225.10000`, on mains power (80 %), 27 December 2026 (`numpy 2.5.5`, `onnxruntime 1.30.0`,
`onnxruntime-qnn 2.7.0`, Python 3.13.17 arm64). Times in ms (10 s English window; French is 10–15 %
longer due to more tokens):

| | encoder | a step | 10 s window | the same, computer busy | wrong words, en and fr | loading, first and again |
|---|---|---|---|---|---|---|
| Tiny | 26.5 | 2.85 | 183 | 439 | 0/57, 16/59 | 1.18 s, 0.80 s (294 MB) |
| Base | 49.0 | 4.95 | 301 | 723 | 0/57, 5/59 | 0.85 s, 1.05 s (420 MB) |
| Small | 123.6 | 13.18 | 680 | 1531 | 0/57, 0/59 | 1.20 s, 1.93 s (1038 MB) |

What to compare the times with:

- **whisper.cpp's in the app, on the same laptop** (6 CPU threads, plugged in): Tiny 0.37–0.42 s idle
  (1.35–1.40 s busy), Base 0.77–1.66 s idle (3.13–3.27 s busy), Small 2.62 s idle.
- **Cohere Nano's**: about 0.5 s for a 10-second window on four x64 cores, and far fewer errors
  than Whisper Small ([its trial](../cohere-transcribe/README.md)).
- **Qualcomm's own for the X Elite**, from the model cards: 24.8 ms for the encoder and 2.1 ms a
  step with [Tiny](https://huggingface.co/qualcomm/Whisper-Tiny), 45.9 and 3.5 ms with
  [Base](https://huggingface.co/qualcomm/Whisper-Base), 116.9 and 10.6 ms with
  [Small](https://huggingface.co/qualcomm/Whisper-Small). The English window takes 38 steps, so
  that would be about 0.11, 0.18 and 0.52 s.

### What the results say

All three models loaded and passed Windows' signature check on the first try without `QnnHtpPrepare.dll`
(93 MB). Small on the NPU is **3.9× faster than 6-thread CPU idle** (0.68 s vs 2.62 s), stays at
**1.53 s even beside 12 busy CPU processes**, and matches FP32 CPU accuracy word-for-word (0/57 en,
0/59 fr). On-battery performance, MSIX Store-sandbox DLL loading, and Qualcomm's AI Stack License terms
remain to be checked before building an NPU helper.

## Run it

On the laptop, with Windows 11, about 2 GB of free disk and 1 GB to download. The commands are for
PowerShell, and nothing needs a compiler.

**1. An ARM64 Python, and Microsoft's C++ runtime**, which ONNX Runtime needs:

```powershell
winget install --exact --id Python.Python.3.13 --architecture arm64
winget install --exact --id Microsoft.VCRedist.2015+.arm64
```

Close PowerShell and open it again, so that it finds `py`. The new Python also becomes the one that
`python` starts. A Python for Intel and AMD would run too, since Windows emulates it, but could not
reach the NPU: the trial stops and says so.

**2. The packages**, 90 MB, in an environment of their own. From the root of the repository:

```powershell
cd experiments\whisper-npu
py -V:3.13-arm64 -m venv .venv
.venv\Scripts\python.exe -m pip install -r requirements.txt
```

**3. The trial.** Plug the laptop in, close what keeps it busy, then:

```powershell
.venv\Scripts\python.exe trial.py
```

It first downloads the models, 860 MB, into `cache`. If the connection drops, run it again: it goes
on from where it stopped. The trial itself should then take about two minutes. For half of them it
keeps every logical processor busy on purpose, and the laptop feels slow.

**4. The report to paste back** goes from the line `Whisper trial, engine: npu` to the end.
`cache\report-npu.txt` holds a copy until the next run. It names the Windows build, the processor,
the NPU's driver, the power source and the packages, not the user, unless an error quotes the path
of a file.

Two more runs are worth having if there is time: the same program on the laptop's processor, which
downloads 1.4 GB more, and one model on battery, with the laptop unplugged.

```powershell
.venv\Scripts\python.exe trial.py --engine cpu
.venv\Scripts\python.exe trial.py --models base
```

`--help` lists the other options. Deleting `cache` and `.venv` gives the space back.

### Reading the report

- **Loading**: *first* reads the model from the disk, *again* finds it in Windows' memory, *busy* is
  beside the busy processes.
- **encoder** is the sound, once per window, and **a step** one token read by the decoder. There are
  four **steps** to begin, then one for each token of the text. **in all** goes from sound to text,
  so it also counts the spectrogram and the choice of each token. These are medians; **fastest** is
  the best run.
- **processor** is the processor time a window takes, all cores together. In its fastest mode the
  program keeps asking the NPU whether it has finished, so one core can count as busy meanwhile.
- **English, first** is the first window after loading, which may be slower.
- **wrong words** are counted over the whole recording, 21 or 23 seconds, against what the voice was
  given to read, without case or punctuation. The line below compares the text with what the same
  model writes on a processor in full precision.
- **Libraries used** answers what an app would have to ship. It leaves out `libQnnHtpV73Skel.so`,
  which runs on the NPU.

### If it does not work

Paste the message back in any case. What may help:

- **`py` is not found, or does not know `3.13-arm64`.** `py --list` shows the Pythons it knows. The
  new one can be called by its path:
  `& "$env:LocalAppData\Programs\Python\Python313-arm64\python.exe" -m venv .venv`. If winget only
  says that Python is there already, take "Windows installer (ARM64)" from
  [python.org](https://www.python.org/downloads/windows/).
- **"DLL load failed while importing onnxruntime_pybind11_state".** The C++ runtime of step 1 is
  missing. Microsoft's installer is <https://aka.ms/vc14/vc_redist.arm64.exe>.
- **"ONNX Runtime finds no NPU".** The Device Manager should list a Qualcomm Hexagon NPU under
  "Neural processors". Install what Windows Update offers, the optional updates too, and restart.
  Qualcomm's library is signed for Windows 11 24H2 and 25H2 (`winver` tells which it is).
- **"Whisper Tiny failed", or another model.** The lines below it are the errors of ONNX Runtime and
  Qualcomm's libraries, on a second try; `cache\messages.txt` has everything they said.
  `transportStatus: 9` means that Windows refused the
  [signature](https://docs.qualcomm.com/bundle/publicresource/80-63442-10/topics/htp_lib_loading.md)
  of the library that runs on the NPU. The driver may be too old: Microsoft asks for
  [30.0.140.0 or later](https://learn.microsoft.com/en-us/windows/ai/new-windows-ml/supported-execution-providers)
  for the same library, and the report gives its version. Qualcomm's newer runtime is worth a try:

  ```powershell
  .venv\Scripts\python.exe -m pip install onnxruntime-qnn==2.9.0
  .venv\Scripts\python.exe trial.py
  ```
- **"An Application Control policy has blocked this file".** Windows' Smart App Control can refuse
  libraries without a signature, such as numpy's. Leave it on: the trial cannot run there.

## Method

- **Window.** The first 10 seconds of each recording, timed five times, half a second apart, since a
  meeting's windows do not follow one another either. Whisper encodes 30 seconds whatever it is
  given.
- **Decoding.** Greedy, with the language given and without timestamps, blank and non-speech tokens
  suppressed as `generation_config.json` says. The app also asks for timestamps, and by default
  lets Whisper find the language.
- **Loading.** The model's files are dropped from Windows' memory before the first load.
- **Busy.** One process for each logical processor, each computing without a pause.
- **NPU.** Its fastest mode, `burst`, which holds it at full speed while a model is loaded. An app
  would ask for it window by window, to spare the battery. What the NPU refuses is an error, never
  done quietly by the processor. Every step hands the decoder the encoder's whole answer again,
  55 MB with Small. ONNX Runtime can share that memory with the NPU rather than copy it, which is
  not tried here.
- **Versions.** Qualcomm made the model files with QAIRT 2.51, its runtime for the NPU, for ONNX
  Runtime 1.30.0. `onnxruntime-qnn` 2.7.0 contains the same build of QAIRT (`v2.51.0.260929181845`,
  a number also found in the six model files), so those are the versions pinned. An older QAIRT may
  not read the files and a newer one should. The latest on 27 December 2026 were `onnxruntime-qnn`
  2.9.0, with QAIRT 2.53, and `onnxruntime` 1.32.0.
- **Downloads.** From fixed addresses, each checked against a SHA-256 written in `trial.py`. Only
  the encoder and the decoder are taken out of Qualcomm's archives. ONNX Runtime's telemetry is
  turned off.

## What was checked without the laptop

In a Linux x64 container without an NPU:

- **The program**, with ordinary exports of the same models on the processor (`--engine cpu`):
  spectrogram, prompt, decoding and text. Its spectrogram is that of Hugging Face's `transformers`,
  to within 0.0000002.
- **Qualcomm's files**, the ones for the X Elite, on the simulator of this NPU that Qualcomm puts in
  the x64 packages (`--engine simulator`). They load there and decode both recordings through the
  same code as on the laptop, at several minutes for each. With Tiny and English, the whole trial
  ran that way, up to its report.

  | wrong words | English, processor | English, simulator | French, processor | French, simulator |
  |---|---|---|---|---|
  | Tiny | 0 of 57 | 0, the same text | 15 of 59 | 16, two words apart |
  | Base | 0 | 0, the same text | 4 | 4, one comma apart |
  | Small | 0 | 0, the same text | 0 | 0, the same text |

- **Its Windows parts**, with the x64 Python 3.13 and 3.14 for Windows under Wine: the facts about
  the computer, the memory, the libraries used, the refusal of a wrong Python, the whole trial on
  the processor, and Qualcomm's Windows library loading Tiny on its simulator.
- **The packages**: pip finds each of them for Windows ARM64, for Python 3.12, 3.13 and 3.14.
- **Failures**: a model that crashes, fails or stops answering costs its part of the report and not
  the others', a damaged one is reported with the libraries' own errors, and Ctrl+C leaves no
  process behind.

What only the laptop can tell:

- every time, and the memory;
- whether the ARM64 libraries load, find the driver and pass Windows' signature check, and whether
  ONNX Runtime can map the model's files into memory, as it does on Windows ARM64 alone;
- whether the NPU writes what its simulator does;
- how all this goes in a real room. Two synthetic voices reading for 20 seconds say little of it.

## What it would take

### Files

Beside the helper program itself, for ARM64 only. The sizes are those of the pinned packages:

| file | MB | what for | licence | signed by |
|---|---|---|---|---|
| `onnxruntime.dll` | 18.4 | reads and runs the model | MIT | Microsoft |
| `onnxruntime_providers_qnn.dll` | 3.9 | takes it to Qualcomm's libraries | MIT | Qualcomm |
| `QnnHtp.dll`, `QnnSystem.dll`, `QnnHtpV73Stub.dll` | 7.9 | Qualcomm's runtime, on the processor | Qualcomm's | Qualcomm |
| `libQnnHtpV73Skel.so`, `libqnnhtpv73.cat` | 13.0 | the part that runs on the NPU, and its signature | Qualcomm's | Microsoft, in the `.cat` |

That is 43 MB, about 15 MB in a compressed package. `QnnHtpPrepare.dll`, 93 MB more, compiles
ordinary models on the computer. Ready-made ones should not need it: the report's `Libraries used`
will tell. `onnxruntime.dll` also needs Microsoft's C++ runtime, as in step 1.

Since the X Elite, Windows checks the signature of what runs on the NPU
([Qualcomm](https://docs.qualcomm.com/bundle/publicresource/80-63442-10/topics/htp_lib_loading.md)).
The `.so` and the `.cat` must therefore stay in one folder, unchanged. The app reaches these laptops
[through the Microsoft Store only](../../docs/installing.md), so only its ARM64 package would grow.
Whether the libraries load from inside a Store package remains to be tried.

### Models

117 MB on disk for Tiny, 201 for Base and 628 for Small, where the app's compressed ones take 32, 60
and 190. The app would download them as it does the others: 106, 181 and 573 MB from Qualcomm. A
file is made for one NPU. The X Elite and the 8-core X Plus take the same; the X2 Elite has its own.
Qualcomm also publishes Large v3 Turbo for the X Elite (2.0 GB), which the trial leaves out.

### Licences

- **The models**: Apache 2.0, by [their pages](https://huggingface.co/qualcomm/Whisper-Base).
  Whisper's vocabulary, 0.8 MB, is OpenAI's, under the MIT licence.
- **ONNX Runtime and its link to the NPU**: MIT. The notices of both packages would ship too.
- **Qualcomm's libraries**: Qualcomm's own "AI Stack License", `Qualcomm_LICENSE.pdf` in
  [the package](https://pypi.org/project/onnxruntime-qnn/2.7.0/). An app may distribute them "solely
  in object code format and as incorporated in Your software application". They may not be offered
  on their own, nor taken apart. Qualcomm "may at any time terminate this Agreement, without cause,
  upon notice", after which every copy must be deleted. The app's publisher answers for claims
  against Qualcomm, those over an app put in a store included. Some uses are forbidden (emotion
  recognition at work and in education, for one), and Qualcomm advises against a list of "high-risk"
  ones that names "education and vocational training" and "employment", where captions are often
  used. To be read in full before anything ships: this is a summary, not legal advice.

### Privacy

ONNX Runtime's official builds have telemetry on by default (`Privacy.md` in both packages). On
Windows it writes events that Windows may send to Microsoft, with the user's consent. None of the
libraries above links to a network library. An app would turn the telemetry off as it starts, or
build ONNX Runtime without it, and [its privacy policy](../../docs/privacy.md) would say so.

### Windows' own copy

From Windows 11 24H2, an app can ask Windows to fetch Qualcomm's part instead of shipping it
([Windows ML](https://learn.microsoft.com/en-us/windows/ai/new-windows-ml/supported-execution-providers)).
It would not distribute Qualcomm's libraries then, though it would still use them under
[Qualcomm's licence](https://learn.microsoft.com/en-us/windows/ai/new-windows-ml/third-party-notices).
But Windows decides the version, and the models depend on it. The
[one offered](https://github.com/microsoft/WindowsML/wiki/Windows-ML-Execution-Provider-Releases) on
27 December 2026 has QAIRT 2.48, too old for these files. The next, with 2.51, was announced for
that month.

### What Whisper on the NPU would do differently

- **Names and terms.** Qualcomm's decoder has room for 200 tokens, text included. The app's prompt
  can take 223 by itself, and each of its tokens would cost a step.
- **Timestamps.** The app uses them to remove what two windows repeat. The model can write them, for
  a few more steps, and the helper would have to apply Whisper's rules for them.
- **Language detection.** At most one more step.

## If the numbers are good

Good would be Base or Small well ahead of whisper.cpp on the same laptop, with a processor's text,
and the same times on a busy computer. The next step is then a helper program, as
`src-tauri/whisper-vulkan` and `src-tauri/transcribe-helper` are. It would speak the protocol of
`src-tauri/helper-common/src/protocol.rs`: `load` a model, `tokenize` the names, `decode` a window,
over standard input and output. A driver's crash would then end the helper and not the app, which
would go on with the processor, as it does when the graphics processor fails. Qualcomm publishes the
same models for its own C interface as well, which would spare ONNX Runtime, its 22 MB and its
telemetry.

The helper's manifest should set UTF-8 as its code page. ONNX Runtime's link to the NPU opens the
model through Windows' old one, and the app keeps its models under the user's own folder, whose name
can be in any alphabet. Under Wine, a model in a folder with a Japanese name crashed the program,
and loaded once the manifest said UTF-8.

What would rule it out:

- a text worse than the processor's;
- times no better than whisper.cpp's on the same laptop, or ruined when the computer is busy, which
  is when the NPU is needed;
- a first load of more than a few seconds, or failures with the drivers of Windows Update;
- Qualcomm's licence, if its terms cannot be accepted for a free app in a store.
