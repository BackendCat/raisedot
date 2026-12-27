#!/bin/bash
# Run just the directory change. A CDPATH match also prints a path on stdout.
set -euo pipefail
unset CDPATH
for script in tools/check-all.sh tools/check-antt.sh tools/compare-with-ratatui.sh tools/draw-diagrams.sh tools/plain-rust.sh tools/unproved.sh; do
    setup=$(awk '
        $1 == "unset" { print }
        $1 == "cd" { print; print "pwd"; found = 1; exit }
        END { exit !found }
    ' "$script")
    expected=$(bash -euc "$setup" "$script")
    actual=$(CDPATH="$PWD" bash -euc "$setup" "$script")
    [[ $actual == "$expected" ]] || { echo "$script follows CDPATH" >&2; exit 1; }
done
