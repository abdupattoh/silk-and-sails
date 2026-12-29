#!/bin/sh
# Measures each trial in trials/clamps against the usual game, in both eras.
# Long: run it in the background. The program, packs and trials are copied into
# the output folder first, so that work on the source does not change a run.
#
#     tools/clamp_trials.sh [OUTPUT_DIR]
#
# MAPS, LUCKS and YEARS set how much is run (default 8, 3, 30), and ONLY, a
# pattern such as '2_*', picks trials.
set -eu
cd "$(dirname "$0")/.."
out=${1:-target/clamp_trials}
mkdir -p "$out"
cargo build --release -q -p sim-core --example scorecard
cp target/release/examples/scorecard "$out/scorecard"
rm -rf "$out/packs" "$out/trials"
cp -r packs "$out/packs"
cp -r trials/clamps "$out/trials"
grep -m1 . llm/VERSION.txt > "$out/VERSION.txt"
for pack in northern_1400 steam_1850; do
    for trial in "$out"/trials/${ONLY:-*}.toml; do
        name=$(basename "$trial" .toml)
        # Prices are already as sensitive in 1850.
        case "$pack.$name" in steam_1850.3b_* | steam_1850.all_1400) continue ;; esac
        echo "$pack $name"
        "$out/scorecard" "$trial" --pack "$out/packs/$pack.toml" \
            --maps "${MAPS:-8}" --lucks "${LUCKS:-3}" --years "${YEARS:-30}" \
            > "$out/$pack.$name.txt" 2>&1 || echo "  failed: see $out/$pack.$name.txt"
    done
done
echo done
