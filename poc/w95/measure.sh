#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# Everything at once (Git Bash on Windows, with WSL): builds the program, starts
# the machine, runs every theme at every speed, writes the tables, stops.
#
#   measure.sh [OUT [THEMES [CYCLES]]]
#   measure.sh /d/tmp/w95 "material w9x winui" "9000 25000 41500 58000"
#
# With MOVES=1 it runs each movement instead (`scenes:moves`), with the movements
# on, off and left to the Pacer.
set -e
cd "$(dirname "$0")"
OUT=${1:-/d/tmp/w95-out}; THEMES=${2:-w9x material winui}; CYCLES=${3:-9000 25000 41500 58000}
mkdir -p "$OUT"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/d/tmp/cargo-target/uui-w95}
bash build.sh
inside() { echo "/mnt$(cygpath -a "$1")"; }
guest() { MSYS_NO_PATHCONV=1 wsl -d "${W95_WSL:-Ubuntu-24.04}" -- env "W95_EXE=$EXE" python3 -I "$HERE/guest.py" "$@"; }
HERE=$(inside .); EXE=$(inside "$CARGO_TARGET_DIR/i586-win9x/release/w95.exe"); DIR=$(inside "$OUT")
guest start
trap 'guest stop' EXIT
if [ -n "$MOVES" ]; then
  for theme in $THEMES; do
    for cycles in $CYCLES; do
      files=()
      for how in on/hurry:0 off/motion:0 auto/hurry:1; do
        name=$theme-${how%/*}-$cycles.txt
        guest run "$DIR/$name" "theme:$theme" scenes:moves "${how#*/}" --cycles "$cycles" --limit 900 > /dev/null
        files+=("${how%/*}=$(cygpath -m "$OUT")/$name")
      done
      { echo "### $theme at $cycles"; echo; python -I moves.py "${files[@]}"; echo; } | tee -a "$OUT/moves.md"
    done
  done
  exit
fi
for theme in $THEMES; do
  for cycles in $CYCLES; do
    guest run "$DIR/$theme-$cycles.txt" "theme:$theme" secs:5 --cycles "$cycles" --limit 900 > /dev/null
    echo "$theme at $cycles"
  done
done
python -I table.py "$(cygpath -m "$OUT")" | tee "$OUT/tables.md"
