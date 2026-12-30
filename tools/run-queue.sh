#!/bin/sh
# Works through a list of measurements, one after another. Any number of
# machines can share one list: each claims a run on the branch "runs" before
# it starts, and puts the result there after. Finished runs are left out, so
# it can be started again if it was cut short. The run it was at then starts
# again: a scorecard from the worlds it had finished, others from the beginning.
#   nohup tools/run-queue.sh docs/run_queue.txt cloud >target/runs/queue.log 2>&1 &
# The second word names the machine, for its claims; it is public. Each line of
# the list: name | what is asked | command. "#" begins a remark. A program named
# target/abl/... that is not there is built from the code as it stands. Leave
# the trial files of waiting runs alone. A machine that will not come back
# leaves its claim behind: take it back with
#   tools/run-queue.sh --release NAME
# To see who does what, and bring the results of every machine into docs/results:
#   tools/run-queue.sh --collect
cd "$(dirname "$0")/.." || exit 1
branch=refs/heads/runs
seen=refs/remotes/origin/runs

look() { git fetch -q origin "+$branch:$seen" 2>/dev/null; }
on_branch() { git cat-file -e "$seen:$1" 2>/dev/null; }

# Puts a file on the branch, or takes it off if no file is given, without
# touching the work at hand. Fails if another machine got there first.
put() {
  tree=$(
    GIT_INDEX_FILE=$(mktemp -u); export GIT_INDEX_FILE
    if git rev-parse -q --verify "$seen" >/dev/null; then git read-tree "$seen"; else git read-tree --empty; fi
    if [ -n "$2" ]; then
      git update-index --add --cacheinfo "100644,$(git hash-object -w "$2"),$1"
    else
      git update-index --force-remove "$1"
    fi
    git write-tree
    rm -f "$GIT_INDEX_FILE"
  )
  parent=$(git rev-parse -q --verify "$seen") && parent="-p $parent"
  # shellcheck disable=SC2086
  commit=$(git commit-tree $parent -m "$3" "$tree") && git push -q origin "$commit:$branch" 2>/dev/null
}

if [ "$1" = --release ]; then
  look; put "$2.claim" "" "Release $2"; exit
fi
if [ "$1" = --collect ]; then
  look
  for f in $(git ls-tree --name-only "$seen"); do
    name=${f%.*}
    case $f in
      *.claim) on_branch "$name.md" || echo "under way on $(git show "$seen:$f"): $name" ;;
      *.md) [ -e "docs/results/$f" ] || { git show "$seen:$f" > "docs/results/$f"; echo "new: $name"; } ;;
    esac
  done
  exit
fi
list=$1
me=${2:?a name for this machine}
mkdir -p target/runs target/abl

# Whether the run is done, or under way on another machine.
taken() {
  [ -e "docs/results/$1.md" ] || [ -e "target/runs/$1.failed" ] || on_branch "$1.md" && return 0
  on_branch "$1.claim" && [ "$(git show "$seen:$1.claim")" != "$me" ]
}

while :; do
  line=""
  look
  while IFS= read -r l; do
    case $l in "#"* | "") continue ;; esac
    name=$(echo "$l" | cut -d'|' -f1 | tr -d ' ')
    taken "$name" || { line=$l; break; }
  done < "$list"
  [ -n "$line" ] || break
  if ! on_branch "$name.claim"; then
    echo "$me" > target/runs/claim
    # Lost the race, or no way through: look again, and after five tries run it unclaimed.
    if put "$name.claim" target/runs/claim "$me takes $name"; then tries=0; else
      tries=$((${tries:-0} + 1)); [ $tries -ge 5 ] || { sleep 3; continue; }
      echo "$name runs unclaimed"
    fi
  fi
  title=$(echo "$line" | cut -d'|' -f2 | sed 's/^ *//;s/ *$//')
  run=$(echo "$line" | cut -d'|' -f3-)
  for program in $(echo "$run" | grep -o 'target/abl/[a-z]*\.[a-z0-9]*' | sort -u); do
    [ -x "$program" ] && continue
    example=$(basename "$program" | cut -d. -f1)
    cargo build --release -q -p sim-core --example "$example" && cp "target/release/examples/$example" "$program"
  done
  echo "$(date -u +%H:%M) $name"
  eval "tools/record-run.sh $name \"$title\" -- $run"
  code=$?
  if [ $code -gt 128 ]; then
    # Stopped from outside, which says nothing against the run.
    echo "$(date -u +%H:%M) $name was stopped; start the queue again to go on"
    exit $code
  elif [ $code = 0 ]; then
    for try in 1 2 3 4 5; do
      look; put "$name.md" "docs/results/$name.md" "$me: $name" && break
      sleep $((try * 3))
    done
    # It is safe on the branch now. Left here it would stand in the way of the
    # next "git pull", which brings the same file.
    look
    if on_branch "$name.md" && ! git ls-files --error-unmatch "docs/results/$name.md" >/dev/null 2>&1; then
      rm -f "docs/results/$name.md"
    fi
  else
    touch "target/runs/$name.failed"
  fi
done
echo "$(date -u +%H:%M) nothing left to take"
