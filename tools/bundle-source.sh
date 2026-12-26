#!/bin/sh
# Gathers everything written for this repository into one text file, for
# pasting or uploading to an assistant that cannot read GitHub.
# Run by build-web.sh, and by the commit hook in tools/hooks.
set -e
cd "$(dirname "$0")/.."
out=llm/silk-and-sails-source.txt
mkdir -p llm
# Only files git tracks, so that a stray local file is never published.
files=$( (git ls-files) |
  grep -v -e '^llm/' -e '^Cargo\.lock$' |
  LC_ALL=C sort -u |
  awk '/^README\.md$/ { print "0 " $0; next }
       /^docs\//      { print "1 " $0; next }
       /^packs\//     { print "3 " $0; next }
       /^crates\/core\/src\// { print "4 " $0; next }
       /^crates\/core\/tests\// { print "5 " $0; next }
       /^crates\/app\// { print "6 " $0; next }
       { print "2 " $0 }' |
  LC_ALL=C sort | cut -d' ' -f2-)
{
  echo "Silk and Sails: all the source of this repository in one file."
  echo "A bottom-up trade and economy simulator in Rust, shown as a web page."
  echo "Each file starts with a line of the form ===== FILE: path ====="
  echo "Order: README, design notes, build files, settings packs, engine, tests, app."
  echo "Left out: Cargo.lock, built output and third-party libraries."
  echo
  echo "Files:"
  for f in $files; do [ -f "$f" ] && echo "  $f"; done
  for f in $files; do
    [ -f "$f" ] || continue
    printf '\n===== FILE: %s =====\n\n' "$f"
    cat "$f"
  done
} > "$out"
echo "Wrote $out ($(wc -c < "$out") bytes)"
