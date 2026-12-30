#!/bin/sh
# Works through a list of measurements, one after another, and leaves out those
# already in docs/results, so that it can be started again if it was cut short.
#   nohup tools/run-queue.sh docs/run_queue.txt >target/runs/queue.log 2>&1 &
# Each line: name | what is asked | command. "#" begins a remark. A line can be
# added while it works. Programs under test are copied to target/abl first, so
# that work on the code can go on; leave the trial files of waiting runs alone.
cd "$(dirname "$0")/.."
list=$1
while :; do
  line=""
  while IFS= read -r l; do
    case $l in "#"* | "") continue ;; esac
    name=$(echo "$l" | cut -d'|' -f1 | tr -d ' ')
    [ -e "docs/results/$name.md" ] || [ -e "target/runs/$name.failed" ] || { line=$l; break; }
  done < "$list"
  [ -n "$line" ] || break
  title=$(echo "$line" | cut -d'|' -f2 | sed 's/^ *//;s/ *$//')
  echo "$(date -u +%H:%M) $name"
  eval "tools/record-run.sh $name \"$title\" -- $(echo "$line" | cut -d'|' -f3-)" || touch "target/runs/$name.failed"
done
echo "$(date -u +%H:%M) done"
