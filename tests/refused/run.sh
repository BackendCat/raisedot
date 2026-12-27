#!/bin/bash
# Each patch beside this file breaks the crate in one way. The proved build must refuse it, and at the place that
# `expected.txt` names: a build that fails elsewhere shows that the promise is not what stopped it.
# `builds` patches are for what no proof can see: the build passes, and the plain-Rust test that is named must fail.
#
# Usage: tests/refused/run.sh [NAME..]            the proved build of each patched copy (needs the Rattle compiler)
#        tests/refused/run.sh --now [NAME..]      without the compiler: what the AnTT check and the plain-Rust tests say
# `--now` gives no verdict, only a table. The exit status is 1 if any patch went another way than `expected.txt` says.
#
# RATTLE_WORKSPACE names another Bazel workspace that depends on this one as `raisedot`, to share its proofs of the
# library. Without it the patched copy, `.scratch/refused`, is a workspace of its own and proves the library again, which
# takes about 7 GB more. BAZEL is the command to call.
set -uo pipefail

repo=$(realpath "$(dirname "$0")/../..")
mode=proved
if [ "${1:-}" = --now ]; then mode=now; shift; fi

copy=$repo/.scratch/refused

fresh_copy() { # fresh_copy PATCH -- the tracked files with the patch applied
  rm -rf "$copy" && mkdir -p "$copy" || { echo "FAIL cannot prepare $copy"; exit 1; }
  (cd "$repo" && git ls-files -z | grep -zv '^tests/refused/' | xargs -0 cp --parents -t "$copy") || {
    echo "FAIL cannot copy the tracked files from $repo (a Git checkout is required)"; exit 1
  }
  if [ -e "$repo/.cache/upstream" ]; then
    mkdir -p "$copy/.cache" && ln -s "$(realpath "$repo/.cache/upstream")" "$copy/.cache/upstream" || exit 1
  fi
  [ $# -gt 0 ] || return 0
  # Git must not find the repository around the copy: it would skip a patch with the paths of that one, and say nothing.
  (cd "$copy" && GIT_CEILING_DIRECTORIES=$(dirname "$copy") git apply "$repo/tests/refused/$1.patch")
}

proved_build() {
  if [ "${RATTLE_WORKSPACE:-}" ]; then
    cd "$RATTLE_WORKSPACE" && ${BAZEL:-bazel} build --override_module=raisedot="$copy" @raisedot//:raisedot @raisedot//tests/app
  else
    cd "$copy" && ${BAZEL:-bazel} build //:raisedot //tests/app
  fi
}

passes() { # passes COMMAND.. -- in the patched copy, without its output
  (cd "$copy" && "$@" >/dev/null 2>&1)
}

verdict() { "$@" && echo passes || echo FAILS; }

show_now() { # show_now NAME OUTCOME
  printf '%-42s %-8s AnTT %-6s plain-Rust tests %s\n' "$1" "$2" \
    "$(verdict passes tools/check-antt.sh --no-cache)" "$(verdict passes tools/plain-rust.sh)"
}

check_proved() { # check_proved NAME OUTCOME PLACE
  local log=$repo/.scratch/refused-$1.log built=0
  { (proved_build) 9>&- || built=$?; } >"$log" 2>&1 || { echo "FAIL cannot write $log"; return 1; }
  if [ "$2" = refused ]; then
    [ "$built" -eq 1 ] || { echo "FAIL $1: expected build exit 1, got $built"; return 1; }
    grep -qE -- "$3" "$log" || { echo "FAIL $1: refused, but not at $3"; return 1; }
    echo "ok   $1: refused at $3"
  else
    [ $built -eq 0 ] || { echo "FAIL $1: the build was expected to pass"; return 1; }
    log=$repo/.scratch/refused-$1-tests.log
    local tested=0
    { (cd "$copy" && tools/plain-rust.sh --no-fail-fast) || tested=$?; } >"$log" 2>&1 || {
      echo "FAIL cannot write $log"; return 1
    }
    [ "$tested" -ne 0 ] || { echo "FAIL $1: the tests passed"; return 1; }
    grep -qE "^test $3 \.\.\. FAILED" "$log" || { echo "FAIL $1: the test $3 did not notice, see $log"; return 1; }
    echo "ok   $1: built, and the test $3 failed"
  fi
}

patches=$(grep -v '^#' "$repo/tests/refused/expected.txt") || { echo "FAIL cannot read any patches"; exit 1; }
# Check the entire list before selecting names. The last field may itself contain a |.
needs_tests=0
names=
while IFS='|' read -r name outcome place; do
  if ! [[ "$name" =~ ^([a-z0-9_]+)[[:space:]]*$ && "$outcome" =~ ^[[:space:]]*(refused|builds)[[:space:]]*$ && "$place" =~ [^[:space:]] ]]; then
    echo "FAIL invalid expectation in expected.txt for $name"; exit 1
  fi
  name=${name%%[[:space:]]*}
  place=${place#"${place%%[![:space:]]*}"}
  place=${place%"${place##*[![:space:]]}"}
  if [[ "$outcome" == *builds* ]]; then
    [[ "$place" =~ ^[a-zA-Z0-9_]+$ ]] || { echo "FAIL invalid expectation for $name"; exit 1; }
  elif grep -qE -- "$place" <<< "" || [ "$?" -ne 1 ]; then
    echo "FAIL invalid expectation for $name"; exit 1
  fi
  if grep -Fxq -- "$name" <<<"$names" || [ ! -f "$repo/tests/refused/$name.patch" ]; then
    echo "FAIL duplicate or missing $name.patch"; exit 1
  fi
  if [[ "$outcome" == *builds* ]] && { [ $# -eq 0 ] || printf '%s\n' "$@" | grep -Fxq -- "$name"; }; then
    needs_tests=1
  fi
  names+="$name"$'\n'
done <<<"$patches"
for file in "$repo"/tests/refused/*.patch; do
  name=${file##*/}
  grep -Fxq -- "${name%.patch}" <<<"$names" || { echo "FAIL $name is not in expected.txt"; exit 1; }
done
for name in "$@"; do
  if [[ -z "$name" || "$name" == *$'\n'* ]] || ! grep -Fxq -- "$name" <<<"$names"; then
    echo "FAIL $name: expected.txt has no such patch"; exit 1
  fi
done

# One patched workspace keeps the Bazel cache between runs. Only its owner may replace it.
mkdir -p "$repo/.scratch" || exit 1
exec 9>"$copy.lock" || exit 1
flock -n 9 || { echo "FAIL cannot lock $copy for this run"; exit 1; }

# A pre-existing failure with the expected diagnostic proves nothing about a patch.
if [ "$mode" = proved ]; then
  fresh_copy || exit 1
  log=$repo/.scratch/refused-clean.log
  (proved_build) 9>&- >"$log" 2>&1 || { echo "FAIL build before patching, see $log"; exit 1; }
  if [ "$needs_tests" = 1 ]; then
    (cd "$copy" && tools/plain-rust.sh --no-fail-fast) >>"$log" 2>&1 || {
      echo "FAIL tests before patching, see $log"; exit 1
    }
  fi
fi

failed=0
while IFS="|" read -r name outcome place; do
  name=${name%%[[:space:]]*}
  outcome=${outcome//[[:space:]]/}
  place=${place#"${place%%[![:space:]]*}"}
  place=${place%"${place##*[![:space:]]}"}
  [ $# -gt 0 ] && ! printf '%s\n' "$@" | grep -Fxq -- "$name" && continue
  fresh_copy "$name" || { echo "FAIL $name: the patch does not apply"; failed=1; continue; }

  case $mode in
    now) show_now "$name" "$outcome" ;;
    proved) check_proved "$name" "$outcome" "$place" || failed=1 ;;
  esac
done <<<"$patches"
exit $failed
