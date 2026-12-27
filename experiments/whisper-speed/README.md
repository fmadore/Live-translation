# Trial: how fast Whisper is on this computer

A trial, not a feature. It times the app's Whisper on one live window of ten seconds: with each
number of processor threads, alone and beside busy programs, and then the way the app decodes it. It
answers two questions that the app's choice of threads
([how it works](../../docs/local-engines.md#threads-and-other-programs)) rests on: how many threads
are best on a given processor, and what a video call beside the captions does to them. Nothing here is
built into the app, its lock file or its CI.

To find out which model keeps up on a computer, use the app's own
[Test this computer](../../docs/local-whisper.md#test-this-computer) instead. It takes a click, and
needs no compiler.

## Results

On four x64 cores (Intel Xeon at 2.10 GHz, one thread per core, Linux), 27 December 2026. The app starts
from two threads there, half the logical processors. Seconds for a window of ten seconds:

| model | busy programs | 1 | 2 | 3 | 4 | the app, from when they start | the app, after that | a preview |
|---|---|---|---|---|---|---|---|---|
| Tiny | 0 | 2.81 | 2.00 | 1.29 | 0.96 | 2.03 | 1.81 | 0.43 |
| Tiny | 2 | 4.72 | 2.02 | 5.34 | over 15 | 2.02 | 1.62 | 0.51 |
| Tiny | 4 | 4.36 | 3.68 | over 15 | over 15 | 6.70 | 3.92 | 0.83 |
| Base | 0 | 7.19 | 4.24 | 2.68 | 2.39 | 4.33 | 4.61 | 1.29 |
| Base | 2 | 7.75 | 3.58 | 6.73 | over 15 | 3.59 | 3.48 | 1.05 |
| Base | 4 | 7.15 | 6.76 | over 15 | over 15 | 14.32 | 10.01 | 2.83 |

- **Alone, every thread helps**, up to one for each core.
- **One thread too many costs far more than one too few.** With two of the four cores taken, two threads
  are as quick as before, three need twice to four times as long, and with four the window is given up:
  the thread that has lost its core holds up all the others
  ([why](../../docs/local-engines.md#threads-and-other-programs)). A window that takes minutes on a quick
  computer, as one measurement on a Snapdragon did, is what this looks like.
- **The app finds the right number by itself**, but for the first window after a call has begun, which it
  begins again with fewer threads. With every core taken it uses one thread. The times of one thread vary
  by a third from run to run then, with what the system gives it.
- **A preview** takes a quarter to a third of the time of a whole window.

*Test this computer* timed the six models on the same four cores with three threads, the language given.
For the 20.8 seconds of the English recording:

| | Tiny | Base | Small | Large v3 Turbo | Cohere Nano | Cohere |
|---|---|---|---|---|---|---|
| seconds | 5.2 | 9.9 | 36.8 | 174 | 4.3 | 10.1 |
| Tiny being 1 | 1 | 1.9 | 7.1 | 33 | 0.8 | 1.9 |

The app uses the second line to say whether a model that is not downloaded would keep up
(`src/lib/computerTest.ts`).

### On a Snapdragon

To be filled in with what the program prints there, plugged in and on battery.

## Run it on a Snapdragon

With Windows 11 on ARM, in the clone of this repository in which the app is built, from a Visual Studio
Developer PowerShell for ARM64. The tools are those of the app: Rust, Visual Studio's C++ build tools,
LLVM, CMake and Ninja ([Building](../../docs/local-engines.md#building)). Plug the laptop in, close
what keeps it busy, and:

```powershell
$env:CC = 'clang-cl'
$env:CXX = 'clang-cl'
$env:CXXFLAGS = '/EHsc'
$env:CMAKE_GENERATOR = 'Ninja'
$env:LIBCLANG_PATH = 'C:\Program Files\LLVM\bin'
cd experiments\whisper-speed
cargo run --release
```

The first run compiles for some minutes and downloads Tiny and Base (90 MB). The measurement itself then
takes a few minutes, for most of which it keeps part of the processor busy on purpose. Paste back all it
prints, from the line that names the processor. Then the same on battery, with the laptop unplugged:

```powershell
cargo run --release
```

And with a real call instead of the busy programs, during a Teams or Zoom meeting with video:

```powershell
cargo run --release -- --busy 0
```

On Linux and on a Mac, `cargo run --release` is enough.

| Option | Default | What it does |
|---|---|---|
| `--models` | `tiny,base` | Any of `tiny`, `base`, `small` and `turbo`, downloaded when they are first needed |
| `--threads` | `1,2,3,4,6,8,10,12` | The numbers of threads to try; those above the number of processors are left out |
| `--busy` | none, half and all | How many busy programs run beside it: one for each number |
| `--limit` | `15` | The seconds after which a window is given up |

## Reading the table

One line for each model and number of busy programs. Every time is in seconds, for a window of ten seconds
of speech, and the middle one of three. A model keeps up with one source when it needs less than ten, and
comfortably so when it needs five or less.

- **A number of threads**: with exactly as many, whatever else is running.
- **The app, from when they start**: the app counted the free cores just before the busy programs took them,
  and notices while it decodes. This is the first window after a call begins.
- **The app, after that**: the windows that follow.
- **A preview**: what the app decodes to show words while they are spoken, here of five seconds.

## Method

- The program is built from the app's own sources: the parameters of `src-tauri/whisper-vulkan/src/engine.rs`
  and the choice of threads of `src-tauri/helper-common/src/threads.rs`, with the same whisper.cpp and the
  same instruction sets (`.cargo/config.toml`).
- A window is the first ten seconds of the English rehearsal recording, with the language given.
- A busy program is a loop of multiplications, which takes all of the processor time that it is given. A
  video call takes less of it, but asks at every frame.
- The models are the files that the app downloads, checked against the same SHA-256.
