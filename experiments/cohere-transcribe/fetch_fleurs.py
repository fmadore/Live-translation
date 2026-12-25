"""Fetch the first utterances of FLEURS dev sets for the Cohere Transcribe trial.

Streams each language's dev archive from Hugging Face (google/fleurs, CC BY 4.0) and stops
reading as soon as it has enough clips, so only part of each archive is downloaded. Writes
16 kHz mono WAVs under OUT/<lang>/ and one manifest, OUT/manifest.tsv, with the columns
path, language code, reference text.

    python3 -I fetch_fleurs.py OUT [CLIPS_PER_LANGUAGE]

Standard library only.
"""

import csv
import io
import os
import sys
import tarfile
import urllib.request

# FLEURS config -> the language code both Whisper and Cohere Transcribe take.
LANGUAGES = {
    "en_us": "en",
    "fr_fr": "fr",
    "de_de": "de",
    "es_419": "es",
    "cmn_hans_cn": "zh",
    "ja_jp": "ja",
    "ar_eg": "ar",
}
BASE = "https://huggingface.co/datasets/google/fleurs/resolve/main/data"
# How long a connection may say nothing before the script gives up, rather than hang.
TIMEOUT_S = 30


def fetch(config, code, out, clips):
    with urllib.request.urlopen(f"{BASE}/{config}/dev.tsv", timeout=TIMEOUT_S) as response:
        rows = csv.reader(io.TextIOWrapper(response, "utf-8"), delimiter="\t",
                          quoting=csv.QUOTE_NONE)
        # Columns: id, file name, raw transcription, normalized transcription, ...
        references = {row[1]: row[2] for row in rows}
    folder = os.path.join(out, code)
    os.makedirs(folder, exist_ok=True)
    taken = []
    seen_ids = set()
    with urllib.request.urlopen(f"{BASE}/{config}/audio/dev.tar.gz", timeout=TIMEOUT_S) as response:
        with tarfile.open(fileobj=response, mode="r|gz") as archive:
            for member in archive:
                name = os.path.basename(member.name)
                if not member.isfile() or name not in references:
                    continue
                text = references[name]
                # FLEURS repeats each sentence with several speakers: keep one reading.
                if text in seen_ids:
                    continue
                seen_ids.add(text)
                data = archive.extractfile(member).read()
                path = os.path.join(folder, name)
                with open(path, "wb") as f:
                    f.write(data)
                taken.append((path, code, text))
                if len(taken) == clips:
                    break
    return taken


def main():
    out = sys.argv[1]
    clips = int(sys.argv[2]) if len(sys.argv) > 2 else 25
    os.makedirs(out, exist_ok=True)
    rows = []
    for config, code in LANGUAGES.items():
        taken = fetch(config, code, out, clips)
        print(f"{config}: {len(taken)} clips", flush=True)
        rows.extend(taken)
    with open(os.path.join(out, "manifest.tsv"), "w", encoding="utf-8", newline="") as f:
        writer = csv.writer(f, delimiter="\t", quoting=csv.QUOTE_NONE, escapechar="\\")
        writer.writerows(rows)


if __name__ == "__main__":
    main()
