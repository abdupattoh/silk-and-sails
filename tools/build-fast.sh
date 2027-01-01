#!/bin/sh
# Builds one of the measuring programs for this machine, as fast as it will go:
#   tools/build-fast.sh scorecard target/abl/scorecard
# The engine is built once to note what it is busiest with, run for a few months of
# the British world, and built again by those notes. Worlds come out the same to the
# last bit, some fifth sooner. It takes two or three minutes more, so it is for runs of
# half an hour and up. It needs rustup's llvm-tools (rustup component
# add llvm-tools); without them it is an ordinary build.
set -e
example=$1; out=$2
dir=${CARGO_TARGET_DIR:-$PWD/target}
host=$(rustc -vV | sed -n 's/^host: //p')
merger() { find "$(rustc --print sysroot)" -name 'llvm-profdata*' -type f | head -n 1; }
# build WHERE FLAGS EXAMPLE
build() { CARGO_TARGET_DIR="$dir/$1" RUSTFLAGS="-C target-cpu=native $2" cargo build --release -q -p sim-core --target "$host" --example "$3"; }

plain() {
  echo "an ordinary build of $example: $1" >&2
  CARGO_TARGET_DIR="$dir" cargo build --release -q -p sim-core --example "$example"
  cp "$dir/release/examples/$example" "$out"
}
merge=$(merger)
[ -n "$merge" ] || { plain "for a faster one, first: rustup component add llvm-tools"; exit; }

notes=$dir/notes
learn() {
  build learn "-C profile-generate=$notes/raw" days || return 1
  days=$dir/learn/$host/release/examples/days
  # Nothing new to learn of an engine already watched.
  cksum "$days" | cmp -s - "$notes/of" && [ -s "$notes/all.profdata" ] && return 0
  rm -rf "$notes"; mkdir -p "$notes/raw"
  # shellcheck disable=SC2046
  "$days" 200 packs/northern_1400.toml $(grep -v '#' trials/britain/bundle.txt) >/dev/null &&
    "$merge" merge -o "$notes/all.profdata" "$notes"/raw/*.profraw && cksum "$days" > "$notes/of"
}
if learn && build fast "-C profile-use=$notes/all.profdata" "$example"; then
  cp "$dir/fast/$host/release/examples/$example" "$out"
else
  plain "the notes could not be made or used"
fi
