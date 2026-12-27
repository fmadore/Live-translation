"""Trial: Whisper Tiny, Base and Small on the NPU of a Snapdragon X Elite laptop.

    python trial.py                   the whole trial, about two minutes after the downloads
    python trial.py --models base     one model
    python trial.py --busy 0          without the second pass, made while the processor is busy
    python trial.py --engine cpu      the same program on the processor, without an NPU
    python trial.py --help            every option

It downloads the models into `cache` beside this file and prints a report to paste back.
It needs the packages of requirements.txt and, on the laptop, an ARM64 Python: see README.md.
"""

from __future__ import annotations

import argparse
import base64
import ctypes
import hashlib
import importlib.metadata
import importlib.util
import multiprocessing
import os
import platform
import re
import shutil
import signal
import statistics
import sys
import sysconfig
import time
import urllib.error
import urllib.request
import wave
import zipfile
from ctypes import wintypes
from pathlib import Path
from typing import NamedTuple, NoReturn

try:
    import numpy as np
except ImportError:
    np = None  # main() says what to install

HERE = Path(__file__).resolve().parent
RECORDINGS = HERE.parent.parent / "src-tauri" / "resources" / "fixtures"

RATE = 16_000
WINDOW_SECONDS = 10  # the app's longest window
FRAME_SECONDS = 30  # Whisper encodes 30 seconds whatever it is given
FFT, HOP, MELS = 400, 160, 80
CONTEXT = 200  # the tokens Qualcomm's decoder has room for
REST_SECONDS = 0.5  # before each window: in a meeting they do not follow one another
PATIENCE_SECONDS = 180  # without news of a model on the NPU, before giving it up

PROVIDER = "QNNExecutionProvider"
PACKAGES = ["numpy", "onnxruntime", "onnxruntime-qnn"]

# Whisper's special tokens, and those its generation_config.json forbids. The three models agree.
END, START, TRANSCRIBE, NO_TIMESTAMPS = 50257, 50258, 50359, 50363
FORBIDDEN_AT_START = [220, END]
# fmt: off
FORBIDDEN = [
    1, 2, 7, 8, 9, 10, 14, 25, 26, 27, 28, 29, 31, 58, 59, 60, 61, 62, 63, 90, 91, 92, 93, 359,
    503, 522, 542, 873, 893, 902, 918, 922, 931, 1350, 1853, 1982, 2460, 2627, 3246, 3253, 3268,
    3536, 3846, 3961, 4183, 4667, 6585, 6647, 7273, 9061, 9383, 10428, 10929, 11938, 12033, 12331,
    12562, 13793, 14157, 14635, 15265, 15618, 16553, 16604, 18362, 18956, 20075, 21675, 22520,
    26130, 26161, 26435, 28279, 29464, 31650, 32302, 32470, 36865, 42863, 47425, 49870, 50254,
    50258, 50358, 50359, 50360, 50361, 50362,
]
# fmt: on


class Language(NamedTuple):
    name: str
    token: int
    said: str  # what the recording says, from scripts/generate-rehearsal-fixtures.ps1


LANGUAGES = {
    "en": Language(
        "English",
        50259,
        "This is a rehearsal recording for the live caption system. A speaker is presenting to an "
        "audience, and every sentence is transcribed and shown on screen as it is spoken. Captions "
        "appear a moment after the words, and are corrected once the sentence becomes clear. Use "
        "this recording to check the overlay before the room fills up.",
    ),
    "fr": Language(
        "French",
        50265,
        "Ceci est un enregistrement de répétition pour le système de sous-titres en direct. Une "
        "oratrice s'adresse à un public, et chaque phrase est transcrite puis affichée à l'écran. "
        "Les sous-titres apparaissent juste après les mots, puis sont corrigés lorsque la phrase "
        "devient claire. Utilisez cet enregistrement pour régler l'affichage avant l'arrivée du "
        "public.",
    ),
}


class Download(NamedTuple):
    url: str
    size: int
    sha256: str


VOCABULARY = Download(
    "https://raw.githubusercontent.com/openai/whisper/839639a223b92ad61851baae9ad8a695ccb41ce5"
    "/whisper/assets/multilingual.tiktoken",
    816_730,
    "b34b360dbb493e781e479794586d661700670d65564001f23024971d1f2fa126",
)
QUALCOMM = "https://qaihub-public-assets.s3.us-west-2.amazonaws.com/qai-hub-models/models"
EXPORTS = "https://huggingface.co/onnx-community"


class Model(NamedTuple):
    """Sizes and SHA-256 of Qualcomm's archive for the NPU, and of two exports for the processor."""

    npu_archive: tuple[int, str]
    cpu_commit: str
    cpu_files: tuple[tuple[int, str], tuple[int, str]]


MODELS = {
    "tiny": Model(
        (105_834_458, "363bdffe049b61e58f4e856094fbc2e01e40c2213f95284b51511ebfe7fd243e"),
        "ff4177021cc41f7db950912b73ea4fdf7d01d8e7",
        (
            (32_904_992, "6642befb640f950d4a8cbbd17834d59e7e75f575b81ccf213e06b050623ab1dd"),
            (118_553_827, "8d20f4157407006e871d63ca0a3c54dddd7db33dfc4ee076960f1f8b2763ce3e"),
        ),
    ),
    "base": Model(
        (180_836_450, "e7ddfd14f60c7d1647b379479f9e08ec4cb6bdb04bb1b02353654d013aa29d21"),
        "27a07b4b52b3a4c5886134bb4320e93e1a4bbc7c",
        (
            (82_468_078, "a9f3b752833b49e880dec91ee5b6d936112be7c3ea07c221024ba493439f46fe"),
            (208_521_528, "514903744bb1b45803ec571af99b31110491c6f77b0a154825866995fb124b73"),
        ),
    ),
    "small": Model(
        (573_021_359, "55ef1b23484e19074e4cbe8f1118f1d6df65113d2fa8e7d031f584966db23300"),
        "36050c46d777d46dc4b5f43f6d90574fc38f8732",
        (
            (352_825_870, "b37cd6625dc36f9178ec7539a1876b9680ea26a910097e092be39dc766320c7b"),
            (615_324_301, "6ed5e35feaba79ad2e89b368ddc7b4ddaa3c00b4c37a664375d3428a76fecc6a"),
        ),
    ),
}

# What the same models write on a processor in full precision (`--engine cpu`, on x64), to compare
# the NPU's text with. In English the three make no mistake.
ON_A_PROCESSOR = {(name, "en"): LANGUAGES["en"].said for name in MODELS} | {
    ("tiny", "fr"): (
        "Ceci est un enregistrement de répétition pour le système de soutien de directe. Une "
        "oratrice s'adresse à un public et chaque phrase est transcrit depuis affiché à l'écran. "
        "Les soutienes raparesses juste après les mots, puis sont corrigés lorsque la phrase "
        "devient clair. Utilisez cet enregistrement pour régler la fichage avant la rivée du "
        "public."
    ),
    ("base", "fr"): (
        "Ceci est un enregistrement de répétition pour le système de sous-titres en direct. Une "
        "oratrice adresse à un public et chaque phrase est transcrite puis affichée à l'écran. "
        "Les sous-titres apparaissent juste après les mots, puis sont corriger lorsque la phrase "
        "devient claire. Utilisez cet enregistrement pour régler la fichage avant l'arrivée du "
        "public."
    ),
    ("small", "fr"): (
        "Ceci est un enregistrement de répétition pour le système de sous-titres en direct. Une "
        "oratrice s'adresse à un public et chaque phrase est transcrite puis affichée à l'écran. "
        "Les sous-titres apparaissent juste après les mots, puis sont corrigés lorsque la phrase "
        "devient claire. Utilisez cet enregistrement pour régler l'affichage avant l'arrivée du "
        "public."
    ),
}


# The sound


def read_recording(language: str) -> np.ndarray:
    with wave.open(str(RECORDINGS / f"rehearsal-{language}.wav")) as recording:
        if recording.getparams()[:3] != (1, 2, RATE):
            raise ValueError("the recordings must be 16-bit, one channel, 16 kHz")
        samples = np.frombuffer(recording.readframes(recording.getnframes()), "<i2")
    return samples.astype(np.float32) / 32768


def mel_filters() -> np.ndarray:
    """Slaney's 80 triangles from 0 to 8 kHz, over the 201 frequencies of a 400-point FFT."""

    def to_mel(hertz: np.ndarray) -> np.ndarray:
        high = 15 + 27 * np.log(np.maximum(hertz, 1000) / 1000) / np.log(6.4)
        return np.where(hertz < 1000, hertz * 3 / 200, high)

    def to_hertz(mel: np.ndarray) -> np.ndarray:
        return np.where(mel < 15, mel * 200 / 3, 1000 * 6.4 ** ((mel - 15) / 27))

    edges = to_hertz(np.linspace(0, to_mel(np.float64(RATE / 2)), MELS + 2))
    left, middle, right = edges[:-2, None], edges[1:-1, None], edges[2:, None]
    frequencies = np.linspace(0, RATE / 2, FFT // 2 + 1)
    rising = (frequencies - left) / (middle - left)
    falling = (right - frequencies) / (right - middle)
    return np.maximum(np.minimum(rising, falling), 0) * 2 / (right - left)


def log_mel(samples: np.ndarray, filters: np.ndarray) -> np.ndarray:
    """What Whisper listens to: 80 bands, every 10 ms, always over 30 seconds."""
    before = samples[FFT // 2 : 0 : -1]  # Whisper begins with a mirror image of the sound
    sound = np.concatenate([before, samples, np.zeros(FFT)])
    slices = np.lib.stride_tricks.sliding_window_view(sound, FFT)[::HOP]
    power = np.abs(np.fft.rfft(slices * np.hanning(FFT + 1)[:-1], axis=1)) ** 2
    mel = np.full((MELS, FRAME_SECONDS * RATE // HOP), 1e-10)  # silence after the sound
    mel[:, : len(slices)] = np.maximum(filters @ power.T, 1e-10)
    mel = np.log10(mel)
    mel = np.maximum(mel, mel.max() - 8)
    return ((mel + 4) / 4)[None].astype(np.float32)


# The models


class Engine:
    """A Whisper encoder and decoder.

    `encode(mel)` begins a window. `step(token, position)` then reads the tokens one by one and
    gives, for every token of the vocabulary, its score as the one that follows.
    """

    files: tuple[str, str]
    providers: list[str] | None = None

    def __init__(self, folder: Path) -> None:
        self.folder = folder
        self.runtime = start_runtime()
        self.options = self.runtime.SessionOptions()

    def load(self) -> None:
        self.sound = self.past = self.encoder = self.decoder = None  # the model loaded before
        # Without `enable_fallback=0` ONNX Runtime would quietly go on without the NPU.
        self.encoder, self.decoder = (
            self.runtime.InferenceSession(
                self.folder / file, self.options, self.providers, enable_fallback=0
            )
            for file in self.files
        )


class NpuEngine(Engine):
    """Qualcomm's precompiled models, on the NPU or on Qualcomm's simulator of it.

    The encoder gives the keys and values that the decoder's layers take from the sound. The
    decoder reads one token at a time. Its own keys and values have room for 199 tokens and shift
    to the left at each step, so the mask opens from the right.
    """

    files = ("encoder.onnx", "decoder.onnx")

    def __init__(self, folder: Path, simulated: bool) -> None:
        super().__init__(folder)
        self.options.add_session_config_entry("session.disable_cpu_ep_fallback", "1")
        # Qualcomm's library by name: given its path, ONNX Runtime fails on one with an accent.
        self.options.add_provider_for_devices(
            npu_devices(self.runtime, simulated)[:1],
            {"backend_type": "htp", "htp_performance_mode": "burst"},
        )

    def load(self) -> None:
        super().load()
        self.value = self.runtime.OrtValue.ortvalue_from_numpy
        self.sound_names = [tensor.name for tensor in self.encoder.get_outputs()]
        self.output_names = [tensor.name for tensor in self.decoder.get_outputs()]
        self.no_past = {
            tensor.name: self.value(np.zeros(tensor.shape, np.float16))
            for tensor in self.decoder.get_inputs()
            if "_cache_self_" in tensor.name
        }

    def encode(self, mel: np.ndarray) -> None:
        given = {"input_features": self.value(mel.astype(np.float16))}
        values = self.encoder.run_with_ort_values(self.sound_names, given)
        self.sound = dict(zip(self.sound_names, values, strict=True))
        self.past = self.no_past
        self.mask = np.full((1, 1, 1, CONTEXT), -100, np.float16)

    def step(self, token: int, position: int) -> np.ndarray:
        self.mask[..., CONTEXT - 1 - position] = 0
        given = {
            "input_ids": self.value(np.array([[token]], np.int32)),
            "position_ids": self.value(np.array([position], np.int32)),
            "attention_mask": self.value(self.mask),
            **self.past,
            **self.sound,
        }
        values = self.decoder.run_with_ort_values(self.output_names, given)
        answers = dict(zip(self.output_names, values, strict=True))
        scores = answers.pop("logits").numpy().reshape(-1)
        self.past = {name.replace("_out", "_in"): value for name, value in answers.items()}
        return scores.astype(np.float32)


class CpuEngine(Engine):
    """Ordinary ONNX exports of the same models, in full precision, on the processor."""

    files = ("encoder_model.onnx", "decoder_model_merged.onnx")
    providers = ["CPUExecutionProvider"]

    def __init__(self, folder: Path, threads: int) -> None:
        super().__init__(folder)
        self.options.intra_op_num_threads = threads

    def load(self) -> None:
        super().load()
        self.output_names = [tensor.name for tensor in self.decoder.get_outputs()]
        self.no_past = {
            tensor.name: np.zeros((1, tensor.shape[1], 0, tensor.shape[3]), np.float32)
            for tensor in self.decoder.get_inputs()
            if tensor.name.startswith("past_key_values")
        }

    def encode(self, mel: np.ndarray) -> None:
        self.sound = self.encoder.run(None, {"input_features": mel})[0]
        self.past = dict(self.no_past)

    def step(self, token: int, position: int) -> np.ndarray:
        given = {
            "input_ids": np.array([[token]], np.int64),
            "encoder_hidden_states": self.sound,
            "use_cache_branch": np.array([position > 0]),
            **self.past,
        }
        answers = dict(zip(self.output_names, self.decoder.run(None, given), strict=True))
        scores = answers.pop("logits").reshape(-1)
        for name, value in answers.items():
            # The keys and values of the sound are only worth keeping from the first step.
            if position == 0 or ".decoder." in name:
                self.past[name.replace("present", "past_key_values")] = value
        return scores


def start_runtime():
    """ONNX Runtime, without the telemetry that its official builds have on by default."""
    os.environ["ORT_DISABLE_TELEMETRY"] = "1"  # enough on Linux and macOS
    import onnxruntime

    onnxruntime.disable_telemetry_events()  # for Windows
    onnxruntime.set_default_logger_severity(3)
    return onnxruntime


def npu_devices(runtime, simulated: bool) -> list:
    """The NPU as ONNX Runtime sees it. Off Snapdragon, the package holds a simulator instead."""
    import onnxruntime_qnn

    runtime.register_execution_provider_library(PROVIDER, onnxruntime_qnn.get_library_path())
    kinds = runtime.OrtHardwareDeviceType
    wanted = kinds.CPU if simulated else kinds.NPU
    devices = [device for device in runtime.get_ep_devices() if device.ep_name == PROVIDER]
    return [device for device in devices if device.device.type == wanted]


# From sound to text


class Window(NamedTuple):
    """One stretch of sound, recognised. The times are in milliseconds."""

    encoder: float
    step: float
    steps: int
    total: float
    processor: float
    text: str


def recognise(
    engine: Engine, samples: np.ndarray, language: str, filters: np.ndarray, words: list[bytes]
) -> Window:
    """Greedy decoding: the likeliest token each time, until the model says it has finished."""
    started, busy_before = time.perf_counter(), time.process_time()
    mel = log_mel(samples, filters)
    listening = time.perf_counter()
    engine.encode(mel)
    encoded = time.perf_counter()
    prompt = [START, LANGUAGES[language].token, TRANSCRIBE, NO_TIMESTAMPS]
    tokens = list(prompt)
    in_steps, position = 0.0, 0
    while position < min(len(tokens), CONTEXT - 1):
        before = time.perf_counter()
        scores = engine.step(tokens[position], position)
        in_steps += time.perf_counter() - before
        position += 1
        if position < len(prompt):
            continue
        scores[FORBIDDEN] = -np.inf
        scores[NO_TIMESTAMPS:] = -np.inf
        if position == len(prompt):
            scores[FORBIDDEN_AT_START] = -np.inf
        likeliest = int(scores.argmax())
        if likeliest != END:
            tokens.append(likeliest)
    text = b"".join(words[token] for token in tokens[len(prompt) :] if token < END)
    return Window(
        encoder=(encoded - listening) * 1000,
        step=in_steps / position * 1000,
        steps=position,
        total=(time.perf_counter() - started) * 1000,
        processor=(time.process_time() - busy_before) * 1000,
        text=text.decode("utf-8", "replace").strip(),
    )


def read_vocabulary(path: Path) -> list[bytes]:
    """The bytes each token stands for. A letter with an accent can take two tokens."""
    return [base64.b64decode(line.split()[0]) for line in path.read_bytes().splitlines()]


def wrong_words(heard: str, said: str) -> tuple[int, int]:
    """Words changed, missing or added, out of how many. Case and punctuation do not count."""
    ours, theirs = (re.findall(r"\w+", text.lower()) for text in (heard, said))
    row = list(range(len(theirs) + 1))
    for i, word in enumerate(ours, 1):
        diagonal, row[0] = row[0], i
        for j, other in enumerate(theirs, 1):
            change = diagonal + (word != other)
            diagonal, row[j] = row[j], min(change, row[j] + 1, row[j - 1] + 1)
    return row[-1], len(theirs)


# What runs in processes of its own, so that a crash in a driver costs one model and not the trial


def ask(target, *arguments, busy: int = 0, patience: float | None = None, tell=print):
    """Runs `target(link, *arguments)` in a new process and gives its answer.

    It can send news ("doing"), and ask for the computer to be made busy ("busy").
    """
    context = multiprocessing.get_context("spawn")
    ours, theirs = context.Pipe()
    helpers = [context.Process(target=target, args=(theirs, *arguments), daemon=True)]
    helpers[0].start()
    theirs.close()
    try:
        while ours.poll(patience):
            kind, news = ours.recv()
            if kind == "doing":
                tell(news)
            elif kind == "busy":
                ready = context.Semaphore(0)
                for _ in range(busy):
                    helpers.append(context.Process(target=keep_busy, args=(ready,), daemon=True))
                    helpers[-1].start()
                for _ in range(busy):
                    ready.acquire(timeout=30)
                ours.send(None)
            else:
                return kind, news
        return "failed", f"no news for {patience:.0f} seconds"
    except (EOFError, OSError):
        helpers[0].join(10)
        return "failed", f"its process stopped with code {helpers[0].exitcode or 0:#x}"
    finally:
        for helper in helpers:
            helper.kill()
            helper.join(10)


def answer(link, work, *arguments) -> None:
    """Sends back what `work` finds, or the reason why it could not."""
    signal.signal(signal.SIGINT, signal.SIG_IGN)  # Ctrl+C is for the trial, which ends this one
    try:
        link.send(("done", work(link, *arguments)))
    except Exception as error:  # noqa: BLE001 (it is reported, whatever it is)
        link.send(("failed", f"{type(error).__name__}: {error}"))


def keep_busy(ready) -> None:
    """Keeps one logical processor working, until the trial ends it or stops."""
    signal.signal(signal.SIGINT, signal.SIG_IGN)
    numbers = np.linspace(0, 1, 250_000)
    trial = multiprocessing.parent_process()
    ready.release()
    while trial.is_alive():
        for _ in range(100):
            np.sqrt(np.add(numbers, 1, out=numbers), out=numbers)


def look_for_npu(link, simulated: bool) -> list[str]:
    """The names ONNX Runtime gives to what it can use, empty without an NPU."""
    devices = [found.device for found in npu_devices(start_runtime(), simulated)]
    return [device.metadata.get("Description") or device.vendor for device in devices]


def measure(link, name: str, engine_name: str, folder: Path, options: dict) -> dict:
    """The whole trial of one model."""
    words = read_vocabulary(folder / "multilingual.tiktoken")
    filters = mel_filters()
    recordings = {language: read_recording(language) for language in options["languages"]}

    def doing(what: str) -> None:
        link.send(("doing", f"Whisper {name.capitalize()}: {what}"))

    def load() -> float:
        started = time.perf_counter()
        engine.load()
        return time.perf_counter() - started

    def windows(language: str, count: int) -> list[Window]:
        results = []
        for _ in range(count):
            time.sleep(REST_SECONDS)
            sound = recordings[language][: WINDOW_SECONDS * RATE]
            results.append(recognise(engine, sound, language, filters, words))
        return results

    doing("loading")
    started = time.perf_counter()
    if engine_name == "cpu":
        engine = CpuEngine(folder / "cpu" / name, options["threads"])
    else:
        engine = NpuEngine(folder / "npu" / name, engine_name == "simulator")
    found = {"runtime": time.perf_counter() - started, "rows": [], "texts": {}}
    for file in engine.folder.iterdir():
        forget(file)
    found["loads"] = [load(), load()]

    doing("recognising")
    language = options["languages"][0]
    found["rows"].append((language, "first", windows(language, 1)))
    for language in recordings:
        found["rows"].append((language, "", windows(language, options["runs"])))
        whole = recognise(engine, recordings[language], language, filters, words)
        found["texts"][language] = whole.text
    if options["busy"]:
        doing(f"recognising beside {options['busy']} busy processes")
        link.send(("busy", None))
        link.recv()
        found["loads"].append(load())
        for language in recordings:
            found["rows"].append((language, "busy", windows(language, options["runs"])))
    found["memory"] = peak_memory()
    found["libraries"] = loaded_libraries()
    return found


def try_again(link, folder: Path, simulated: bool, messages: Path) -> None:
    """The first steps of a window, with all that the libraries have to say sent to a file."""
    os.dup2(os.open(messages, os.O_WRONLY | os.O_CREAT | os.O_TRUNC), 2)
    engine = NpuEngine(folder, simulated)
    engine.runtime.set_default_logger_severity(0)  # Qualcomm's errors only come out at this level
    engine.load()
    engine.encode(np.zeros((1, MELS, FRAME_SECONDS * RATE // HOP), np.float32))
    engine.step(START, 0)


def explain(name: str, engine: str, cache: Path) -> list[str]:
    """Tries a model that failed once more, and gives what the libraries say of it."""
    folder, messages = cache / "npu" / name, cache / "messages.txt"
    messages.write_bytes(b"")
    show(f"Whisper {name.capitalize()}: it failed, trying again for the reason")
    simulated = engine == "simulator"
    outcome, _ = ask(answer, try_again, folder, simulated, messages, patience=PATIENCE_SECONDS)
    said = messages.read_bytes().replace(b"\0", b"")  # ONNX Runtime can write UTF-16 on Windows
    lines = said.decode("utf-8", "replace").splitlines()
    reasons = [line for line in lines if "[E:" in line or "<E>" in line]
    if outcome == "failed" and not reasons:
        reasons = lines[-1:]  # what it was doing when it stopped
    reasons = [re.sub(r"\x1b\[[\d;]*m", "", line).split("] ", 1)[-1].strip() for line in reasons]
    if outcome == "done":
        reasons.append("A second try worked.")
    return [f"  {reason[:300]}" for reason in dict.fromkeys(reasons)][:12]


# The computer


def kernel32():
    """Windows' own library, told of the types that ctypes would otherwise cut to 32 bits."""
    library = ctypes.WinDLL("kernel32", use_last_error=True)
    handle, pointer, number = wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD
    library.GetCurrentProcess.restype = library.CreateFileW.restype = handle
    library.CloseHandle.argtypes = [handle]
    library.CreateFileW.argtypes = [
        wintypes.LPCWSTR, number, number, pointer, number, number, handle,
    ]  # fmt: skip
    library.IsWow64Process2.argtypes = [handle, pointer, pointer]
    library.K32GetProcessMemoryInfo.argtypes = [handle, pointer, number]
    library.K32EnumProcessModules.argtypes = [handle, pointer, number, pointer]
    library.GetModuleFileNameW.argtypes = [pointer, wintypes.LPWSTR, number]
    return library


def architectures() -> tuple[str, str]:
    """That of this Python, then that of the computer: they differ when Windows emulates x64."""
    names = {"amd64": "x64", "x86_64": "x64", "aarch64": "arm64", 0x8664: "x64", 0xAA64: "arm64"}
    python = sysconfig.get_platform().rsplit("-", 1)[-1]
    computer = platform.machine().lower()
    if os.name == "nt":
        system, emulated, native = kernel32(), wintypes.USHORT(), wintypes.USHORT()
        process = system.GetCurrentProcess()
        if system.IsWow64Process2(process, ctypes.byref(emulated), ctypes.byref(native)):
            computer = native.value
    return names.get(python, python), names.get(computer, str(computer))


def registry(path: str, value: str) -> str | None:
    import winreg

    try:
        with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, path) as key:
            return str(winreg.QueryValueEx(key, value)[0]).strip()
    except OSError:
        return None


def npu_driver() -> str:
    """The name and version of the NPU's driver, as in the Device Manager."""
    neural_processors = "{f01a9d53-3ff6-48d2-9f97-c8a7004be10c}"
    path = rf"SYSTEM\CurrentControlSet\Control\Class\{neural_processors}\0000"
    name, version = registry(path, "DriverDesc"), registry(path, "DriverVersion")
    return f"{name}, driver {version}" if name else "no driver found"


def power() -> str:
    """Laptops slow down on battery, so a report has to say."""
    status = (ctypes.c_ubyte * 12)()  # a SYSTEM_POWER_STATUS
    kernel32().GetSystemPowerStatus(status)
    source = {0: "on battery", 1: "on mains power"}.get(status[0], "power source unknown")
    charge = f", charged at {status[2]} %" if status[2] <= 100 else ""
    return source + charge + (", energy saver on" if status[3] == 1 else "")


def describe_computer(npu: list[str]) -> list[str]:
    python, computer = architectures()
    emulated = "" if python == computer else f", emulated on {computer}"
    lines = [f"Python {platform.python_version()} {python}{emulated}"]
    if os.name == "nt":
        build = sys.getwindowsversion().build
        path = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0"
        processor = registry(path, "ProcessorNameString")
        lines.insert(0, f"Windows {'11' if build >= 22000 else '10'} build {build}, {power()}")
        lines.append(f"NPU: {npu_driver()}")
    else:
        processor = platform.processor() or platform.machine()
        lines.insert(0, f"{platform.system()} {platform.release()}")
    lines.insert(1, f"{processor}, {os.cpu_count()} logical processors")
    installed = {package: version(package) for package in PACKAGES}
    lines.append(", ".join(f"{package} {found}" for package, found in installed.items() if found))
    if npu:
        lines.append(f"ONNX Runtime found: {', '.join(npu)}")
    return lines


def version(package: str) -> str | None:
    try:
        return importlib.metadata.version(package)
    except importlib.metadata.PackageNotFoundError:
        return None


def forget(path: Path) -> None:
    """Asks the system to drop the file from memory, so that the next load reads the disk."""
    if os.name == "nt":
        # Windows empties its cache of a file that is opened to be read without one.
        read, share, existing, no_buffering = 0x80000000, 7, 3, 0x20000000
        system = kernel32()
        system.CloseHandle(
            system.CreateFileW(str(path), read, share, None, existing, no_buffering, None)
        )
    elif hasattr(os, "posix_fadvise"):
        with path.open("rb") as file:
            os.posix_fadvise(file.fileno(), 0, 0, os.POSIX_FADV_DONTNEED)


def peak_memory() -> int | None:
    """The most memory this process has held, in bytes."""
    if os.name != "nt":
        import resource

        unit = 1 if sys.platform == "darwin" else 1024
        return resource.getrusage(resource.RUSAGE_SELF).ru_maxrss * unit
    # A PROCESS_MEMORY_COUNTERS: two 32-bit numbers, then the peak, then seven more sizes.
    counters = (ctypes.c_size_t * 9)()
    system = kernel32()
    size = ctypes.sizeof(counters)
    system.K32GetProcessMemoryInfo(system.GetCurrentProcess(), counters, size)
    return counters[1]


def loaded_libraries() -> list[str]:
    """The files of ONNX Runtime and Qualcomm this process used: what an app would have to ship."""
    paths = []
    if os.name == "nt":
        system = kernel32()
        modules, size = (ctypes.c_void_p * 1024)(), wintypes.DWORD()
        system.K32EnumProcessModules(
            system.GetCurrentProcess(), modules, ctypes.sizeof(modules), ctypes.byref(size)
        )
        name = ctypes.create_unicode_buffer(1024)
        for module in modules[: size.value // ctypes.sizeof(ctypes.c_void_p)]:
            system.GetModuleFileNameW(module, name, len(name))
            paths.append(Path(name.value))
    elif Path("/proc/self/maps").exists():
        maps = Path("/proc/self/maps").read_text().splitlines()
        paths = [Path(line.split(maxsplit=5)[5]) for line in maps if ".so" in line]
    ours = re.compile(r"onnxruntime|qnn|cdsprpc|msvcp|vcruntime", re.IGNORECASE)
    found = {path.name: path for path in paths if ours.search(path.name)}
    return [f"{name} {found[name].stat().st_size / 1e6:.1f} MB" for name in sorted(found)]


# The downloads


def fetch(download: Download, path: Path, label: str) -> None:
    """Downloads a file unless it is there, from where it stopped if it had begun."""
    if path.exists():
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    part = path.with_name(path.name + ".part")
    for attempt in range(4):
        try:
            receive(download, part, label)
            break
        except (OSError, urllib.error.URLError) as error:
            if attempt == 3:
                stop(f"The download of {label} failed: {error}\n{download.url}")
            time.sleep(3 * 2**attempt)
    with part.open("rb") as file:
        found = hashlib.file_digest(file, "sha256").hexdigest()
    if found != download.sha256:
        part.unlink()
        stop(
            f"The download of {label} is not the file this trial was written for, so it was "
            f"deleted.\n{download.url}\nExpected SHA-256 {download.sha256}, found {found}.\n"
            "Run the trial again. If it happens twice, the file has changed: do not use it."
        )
    part.replace(path)


def receive(download: Download, part: Path, label: str) -> None:
    """Adds to `part` what is missing of the file. Nothing is said of the computer or its user."""
    here = part.stat().st_size if part.exists() else 0
    if here >= download.size:
        return
    headers = {"User-Agent": "whisper-npu-trial", "Range": f"bytes={here}-"}
    request = urllib.request.Request(download.url, headers=headers)
    with urllib.request.urlopen(request, timeout=60) as response, part.open("ab") as file:
        if response.status != 206:
            file.truncate(0)
            here = 0
        while piece := response.read(1 << 20):
            file.write(piece)
            here += len(piece)
            show(f"Downloading {label}: {here / 1e6:.0f} of {download.size / 1e6:.0f} MB")
    if here < download.size:
        raise OSError("the connection was cut")


def prepare(name: str, engine: str, cache: Path) -> None:
    """Puts a model's files in the cache."""
    model, label = MODELS[name], f"Whisper {name.capitalize()}"
    if engine == "cpu":
        folder = f"{EXPORTS}/whisper-{name}/resolve/{model.cpu_commit}/onnx"
        for file, facts in zip(CpuEngine.files, model.cpu_files, strict=True):
            fetch(Download(f"{folder}/{file}", *facts), cache / "cpu" / name / file, label)
        return
    folder = cache / "npu" / name
    if folder.exists():
        return
    archive = f"whisper_{name}-precompiled_qnn_onnx-float-qualcomm_snapdragon_x_elite.zip"
    url = f"{QUALCOMM}/whisper_{name}/releases/v0.70.0/{archive}"
    fetch(Download(url, *model.npu_archive), cache / archive, label)
    show(f"Unpacking {label}")
    unpack(cache / archive, folder)
    (cache / archive).unlink()


def unpack(archive: Path, folder: Path) -> None:
    """Takes the encoder and the decoder out of Qualcomm's archive, and nothing else."""
    half_done = folder.with_name(folder.name + ".part")
    shutil.rmtree(half_done, ignore_errors=True)
    half_done.mkdir(parents=True)
    with zipfile.ZipFile(archive) as contents:
        for file in ("encoder.onnx", "encoder.bin", "decoder.onnx", "decoder.bin"):
            inside = f"{archive.stem}/{file.split('.')[0]}_onnx/{file}"
            with contents.open(inside) as source, (half_done / file).open("wb") as target:
                shutil.copyfileobj(source, target, 1 << 20)
    half_done.rename(folder)


# The report


class Report:
    """Prints the report and keeps a copy of it, for a terminal that has scrolled too far."""

    def __init__(self, path: Path) -> None:
        self.path = path
        path.write_text("", encoding="utf-8")

    def add(self, *lines: str) -> None:
        show("")
        with self.path.open("a", encoding="utf-8") as file:
            for line in lines:
                print(line, flush=True)
                file.write(line + "\n")


def show(what: str) -> None:
    """What is going on, on a line that the next one replaces. It is not part of the report."""
    if sys.stderr.isatty():
        print(f"\r{what:<78}", end="\r" if not what else "", file=sys.stderr, flush=True)


def stop(why: str) -> NoReturn:
    show("")
    sys.exit(why)


def table(rows: list[tuple[str, str, list[Window]]]) -> list[str]:
    lines = [f"{'10 s window, in ms':<20} encoder  a step  steps  in all  fastest  processor"]
    for language, state, windows in rows:
        encoder, step, total = (
            statistics.median(getattr(window, field) for window in windows)
            for field in ("encoder", "step", "total")
        )
        fastest = min(window.total for window in windows)
        processor = statistics.mean(window.processor for window in windows)
        label = LANGUAGES[language].name + (f", {state}" if state else "")
        lines.append(
            f"{label:<20} {encoder:7.1f} {step:7.2f} {windows[0].steps:6} {total:7.0f} "
            f"{fastest:8.0f} {processor:10.0f}"
        )
        if len({window.text for window in windows}) > 1:
            lines.append("  The text was not the same every time.")
    return lines


def texts(name: str, found: dict[str, str]) -> list[str]:
    lines = []
    for language, text in found.items():
        wrong, words = wrong_words(text, LANGUAGES[language].said)
        lines.append(f"{LANGUAGES[language].name}, {wrong} of {words} words wrong: {text}")
        reference = ON_A_PROCESSOR[name, language]
        changed, _ = wrong_words(text, reference)
        if text == reference:
            lines.append("  The same as a processor writes in full precision.")
        elif not changed:
            lines.append("  The words a processor writes in full precision, punctuated otherwise.")
        else:
            lines.append(f"  A processor in full precision, {changed} words apart: {reference}")
    return lines


def describe_model(name: str, found: dict) -> list[str]:
    first, again, *busy = (f"{seconds:.2f} s" for seconds in found["loads"])
    loads = f"first {first}, again {again}" + "".join(f", busy {seconds}" for seconds in busy)
    memory = f"; at most {found['memory'] / 1e6:.0f} MB of memory" if found["memory"] else ""
    return [
        "",
        f"Whisper {name.capitalize()}",
        f"Loading: runtime {found['runtime']:.2f} s, then the model: {loads}{memory}",
        *table(found["rows"]),
        *texts(name, found["texts"]),
    ]


def check(engine: str) -> list[str]:
    """Stops with advice where the trial cannot run. Otherwise gives the NPUs that were found."""
    python, computer = architectures()
    if engine == "npu" and (os.name != "nt" or computer != "arm64"):
        stop(
            "This computer has no NPU that the trial can use. It needs a laptop with a Snapdragon "
            "X Elite or X Plus and Windows 11.\n"
            "Elsewhere, `python trial.py --engine cpu` runs the same program on the processor."
        )
    if engine == "npu" and python != "arm64":
        stop(
            f"This Python is an {python} program that Windows emulates. Only an ARM64 Python can "
            "reach the NPU.\nInstall one and make the environment again (README.md, `Run it`):\n"
            "  winget install --exact --id Python.Python.3.13 --architecture arm64\n"
            "  py -V:3.13-arm64 -m venv --clear .venv"
        )
    if engine == "simulator" and python != "x64":
        stop("Qualcomm's simulator of the NPU only comes with the x64 packages.")
    needed = PACKAGES[:2] if engine == "cpu" else PACKAGES
    missing = [name for name in needed if not importlib.util.find_spec(name.replace("-", "_"))]
    if missing:
        stop(f"Missing: {', '.join(missing)}. README.md, `Run it`, says how to install them.")
    if not RECORDINGS.exists():
        stop(f"The recordings are not in {RECORDINGS}. Run the trial from the app's repository.")
    if engine == "cpu":
        return []
    outcome, found = ask(answer, look_for_npu, engine == "simulator", patience=60)
    if outcome == "failed":
        stop(
            f"ONNX Runtime could not start: {found}\n"
            "README.md, `If it does not work`, says what to try."
        )
    if not found:
        stop(
            "ONNX Runtime finds no NPU on this computer.\n"
            f"Windows says: {npu_driver() if os.name == 'nt' else 'nothing'}.\n"
            "README.md, `If it does not work`, says what to try."
        )
    return found


def read_options() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument(
        "--engine",
        choices=["npu", "cpu", "simulator"],
        default="npu",
        help="the NPU, the processor, or Qualcomm's simulator of the NPU (x64 only, very slow)",
    )
    parser.add_argument("--models", nargs="+", choices=list(MODELS), default=list(MODELS))
    parser.add_argument("--languages", nargs="+", choices=list(LANGUAGES), default=list(LANGUAGES))
    parser.add_argument("--runs", type=int, default=5, help="timed runs of each window (5)")
    parser.add_argument(
        "--busy",
        type=int,
        default=os.cpu_count(),
        help="processes that keep the computer busy for the second pass (one for each logical "
        "processor; 0 to leave the pass out)",
    )
    parser.add_argument("--threads", type=int, default=0, help="for --engine cpu (all the cores)")
    parser.add_argument(
        "--cache", type=Path, default=HERE / "cache", help="where the downloads go (cache)"
    )
    options = parser.parse_args()
    if options.runs < 1 or options.busy < 0:
        parser.error("--runs starts at 1 and --busy at 0")
    return options


def main() -> int:
    options = read_options()
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(errors="replace")
    npu = check(options.engine)
    options.cache.mkdir(parents=True, exist_ok=True)
    fetch(VOCABULARY, options.cache / "multilingual.tiktoken", "the vocabulary")
    for name in options.models:
        prepare(name, options.engine, options.cache)

    report = Report(options.cache / f"report-{options.engine}.txt")
    report.add(
        f"Whisper trial, engine: {options.engine}",
        *describe_computer(npu),
        f"Each window {options.runs} times"
        + (f", then again beside {options.busy} busy processes" if options.busy else ""),
    )
    failures, libraries = 0, []
    for name in options.models:
        outcome, found = ask(
            answer,
            measure,
            name,
            options.engine,
            options.cache,
            vars(options),
            busy=options.busy,
            patience=PATIENCE_SECONDS if options.engine == "npu" else None,
            tell=show,
        )
        if outcome == "failed":
            failures += 1
            reasons = (
                [] if options.engine == "cpu" else explain(name, options.engine, options.cache)
            )
            report.add("", f"Whisper {name.capitalize()} failed: {found}", *reasons)
        else:
            report.add(*describe_model(name, found))
            libraries = found["libraries"]
    if libraries:
        report.add("", f"Libraries used: {', '.join(libraries)}")
    print(
        "\nPaste back everything from `Whisper trial` on. "
        f"The cache folder has a copy, {report.path.name}."
    )
    if failures:
        print("README.md, `If it does not work`, says what to try.")
    return 1 if failures else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except KeyboardInterrupt:
        sys.exit("\nStopped.")
