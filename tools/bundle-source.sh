#!/bin/sh
# Gathers everything written for this repository into one text file, for
# pasting or uploading to an assistant that cannot read GitHub.
# Run by build-web.sh, and by the commit hook in tools/hooks.
set -e
cd "$(dirname "$0")/.."
out=llm/silk-and-sails-source.txt
mkdir -p llm
# The same version the page shows: major.minor from Cargo.toml and the number
# of commits. With changes waiting, this is the commit about to be made.
base=$(sed -n 's/^version = "\([0-9]*\.[0-9]*\)\..*/\1/p' crates/app/Cargo.toml)
count=$(git rev-list --count HEAD)
if [ -n "$(git status --porcelain --untracked-files=no -- . ':!llm')" ]; then
  count=$((count + 1))
fi
[ "$(git rev-parse --is-shallow-repository)" = false ] || count='?'
version="v$base.$count"
echo "$version" > llm/VERSION.txt
# Only files git tracks, so that a stray local file is never published.
files=$( (git ls-files) |
  grep -v -e '^llm/' -e '^Cargo\.lock$' -e '\.png$' -e '\.ttf$' -e '^crates/app/src/sheets\.rs$' |
  LC_ALL=C sort -u |
  awk '/^README\.md$/ { print "0 " $0; next }
       /^docs\/archive\// { print "7 " $0; next }
       /^docs\//      { print "1 " $0; next }
       /^packs\//     { print "3 " $0; next }
       /^crates\/core\/src\// { print "4 " $0; next }
       /^crates\/core\/tests\// { print "5 " $0; next }
       /^crates\/app\// { print "6 " $0; next }
       { print "2 " $0 }' |
  LC_ALL=C sort | cut -d' ' -f2-)
{
  echo "Version: $version"
  echo "Silk and Sails: all the source of this repository in one file."
  echo "A bottom-up trade and economy simulator in Rust, shown as a web page."
  echo "Each file starts with a line of the form ===== FILE: path ====="
  echo "Order: README, design notes, build files, settings packs, engine, tests, app, archive."
  echo "ARCHIVE: the files under docs/archive/ come last. They are old records, frozen, kept as"
  echo "evidence only. Never take them as the current settings, decisions or results; see docs/README.md."
  echo "Left out: Cargo.lock, built output, pictures and their table, and third-party libraries."
  echo
  echo "Files:"
  for f in $files; do [ -f "$f" ] && echo "  $f"; done
  for f in $files; do
    [ -f "$f" ] || continue
    printf '\n===== FILE: %s =====\n\n' "$f"
    case $f in docs/archive/*) printf '[ARCHIVE: old record, frozen, not current]\n\n' ;; esac
    cat "$f"
  done
} > "$out"
echo "Wrote $out ($(wc -c < "$out") bytes)"
