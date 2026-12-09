"""Score the Chinese clips again after converting traditional characters to simplified.

    python3 -I rescore_zh.py RESULTS MANIFEST

FLEURS's Mandarin references are in simplified characters, and Whisper sometimes writes
traditional ones, which the plain character error rate counts as wrong. This prints, for every
RESULTS/*.tsv, the Chinese error rate as scored and after OpenCC's traditional-to-simplified
conversion (`pip install opencc-python-reimplemented`), so recognition errors and the choice of
script can be told apart. Scoring is the same as cohere-trial's: lowercase, punctuation removed,
one unit per character.
"""

import csv
import glob
import os
import sys

from opencc import OpenCC


def units(text):
    text = "".join(c if c.isalnum() else " " for c in text.lower())
    return [c for c in text if c != " "]


def edit_distance(a, b):
    previous = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        current = [i]
        for j, y in enumerate(b, 1):
            current.append(min(previous[j] + 1, current[j - 1] + 1, previous[j - 1] + (x != y)))
        previous = current
    return previous[-1]


def main():
    results, manifest = sys.argv[1], sys.argv[2]
    convert = OpenCC("t2s").convert
    with open(manifest, encoding="utf-8") as f:
        reference = {
            row[0]: row[2] for row in csv.reader(f, delimiter="\t", quoting=csv.QUOTE_NONE)
        }
    print("| run | as scored | after conversion | clips with traditional output |")
    print("|---|---|---|---|")
    for path in sorted(glob.glob(os.path.join(results, "*.tsv"))):
        scored = converted = total = changed = 0
        with open(path, encoding="utf-8") as f:
            for row in csv.reader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
                if row[1] != "zh" or row[0] not in reference:
                    continue
                text = row[6] if len(row) > 6 else ""
                ref = units(reference[row[0]])
                scored += edit_distance(units(text), ref)
                converted += edit_distance(units(convert(text)), ref)
                total += len(ref)
                changed += convert(text) != text
        if total:
            name = os.path.basename(path)[:-4]
            print(
                f"| {name} | {100 * scored / total:.1f} | {100 * converted / total:.1f} "
                f"| {changed} |"
            )


if __name__ == "__main__":
    main()
