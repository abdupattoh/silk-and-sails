#!/bin/sh
# Runs a measurement and keeps what was run, on which build, and what it said.
#   tools/record-run.sh R-007-short-name "What is asked" -- cargo run ... -- args
# Then add a row for it to docs/results/README.md.
set -e
cd "$(dirname "$0")/.."
name=$1; title=$2; shift 3
out="docs/results/$name.md"
[ ! -e "$out" ] || { echo "$out exists; results are never overwritten" >&2; exit 1; }
# Kept out of docs/ until it is whole, so that no half-written result is there.
mkdir -p target/runs
part="target/runs/$name.md"
began=$(date +%s)
dirty=""
[ -z "$(git status --porcelain -- crates packs trials regions)" ] || dirty=" plus uncommitted changes"
{
  echo "# $(echo "$name" | cut -d- -f1,2): $title"
  echo
  echo "- Build: $(cat llm/VERSION.txt), commit $(git rev-parse --short HEAD)$dirty"
  echo "- Command: \`$*\`"
  echo
  echo '```text'
  "$@" 2>&1
  echo '```'
  echo
  echo "- Time: $(( ($(date +%s) - began + 30) / 60 )) min on $(nproc) cores"
} > "$part"
mv "$part" "$out"
echo "wrote $out"
