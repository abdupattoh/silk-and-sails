#!/bin/sh
# Works through docs/run_queue.txt, one measurement after another. Any number of
# machines can share it: each claims a run on the branch "runs" before it starts,
# and puts the result there after. Nothing has to be pulled or pushed by hand.
#   nohup tools/run-queue.sh cloud >target/runs/queue.log 2>&1 &
# The word names the machine, for its claims; it is public. When nothing is left
# it looks again every five minutes, until it is stopped.
#
# Every run works in a copy of its own, target/queue/tree, at one commit of main:
# the list, the programs, the packs and the trials all come from there. So work
# going on in this folder cannot change a run, nor can "git pull". If it is cut
# short, start the queue again: the run goes on at the commit it began with, from
# the worlds it had finished. Only those under way are lost.
#
# Each line of the list: name | what is asked | command. "#" begins a remark. A
# program is named target/abl/EXAMPLE and is built from the run's own commit. A
# run that fails is tried again only once main has moved on.
# A machine that will not come back leaves its claim behind: take it back with
#   tools/run-queue.sh --release NAME
# To see who does what, and bring the results of every machine into docs/results:
#   tools/run-queue.sh --collect
#
# To stop runs on every machine, from any of them:
#   tools/run-queue.sh --stop all       everything, everywhere
#   tools/run-queue.sh --stop hp845     what this machine does, and it takes no more
#   tools/run-queue.sh --stop R-092     this run, whoever has it (or its full name)
#   tools/run-queue.sh --go WORD        lets it go again; "--go all" lifts every stop
# A machine sees it within a minute. Worlds already finished are kept, so a run let
# go again on the same machine goes on from them. A machine told to stop stays
# switched on, waiting. A run that takes over an hour (QUEUE_LIMIT, in minutes) is
# stopped in this way, unless what is asked ends in "(long)"; --go gives it another.
# Each takes up changes to this file on main by itself.
cd "${QUEUE_HOME:-$(dirname "$0")/..}" || exit 1
branch=refs/heads/runs
seen=refs/remotes/origin/runs

look() { git fetch -q origin "+$branch:$seen" 2>/dev/null; }
on_branch() { git cat-file -e "$seen:$1" 2>/dev/null; }

# Puts a file on the branch, or takes it off if no file is given, without
# touching the work at hand. Fails if another machine got there first.
put() {
  files=$(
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
  made=$(git commit-tree $parent -m "$3" "$files") && git push -q origin "$made:$branch" 2>/dev/null
}

# Whether this run, or this machine, has been told to stop.
stopped() {
  for word in $(git show "$seen:stop" 2>/dev/null); do
    case $word in all | "$me" | "$1") return 0 ;; esac
    case $1 in "$word"-*) return 0 ;; esac
  done
  return 1
}

if [ "$1" = --release ]; then
  look; put "$2.claim" "" "Release $2"; exit
fi
if [ "$1" = --stop ] || [ "$1" = --go ]; then
  word=${2:?a run, a machine, or all}
  case $word in *[!A-Za-z0-9_./-]*) echo "A name has letters, figures and . / - _ only." >&2; exit 2 ;; esac
  list=$(mktemp)
  for try in 1 2 3 4 5; do
    look
    git show "$seen:stop" 2>/dev/null | grep -vxF -e "$word" > "$list"
    [ "$1" = --stop ] && echo "$word" >> "$list"
    [ "$1 $word" = "--go all" ] && : > "$list"
    put stop "$list" "${1#--} $word" && { look; echo "told to stop: $(git show "$seen:stop" | tr '\n' ' ')"; rm -f "$list"; exit 0; }
    sleep "$try"
  done
  echo "could not reach the branch runs" >&2; exit 1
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
  halt=$(git show "$seen:stop" 2>/dev/null | tr '\n' ' ')
  [ -n "$halt" ] && echo "told to stop: $halt"
  exit
fi
me=${1:?a name for this machine}
case $me in -*) echo "Unknown: $me. See the head of tools/run-queue.sh; a machine's name does not begin with a dash." >&2; exit 2 ;; esac
home=$PWD
tree=$home/target/queue/tree
export CARGO_TARGET_DIR="$home/target/queue/build"
mkdir -p target/queue target/runs
child=""
halt_child() { [ -n "$child" ] && kill -TERM "-$child" 2>/dev/null; }
trap 'halt_child; exit 130' INT TERM HUP
trap halt_child EXIT

# Whether the run is done, under way on another machine, or failed on this commit.
taken() {
  stopped "$1" && return 0
  git cat-file -e "$main:docs/results/$1.md" 2>/dev/null && return 0
  on_branch "$1.md" && return 0
  [ "$(cat "target/queue/$1.failed" 2>/dev/null)" = "$main" ] && return 0
  on_branch "$1.claim" && [ "$(git show "$seen:$1.claim")" != "$me" ]
}

# Puts the copy at the commit a run began with, or at main as it is now.
at_commit() {
  commit=$(cat "target/queue/$1.commit" 2>/dev/null)
  git cat-file -e "$commit^{commit}" 2>/dev/null || commit=$main
  [ -e "$tree/.git" ] || { git worktree prune; rm -rf "$tree"; git worktree add -q --detach "$tree" "$commit" || return 1; }
  git -C "$tree" checkout -q --force --detach "$commit" || return 1
  echo "$commit" > "target/queue/$1.commit"
}

while :; do
  line=""
  look
  # Spelled out, as a clone may keep no copy of main.
  git fetch -q origin +refs/heads/main:refs/remotes/origin/main 2>/dev/null
  main=$(git rev-parse -q --verify refs/remotes/origin/main) && git show "$main:docs/run_queue.txt" > target/queue/list ||
    { echo "$(date -u +%H:%M) cannot reach main; trying again in a minute"; sleep 60; continue; }
  # A newer version of this file on main takes over, from a copy of its own.
  if git show "$main:tools/run-queue.sh" > target/queue/newer.sh 2>/dev/null && sh -n target/queue/newer.sh && ! cmp -s target/queue/newer.sh "$0"; then
    mv target/queue/newer.sh target/queue/run-queue.sh
    echo "$(date -u +%H:%M) taking up a newer tools/run-queue.sh"
    QUEUE_HOME=$home exec sh "$home/target/queue/run-queue.sh" "$me"
  fi
  while IFS= read -r l; do
    case $l in "#"* | "") continue ;; esac
    name=$(echo "$l" | cut -d'|' -f1 | tr -d ' ')
    taken "$name" || { line=$l; break; }
  done < target/queue/list
  [ -n "$line" ] || { [ "$idle" ] || echo "$(date -u +%H:%M) nothing to take, or told to stop; looking again every five minutes"; idle=yes; sleep "${QUEUE_IDLE:-300}"; continue; }
  idle=""
  if ! on_branch "$name.claim"; then
    echo "$me" > target/queue/claim
    # Lost the race, or no way through: look again.
    put "$name.claim" target/queue/claim "$me takes $name" || { sleep 5; continue; }
    look
  fi
  title=$(echo "$line" | cut -d'|' -f2 | sed 's/^ *//;s/ *$//')
  run=$(echo "$line" | cut -d'|' -f3-)
  echo "$(date -u +%H:%M) $name"
  code=1
  if at_commit "$name"; then
    code=0
    rm -rf "$tree/target/abl"; mkdir -p "$tree/target/abl"
    for program in $(echo "$run" | grep -o 'target/abl/[a-z]*' | sort -u); do
      example=$(basename "$program")
      # Straight to the file run, so that no older program can stand in for it.
      if [ -x "$tree/tools/build-fast.sh" ]; then
        (cd "$tree" && tools/build-fast.sh "$example" "$program") || code=1
      else
        (cd "$tree" && cargo build --release -q -p sim-core --example "$example" && cp "$CARGO_TARGET_DIR/release/examples/$example" "$program") || code=1
      fi
    done
    # Left there if it was cut short before the result was sent off.
    git -C "$tree" ls-files --error-unmatch "docs/results/$name.md" >/dev/null 2>&1 || rm -f "$tree/docs/results/$name.md"
    # The command comes from our own list, and is split and unquoted here once.
    [ $code = 0 ] && {
      eval "set -- $run"
      # In a group of its own, so that all of it can be stopped at once.
      (cd "$tree" && exec setsid tools/record-run.sh "$name" "$title" -- "$@") &
      child=$!
      since=0; began=$(date +%s)
      while kill -0 "$child" 2>/dev/null; do
        sleep 2; since=$((since + 2))
        [ $since -ge "${QUEUE_LOOK:-60}" ] && { since=0; look; stopped "$name" && { halt_child; told=yes; break; }; }
        # Long runs only where their line says so (D-109).
        case $title in *"(long)"*) continue ;; esac
        [ $(($(date +%s) - began)) -lt $((${QUEUE_LIMIT:-60} * 60)) ] && continue
        echo "$(date -u +%H:%M) $name has gone on for ${QUEUE_LIMIT:-60} minutes and is stopped on every machine"
        QUEUE_HOME=$home sh "$0" --stop "$name"; halt_child; told=yes; break
      done
      wait "$child"; code=$?; child=""
    }
  fi
  if [ "$told" ]; then
    told=""
    echo "$(date -u +%H:%M) $name was told to stop; what it had finished is kept"
    until look; ! on_branch "$name.claim" || put "$name.claim" "" "$me stops $name"; do sleep 5; done
  elif [ $code -gt 128 ]; then
    # Stopped from outside, which says nothing against the run.
    echo "$(date -u +%H:%M) $name was stopped; start the queue again to go on"
    exit $code
  elif [ $code = 0 ]; then
    cp "$tree/docs/results/$name.md" "target/queue/$name.md"
    until look; on_branch "$name.md" || put "$name.md" "target/queue/$name.md" "$me: $name"; do sleep 30; done
    rm -f "target/queue/$name.commit"
  else
    echo "$(date -u +%H:%M) $name failed; see target/queue/tree/target/runs/$name.md"
    echo "$main" > "target/queue/$name.failed"
    rm -f "target/queue/$name.commit"
    look; put "$name.claim" "" "$me gives up $name"
  fi
done
