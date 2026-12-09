"""Compare the trial's runs on the clips they share.

    python3 -I summarize.py RESULTS [MANIFEST]

Reads every RESULTS/<model>-<condition>.tsv that cohere-trial wrote and prints, for each
condition, a table of error rate per language (word error rate; character error rate for
Chinese and Japanese) and speed, one column per model. With MANIFEST (subset.tsv), only the
clips it lists are counted, so the large models, run on the subset alone, compare fairly.
"""

import csv
import glob
import os
import sys
from collections import defaultdict

LANGUAGES = ["en", "fr", "de", "es", "zh", "ja", "ar"]


def load(path, keep):
    rows = []
    with open(path, encoding="utf-8") as f:
        for row in csv.reader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
            clip, lang, detected, seconds, errors, units = row[:6]
            if keep is None or clip in keep:
                rows.append((clip, lang, detected, float(seconds), int(errors), int(units)))
    return rows


def main():
    results = sys.argv[1]
    keep = None
    if len(sys.argv) > 2:
        with open(sys.argv[2], encoding="utf-8") as f:
            keep = {line.split("\t", 1)[0] for line in f if line.strip()}
    runs = defaultdict(dict)  # condition -> model -> rows
    for path in sorted(glob.glob(os.path.join(results, "*.tsv"))):
        name = os.path.basename(path)[:-4]
        model, condition = name.rsplit("-", 1)
        rows = load(path, keep)
        if keep is not None and len({r[0] for r in rows}) < len(keep):
            continue  # this run did not cover every clip asked for
        runs[condition][model] = rows
    for condition in ("clean", "auto", "noisy"):
        models = runs.get(condition)
        if not models:
            continue
        names = sorted(models)
        print(f"\n## {condition}  (error %, lower is better)\n")
        print("| language | " + " | ".join(names) + " |")
        print("|---" * (len(names) + 1) + "|")
        for lang in LANGUAGES + ["all"]:
            cells = []
            for model in names:
                rows = [r for r in models[model] if lang == "all" or r[1] == lang]
                units = sum(r[5] for r in rows)
                if not units:
                    cells.append("")
                    continue
                if lang == "all":
                    # Mean of the languages' rates, so no language weighs more for its units.
                    rates = []
                    for code in LANGUAGES:
                        sub = [r for r in rows if r[1] == code]
                        if sub:
                            rates.append(sum(r[4] for r in sub) / sum(r[5] for r in sub))
                    cells.append(f"**{100 * sum(rates) / len(rates):.1f}**")
                else:
                    cells.append(f"{100 * sum(r[4] for r in rows) / units:.1f}")
            print(f"| {lang} | " + " | ".join(cells) + " |")
        speed = []
        wrong = []
        for model in names:
            rows = models[model]
            speed.append(f"{sum(r[3] for r in rows) / len(rows):.2f} s")
            if condition == "auto":
                wrong.append(str(sum(1 for r in rows if r[2] not in ("-", r[1]))))
        print("| mean decode per clip | " + " | ".join(speed) + " |")
        if wrong:
            print("| wrong language detected | " + " | ".join(wrong) + " |")


if __name__ == "__main__":
    main()
