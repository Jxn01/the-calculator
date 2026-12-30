#!/usr/bin/env bash
# Makes the pictures of the surfaces in web/surfaces: from scans that their makers gave to everybody, and from how the calculator is built.
#   tools/surfaces/bake.sh [desk] [case]
# Needs python with numpy, scipy and pillow, and avifenc. The scans are fetched once.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../env.sh"
cd "$CALC_ROOT/tools/surfaces"
export CALC_CACHE
mkdir -p "$CALC_CACHE/scans" "$CALC_CACHE/baked"

scan() {  # name map size
    local folder="$CALC_CACHE/scans/$1" file="$CALC_CACHE/scans/$1/$2-$3.jpg" from
    [ -s "$file" ] && return
    mkdir -p "$folder"
    [ -s "$folder/files.json" ] || curl -fsS -m 60 -A "texture-browser" "https://api.polyhaven.com/files/$1" -o "$folder/files.json"
    from=$(python3 -I -c 'import json, sys; maps = json.load(open(sys.argv[1])); print(next(m for name, m in maps.items() if name.lower().startswith(sys.argv[2]))[sys.argv[3]]["jpg"]["url"])' "$folder/files.json" "$2" "$3")
    curl -fsS -m 300 -A "texture-browser" "$from" -o "$file.part"
    mv "$file.part" "$file"
}

bake() { python3 "$1.py" && python3 pack.py "$1" "$CALC_ROOT/web/surfaces"; }

for map in diff nor_gl rough disp; do scan coated_pine "$map" 8k; done
scan blue_metal_plate diff 8k
node shape.mjs "$CALC_CACHE/baked/shape.json"
jobs_=()
for surface in "${@:-desk case}"; do for one in $surface; do bake "$one" & jobs_+=($!); done; done
for one in "${jobs_[@]}"; do wait "$one"; done
