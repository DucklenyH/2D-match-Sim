#!/bin/bash
# bash refit.sh EXE RUNS JOBS THREADS REFIT...   for example: bash refit.sh ./t8 main 6 2 a1 b1 c1
# The refits of PROTOCOL.md, measure 6, JOBS at a time. Each resumes from its last finished epoch. GAMES, EPOCHS, START only for a test.
exe=$1; runs=$2; jobs=$3; export RAYON_NUM_THREADS=$4; shift 4
for v in $(env | grep -o '^TRIAL_[A-Z_]*'); do unset $v; done
. "$(dirname "${BASH_SOURCE[0]}")/../worlds/likely.env"
mkdir -p "$runs/refit"
list() { for s in 1 2 3 4 5; do printf 'prog:%s/post/entries/%s%s.json,' "$runs" $1 $s; done | sed 's/,$//'; }
for r in "$@"; do
    s=${r:1}
    case ${r:0:1} in
        a) from=H; arm=H; rivals=F; n=0;;
        b) from=H; arm=F; rivals=F; n=1;;
        c) from=F; arm=F; rivals=H; n=2;;
    esac
    while [ $(jobs -rp | wc -l) -ge $jobs ]; do wait -n; done
    "$exe" search $arm $((100 * (n + 1) + s)) $((660000 + 3000 * (s - 1) + 1500 + 500 * n)) ${GAMES:-200000} ${EPOCHS:-10} 60 ${START:-500} "$runs/refit/$r" \
        "from=prog:$runs/post/entries/$from$s.json" "rivals=$(list $rivals)" >> "$runs/refit/$r.txt" 2>&1 < /dev/null &
done
wait
