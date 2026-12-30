#!/bin/sh
# Runs one command once per overlay file, all at the same time, and prints what
# each said in turn. "-" stands for no overlay. Fails if any of them did.
#   tools/try-each.sh "a.toml b.toml -" command ... (the overlay goes last)
overlays=$1; shift
tmp=$(mktemp -d)
n=0
pids=""
bad=0
for o in $overlays; do
  n=$((n + 1))
  if [ "$o" = - ]; then "$@" > "$tmp/$n" 2>&1 & else "$@" "$o" > "$tmp/$n" 2>&1 & fi
  pids="$pids $!"
done
for p in $pids; do wait "$p" || bad=$?; done
n=0
for o in $overlays; do n=$((n + 1)); echo "== $o"; cat "$tmp/$n"; done
rm -r "$tmp"
exit $bad
