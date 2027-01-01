#!/usr/bin/env bash
# Gathers what is written for this repository into three text files, for pasting or
# uploading to an assistant that cannot read GitHub:
#   llm/silk-and-sails-source.txt   the engine, the worlds, tests and live records,
#                                   what matters most first, as a reader may cut
#                                   off the end
#   llm/silk-and-sails-app.txt      the app, and the settings of its pictures
#   llm/silk-and-sails-records.txt  old results, histories, the settings guide,
#                                   finished trials, reviews, art, lists of names
# The first lists what is in the other two. None has docs/archive, pictures, fonts,
# Cargo.lock or the generated picture table.
# Run by build-web.sh, and by the commit hook in tools/hooks.
set -euo pipefail
cd "$(dirname "$0")/.."
source=llm/silk-and-sails-source.txt
app=llm/silk-and-sails-app.txt
records=llm/silk-and-sails-records.txt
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
mapfile -t tracked < <(git ls-files | LC_ALL=C sort |
  grep -v -e '^llm/' -e '^docs/archive/' -e '^Cargo\.lock$' -e '\.\(png\|jpg\|ico\|wasm\|ttf\)$' -e '^crates/app/src/sheets\.rs$')
declare -A placed=()
first=()

# Puts the tracked files that match a pattern next, once each. A `*` stops at a
# slash; `**` does not.
add() {
  local want f
  for want in "$@"; do
    want=$(printf '%s' "$want" | sed 's/[.]/\\./g; s/\*\*/@/g; s/\*/[^\/]*/g; s/@/.*/g')
    for f in "${tracked[@]}"; do
      if [[ -z ${placed[$f]:-} && -f $f && $f =~ ^$want$ ]]; then
        placed[$f]=1
        first+=("$f")
      fi
    done
  done
}

# 1. How the repository works, what is asked and what history says.
add CLAUDE.md README.md Cargo.toml docs/README.md docs/roadmap.md docs/open_questions.md \
  docs/tuning_rubric.md docs/historical_benchmarks.md docs/primers/units.md
# 2. The engine.
add crates/core/Cargo.toml crates/core/build.rs 'crates/core/src/*.rs'
# 3. The worlds.
add 'packs/*.toml' 'regions/*.toml'
# 4. Tests and measuring programs.
add 'crates/core/tests/**' 'crates/core/examples/*.rs'
# 5. What is on and why, and the work under way.
add docs/settings.md docs/decisions.md docs/results/README.md docs/run_queue.txt \
  'tools/*.sh' 'tools/hooks/*' build-web.sh .github/workflows/pages.yml
# The trials of runs that have no result yet.
while IFS='|' read -r name _ command; do
  case $name in '#'* | '') continue ;; esac
  [ -e "docs/results/${name// /}.md" ] && continue
  for trial in $(grep -o 'trials/[A-Za-z0-9_./-]*\.toml' <<< "$command"); do add "$trial"; done
done < docs/run_queue.txt
# Last, as they are long: the newest results.
mapfile -t newest < <(printf '%s\n' "${tracked[@]}" | grep '^docs/results/R-' | sort -rV | head -n 2)
add "${newest[@]}"

# The app has a file of its own.
for_source=("${first[@]}")
first=()
add crates/app/Cargo.toml 'crates/app/src/*.rs' 'assets/*.toml'
for_app=("${first[@]}")
first=("${for_source[@]}")

rest=()
for f in "${tracked[@]}"; do
  [[ -n ${placed[$f]:-} || ! -f $f ]] || rest+=("$f")
done

files() {
  local f
  for f in "$@"; do
    printf '\n===== FILE: %s =====\n\n' "$f"
    cat "$f"
  done
}
{
  echo "Version: $version"
  echo "Silk and Sails: the source of this repository in one file, the most important first."
  echo "A bottom-up trade and economy simulator in Rust, shown as a web page."
  echo "Each file starts with a line of the form ===== FILE: path ====="
  echo "Left out of all three files: docs/archive (old records), Cargo.lock, built output, pictures and their table, fonts, and third-party libraries."
  printf '\nFiles here (%d):\n' "${#first[@]}"
  printf '  %s\n' "${first[@]}"
  printf '\nNot here, but in %s (%d), the app. They exist, and are not missing:\n' "$app" "${#for_app[@]}"
  printf '  %s\n' "${for_app[@]}"
  printf '\nNot here, but in %s (%d). They exist, and are not missing:\n' "$records" "${#rest[@]}"
  printf '  %s\n' "${rest[@]}"
  files "${first[@]}"
} > "$source"
{
  echo "Version: $version"
  echo "Silk and Sails: the app, drawn with egui, for the desktop and the web page."
  echo "The engine is in $source. Each file starts with a line of the form ===== FILE: path ====="
  printf '\nFiles here (%d):\n' "${#for_app[@]}"
  printf '  %s\n' "${for_app[@]}"
  files "${for_app[@]}"
} > "$app"
{
  echo "Version: $version"
  echo "Silk and Sails: old results, histories, the settings guide, finished trials, reviews, art and names."
  echo "The code is in $source. Each file starts with a line of the form ===== FILE: path ====="
  printf '\nFiles here (%d):\n' "${#rest[@]}"
  printf '  %s\n' "${rest[@]}"
  files "${rest[@]}"
} > "$records"
echo "Wrote $source (${#first[@]} files, $(($(wc -c < "$source") / 1024)) KB), $app (${#for_app[@]} files, $(($(wc -c < "$app") / 1024)) KB) and $records (${#rest[@]} files, $(($(wc -c < "$records") / 1024)) KB)"
