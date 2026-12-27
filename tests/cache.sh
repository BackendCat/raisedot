#!/bin/bash
# A synthetic oracle input. Do not run Cargo or contact GitHub.
set -euo pipefail
grep -Eq '^[[:space:]]*path:[[:space:]]+\.scratch/ratatui/downloads([[:space:]]+#.*)?[[:space:]]*$' .github/workflows/proved.yml
downloads=$(mktemp -d)
trap 'rm -rf -- "$downloads"' EXIT
sed -n '/^download() {/,/^}/p' tools/compare-with-ratatui.sh > "$downloads/function"
source "$downloads/function"
source=unused
curl() { return 22; }
echo sample > "$downloads/line.rs"
digest=$(sha256sum "$downloads/line.rs")
download line.rs "${digest%% *}"
echo changed > "$downloads/line.rs"
if (download line.rs "${digest%% *}") >/dev/null; then exit 1; fi
