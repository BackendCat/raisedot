#!/bin/bash
# Run just the directory change. A CDPATH match also prints a path on stdout.
set -euo pipefail
unset CDPATH
for script in tools/check-all.sh tools/check-antt.sh tools/compare-with-ratatui.sh tools/draw-diagrams.sh tools/plain-rust.sh tools/unproved.sh; do
    setup=$(sed -n '/^unset CDPATH$/p; /cd .*dirname .*"\$0"/{p;q;}' "$script")
    [[ $setup == *dirname* ]]
    setup+=$'\n''echo "${here:-${root:-${tests:-$PWD}}}"'
    expected=$(bash -euc "$setup" "$script")
    actual=$(CDPATH="$PWD" bash -euc "$setup" "$script")
    [[ $actual == "$expected" ]] || { echo "$script follows CDPATH" >&2; exit 1; }
done
