#!/usr/bin/env bash
# The trial's streaming runs: Nemotron 3.5 ASR Streaming fed in 160 ms pieces, as captured.
#
#   ./run-streaming.sh MODELS DATA RESULTS [THREADS]
#
# Same clips and conditions as run.sh, plus the model's lowest look-ahead (0 frames) beside its
# default (13 frames, 1.04 s).
set -euo pipefail
models=$1 data=$2 results=$3 threads=${4:-4}
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$results"

cargo build --release --manifest-path "$here/Cargo.toml" --features transcribe --quiet
cp "$here/target/release/cohere-trial" "$here/target/trial-transcribe"

model=nemotron-3.5-asr-streaming-0.6b-Q8_0
run() { # name [flags...]
	local name=$1
	shift
	"$here/target/trial-transcribe" --engine stream --model "$models/$model.gguf" \
		--manifest "$data/all.tsv" --threads "$threads" --out "$results/$name.tsv" "$@" \
		2>/dev/null | tee "$results/$name.txt"
}

run "$model-clean"
run "$model-auto" --auto
run "$model-noisy" --reverb --snr 5
run "$model@right0-clean" --right 0
