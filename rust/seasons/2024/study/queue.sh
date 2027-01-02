#!/bin/bash
# Written 2 January 2027 when the Windows PC was switched off. Finishes the basic-command study on Linux alone:
# H1 F1 H2 F2 H3 (already running), then F3 H4 F4 H5 F5 (resumed from Windows), then every step of PROTOCOL.md.
# Safe to start again: finished epochs and finished steps are kept. Log: queue.log
cd "$(dirname "$0")" || exit 1
exec 9> queue.lock; flock -n 9 || { echo "queue already running"; exit 1; }
say() { echo "$(date '+%F %T') $*"; }
S=rust/seasons/2024/study
group() { # finish these runs, restarting one that died, at most 3 times each
    local r left; declare -A n
    while :; do
        left=0
        for r in "$@"; do
            [ -s main/$r/finalists.json ] && ! pgrep -f "^\./t8 search .* main/$r\$" > /dev/null && continue
            left=1
            pgrep -f "^\./t8 search .* main/$r\$" > /dev/null && continue
            n[$r]=$((${n[$r]:-0} + 1)); [ ${n[$r]} -gt 3 ] && { say "GAVE UP on $r"; exit 1; }
            say "start $r"; bash $S/main.sh ./t8 main 1200000 3 $r 9>&-
        done
        [ $left = 0 ] && return
        sleep 30
    done
}
step() { say "begin $*"; "$@" 9>&- || { say "FAILED $*"; exit 1; }; say "end $*"; }
group H1 F1 H2 F2 H3; say "first five finished"
group F3 H4 F4 H5 F5; say "all ten finished"
step python3 $S/post.py ./t8 main choose
sha256sum main/post/entries/*.json | tee entries.sha256   # the freeze, before any result is played
step python3 $S/post.py ./t8 main main removal worlds
step bash $S/refit.sh ./t8 main 6 2 a1 b1 c1 a2 b2 c2 a3 b3 c3 a4 b4 c4 a5 b5 c5
step python3 $S/post.py ./t8 main refits
say "ALL DONE"
