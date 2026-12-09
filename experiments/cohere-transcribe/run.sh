#!/usr/bin/env bash
# The trial's runs, one after another (each uses every thread it is given).
#
#   ./run.sh MODELS DATA RESULTS [THREADS]
#
# MODELS holds the GGUF and ggml files named below; DATA holds all.tsv (every clip) and
# subset.tsv (10 per language, for the slow large models); see README.md.
set -euo pipefail
models=$1 data=$2 results=$3 threads=${4:-4}
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$results"

for engine in whisper cohere; do
	cargo build --release --manifest-path "$here/Cargo.toml" --features "$engine" --quiet
	cp "$here/target/release/cohere-trial" "$here/target/trial-$engine"
done

run() { # name engine model manifest [flags...]
	local name=$1 engine=$2 model=$3 manifest=$4
	shift 4
	"$here/target/trial-$engine" --engine "$engine" --model "$models/$model" \
		--manifest "$data/$manifest" --threads "$threads" --out "$results/$name.tsv" "$@" \
		2>/dev/null | tee "$results/$name.txt"
}

noisy=(--reverb --snr 5)
for model in cohere:cohere-transcribe-2.0-nano-Q8_0.gguf whisper:ggml-base-q5_1.bin \
	whisper:ggml-small-q5_1.bin; do
	engine=${model%%:*} file=${model#*:} name=${file%.*}
	run "$name-clean" "$engine" "$file" all.tsv
	run "$name-auto" "$engine" "$file" all.tsv --auto
	run "$name-noisy" "$engine" "$file" all.tsv "${noisy[@]}"
done
for model in cohere:cohere-transcribe-2.0-Q4_K_M.gguf whisper:ggml-large-v3-turbo-q5_0.bin; do
	engine=${model%%:*} file=${model#*:} name=${file%.*}
	run "$name-clean" "$engine" "$file" subset.tsv
	run "$name-noisy" "$engine" "$file" subset.tsv "${noisy[@]}"
done
