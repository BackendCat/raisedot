#!/bin/bash
# Runs every check of the repository, in order, and prints one line for each and a summary.
# Usage: tools/check-all.sh [--allow-skips] [STEP..], the flag in any place
#        steps: docs rules antt plain terminal ratatui proved refused (default: all)
#
# A step whose tool is missing is skipped, not failed. The exit status is 0 if every step ran and passed, 1 if any
# failed, and 3 if none failed but some were skipped. With `--allow-skips` a skipped step leaves it at 0.
# Environment, all optional:
#   ANTT_CHECK        the command that checks an AnTT folder (default: `antt check` built in .cache/upstream)
#   BAZEL             the command that runs Bazel (default: bazel)
#   RATTLE_WORKSPACE  another Bazel workspace that depends on this repository as `raisedot`; proved builds
#                     then run there, to share its proofs of the library. Without it they run here.
# Each step's output is kept in .scratch/check-all/STEP.log.
set -uo pipefail

unset CDPATH
cd "$(dirname "$0")/.." || exit 1
repo=$PWD
logs=$repo/.scratch/check-all
mkdir -p "$logs" || exit 1
bazel=${BAZEL:-bazel}
antt=${ANTT_CHECK:-$repo/.cache/upstream/antt/target/release/antt check}

allow_skips=
steps=()
for argument in "$@"; do
  if [ "$argument" = --allow-skips ]; then allow_skips=yes; else steps+=("$argument"); fi
done
[ ${#steps[@]} -gt 0 ] || steps=(docs rules antt plain terminal ratatui proved refused)

summary=()
failed=0
skips=0

# Each step prints why it is skipped and returns 77, or returns its own status.
skipped=77

step_docs() {
  command -v python3 >/dev/null || { echo "no python3"; return $skipped; }
  python3 tools/check-readme.py && python3 tools/draw-example.py --check
}

# `tests/plain` is unproved by design: it compares the library with another program's lines and proves nothing itself.
step_rules() {
  command -v grep >/dev/null || { echo "no grep"; return "$skipped"; }
  local statuses
  grep -rzlE 'unproved|axioms|proved[[:space:]]*=[[:space:]]*False' --include=BUILD.bazel . --exclude-dir=.cache --exclude-dir=.scratch \
    | grep -v '^./tests/plain/'
  statuses=("${PIPESTATUS[@]}")
  if (( statuses[0] > 1 || statuses[1] > 1 )); then
    echo "could not scan build files"; return 1
  elif (( statuses[1] == 0 )); then
    echo "a build rule may turn proofs off"; return 1
  fi
  echo "no matching lines outside tests/plain"
}

step_antt() {
  command -v "${antt%% *}" >/dev/null || { echo "no AnTT checker: set ANTT_CHECK"; return $skipped; }
  ANTT_CHECK=$antt tools/check-antt.sh --no-cache
}

step_plain() {
  command -v cargo >/dev/null && command -v python3 >/dev/null || { echo "no cargo or python3"; return $skipped; }
  tools/plain-rust.sh && python3 tools/check-braille-names.py && python3 tools/check-columns.py \
    && (cd tests/oracle && cargo test --offline) || return 1
  (cd tests/oracle && cargo run --offline --quiet) | cmp - tests/plain/src/expected.txt
}

step_terminal() {
  command -v tmux >/dev/null && command -v cargo >/dev/null && command -v python3 >/dev/null || { echo "no tmux, cargo or python3"; return $skipped; }
  tools/plain-rust.sh --quiet && python3 tests/terminal.py .scratch/plain/target/debug/examples/terminal
}

step_ratatui() { tools/compare-with-ratatui.sh; }

# Where Bazel runs, and the label prefix and output folder of this repository there.
bazel_setup() {
  command -v "${bazel%% *}" >/dev/null || { echo "no Bazel: set BAZEL"; return $skipped; }
  if [ -n "${RATTLE_WORKSPACE:-}" ]; then
    home=$RATTLE_WORKSPACE; label=@raisedot; out=external/raisedot+
  else
    [ -e .cache/upstream/rattle ] || { echo "no Rattle checkout: link it as .cache/upstream, or set RATTLE_WORKSPACE"; return $skipped; }
    home=$repo; label=; out=.
  fi
}

step_proved() {
  bazel_setup || return $?
  local override=()
  if [ -n "$label" ]; then override=("--override_module=raisedot=$repo"); fi
  cd "$home" || return 1
  $bazel build "${override[@]}" $label//:raisedot $label//solid $label//pixels $label//tests/app $label//tests/demo $label//examples/... || return 1
  $bazel test "${override[@]}" $label//tests/... $label//solid/... $label//pixels/... || return 1
  bin=$($bazel info bazel-bin)/$out || return 1
  "$bin/tests/app/app" || { echo "the test program exited with $?"; return 1; }
  "$bin/tests/demo/demo" | cmp - "$repo/tests/demo/expected.txt" || return 1
  for example in clock evening framed hello looks moving prove shader; do
    "$bin/examples/$example/$example" | cmp - "$repo/examples/$example/expected.txt" || return 1
  done
  "$bin/examples/stream/stream" 4 4 <"$repo/examples/stream/frames.rgb" | cmp - "$repo/examples/stream/expected.txt" || return 1
  python3 "$repo/tests/stream/check.py" "$bin/examples/stream/stream"
}

step_refused() {
  bazel_setup || return $?
  RATTLE_WORKSPACE=${RATTLE_WORKSPACE:-} BAZEL=$bazel tests/refused/run.sh
}

run() { # run STEP
  local status
  printf '%-9s' "$1"
  ( "step_$1" ) >"$logs/$1.log" 2>&1
  status=$?
  case $status in
    0) echo "ok" ; summary+=("ok      $1") ;;
    $skipped) echo "skipped: $(tail -n 1 "$logs/$1.log")"; summary+=("skipped $1"); skips=$((skips + 1)) ;;
    *) echo "FAILED, last lines of $logs/$1.log:"; tail -n 8 "$logs/$1.log" | sed 's/^/    /'
       summary+=("FAILED  $1"); failed=1 ;;
  esac
}

for name in "${steps[@]}"; do run "$name"; done

echo
printf '%s\n' "${summary[@]}"
[ $skips -eq 0 ] || echo "$skips of ${#steps[@]} steps were skipped, so this run did not check everything"
[ $failed -eq 0 ] || exit 1
[ $skips -eq 0 ] || [ "$allow_skips" ] || exit 3
