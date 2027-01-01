#!/bin/bash
# bash main.sh EXE RUNS GAMES THREADS RUN...   for example: bash main.sh ./t8 runs/main 850000 2 H1 F1 H2
# Starts each named main run on its own, or resumes it from its last finished epoch. Seeds and fixtures as in PROTOCOL.md.
exe=$1; runs=$2; games=$3; export RAYON_NUM_THREADS=$4; shift 4
for v in $(env | grep -o '^TRIAL_[A-Z_]*'); do unset $v; done
. "$(dirname "${BASH_SOURCE[0]}")/../worlds/likely.env"
mkdir -p "$runs"
for r in "$@"; do
    s=${r:1}
    nohup "$exe" search ${r:0:1} $s $((660000 + 3000 * (s - 1))) $games 40 60 2000 "$runs/$r" >> "$runs/$r.txt" 2>&1 < /dev/null &
    echo "$r pid $!"
done
