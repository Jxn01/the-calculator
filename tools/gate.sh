#!/usr/bin/env bash
# Everything that must hold before a change is kept. Exit 0 only when all of it does.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$CALC_ROOT"
renice -n 19 -p $$ >/dev/null   # it uses every core, and somebody may be working on this computer

ENGINE_LIMIT=163840   # bytes, compressed
PAGE_LIMIT=20480      # the same, for everything else the page needs to work
PICTURE_LIMIT=61440   # the same, for the picture, which the page fetches when it already works
KEEPER_LIMIT=1280     # the same, for what keeps the page on the device
SURFACES_LIMIT=3145728 # as they are, for the pictures of desk and case, all together
LATER_LIMIT=7168      # the same, for what every browser fetches then: the paper, the words for a screen reader, and what lays the picture over the page
STILL_LIMIT=20480     # the same, for what draws on a photograph, where there is no graphics card
SOUND_LIMIT=8192      # the same, for what plays the sound of the keys and the printer, and the movement it comes from
KEYS_LIMIT=49152      # the recordings themselves, each a file of its own: the keys
PRINTER_LIMIT=98304   # and the printer
log="$(mktemp -d)"; trap 'rm -rf -- "${log:?}"' EXIT
names=()

# Node's tests are always started with the reporter that names what failed at the end, as only the end of a failed step is shown.
step() {  # name command...: starts it and goes on
    local name="$1"; shift
    names+=("$name")
    ( start=$SECONDS; "$@" >"$log/$name.out" 2>&1; echo "$? $((SECONDS - start))" >"$log/$name.end" ) &
}

weigh() {  # name: how many bytes a file of the site is, compressed, whatever its content adds to its name
    local file; file=$(node tools/names.mjs --built "$CALC_SITE" "$1") || return 1
    gzip -9 -c <"$file" | wc -c
}

engine_size() {
    local size; size=$(weigh calc.wasm) || return 1
    echo "engine: $size bytes compressed, limit $ENGINE_LIMIT"
    [ "$size" -gt 0 ] && [ "$size" -le "$ENGINE_LIMIT" ]
}

tests_in() {  # folder: node calls it a success when it finds no test at all
    local files=("$1"/*.test.ts)
    [ -f "${files[0]}" ] && node --test --test-reporter=spec "${files[@]}"
}

page_size() {
    local total=0 size file
    for file in index.html style.css old.js main.js worker.js; do
        size=$(weigh "$file") || return 1
        total=$((total + size))
        echo "$file: $size"
    done
    echo "page: $total bytes compressed, limit $PAGE_LIMIT"
    [ "$total" -gt 1024 ] && [ "$total" -le "$PAGE_LIMIT" ]
}

keeper_size() {
    local size; size=$(weigh sw.js) || return 1
    echo "what keeps the page: $size bytes compressed, limit $KEEPER_LIMIT"
    [ "$size" -gt 256 ] && [ "$size" -le "$KEEPER_LIMIT" ]
}

picture_size() {
    local size; size=$(esbuild --bundle --minify --format=esm --target=es2022 web/src/picture/picture.ts | gzip -9 -c | wc -c)
    echo "picture: $size bytes compressed, limit $PICTURE_LIMIT"
    [ "$size" -gt 1024 ] && [ "$size" -le "$PICTURE_LIMIT" ]  # an empty bundle weighs next to nothing
}

licence() {  # the dot letters may only be passed on with it, and once is enough
    local with; with=$(grep -l "Adafruit Industries" "$CALC_SITE"/*.js)
    echo "the licence of the dot letters is in: ${with:-nothing}"
    [ "$with" = "$(node tools/names.mjs --built "$CALC_SITE" picture.js)" ]
}

surfaces_size() {
    local size; size=$(cat web/surfaces/*.avif | wc -c)
    echo "surfaces: $size bytes, limit $SURFACES_LIMIT"
    [ "$(ls web/surfaces/*.avif | wc -l)" -eq 4 ] && [ "$size" -gt 1048576 ] && [ "$size" -le "$SURFACES_LIMIT" ]
}

later_size() {  # weighed with what a page has that has photographs
    local name limit size
    for name in later still; do
        [ "$name" = later ] && limit=$LATER_LIMIT || limit=$STILL_LIMIT
        size=$(esbuild --bundle --minify --format=esm --target=es2022 --legal-comments=none --define:STILLS=true "web/src/$name.ts" | gzip -9 -c | wc -c)
        echo "$name: $size bytes compressed, limit $limit"
        [ "$size" -gt 1024 ] && [ "$size" -le "$limit" ] || return 1
    done
}

sound_size() {
    local size; size=$(printf 'export * from "./web/src/%s.ts";' sound/sound sound/tick picture/dome | esbuild --bundle --minify --format=esm --target=es2022 | gzip -9 -c | wc -c)
    echo "sound: $size bytes compressed, limit $SOUND_LIMIT"
    [ "$size" -gt 1024 ] && [ "$size" -le "$SOUND_LIMIT" ] || return 1
    local file limit
    for file in web/sound/*.mp3; do
        case "$file" in */keys-*) limit=$KEYS_LIMIT;; */printer.mp3) limit=$PRINTER_LIMIT;; *) limit=0;; esac
        size=$(stat -c %s "$file")
        echo "${file##*/}: $size bytes, limit $limit"
        [ "$size" -gt 1024 ] && [ "$size" -le "$limit" ] || return 1
    done
}

# None of these needs another one's result, so they run side by side.
step "notes"        python3 tools/no_dev_notes.py
step "format"       cargo fmt --all --check
step "lint"         cargo clippy --quiet --workspace --all-targets -- -D warnings
step "tests"        cargo test --quiet --workspace
step "tests as shipped" cargo test --quiet --profile shipped -p num -p calc
# The Rust tests run without vector instructions; this runs the engine's own arithmetic with them.
step "large numbers" python3 crates/num/tests/large_against_gmp.py --digits 2000 100000
step "page types"   tsc -p web
step "keeper types" tsc -p web/keeper
step "page tests"   tests_in web/test
step "picture types" tsc -p web/look
step "picture tests" tests_in web/look
step "picture size" picture_size
step "surfaces size" surfaces_size
step "later size"   later_size
step "sound size"   sound_size
step "referee"      python3 tools/oracle.py --self-test
step "own folder"   node --test --test-reporter=spec tools/build.test.mjs
step "names"        node --test --test-reporter=spec tools/names.test.mjs
step "stills"       node --test --test-reporter=spec tools/stills.test.mjs
step "deploy"       timeout 900 node --test --test-reporter=spec tools/deploy.test.mjs
step "build"        tools/build.sh
wait
# These try and weigh what the build made.
engine=$(node tools/names.mjs --built "$CALC_SITE" calc.wasm)
step "engine"       env ENGINE="$engine" node --test --test-reporter=spec 'crates/wasm/tests/*.test.mjs'
# Two other systems say what the answers are. The same entries every time, and no clock: the verdict must not depend
# on the day or on what else is running. New entries every time: `tools/oracle.py`, by hand.
step "answers once wrong" python3 tools/oracle.py --no-clock --list found --jobs 2
step "answers of the page's engine" env ENGINE="$engine" python3 tools/oracle.py --no-clock --engine shipped --list found --jobs 2
for part in 1 2 3; do
    step "answers, part $part" python3 tools/oracle.py --no-clock --seed "gate$part" --count 1000 --jobs 2
done
# One number written twice, or two that nearly are one: here a false "true" would show, and no reference is needed.
step "one number or two" python3 tools/oracle.py --no-clock --family twins --unaided --seed gate --count 1000 --budget 100000000 --shrugs 30 --jobs 2
# A larger budget may end an "over" and add digits, and change nothing else. Each "over" is also tried as a "cant", which has to be noticed.
step "every budget" python3 tools/oracle.py --no-clock --budgets 100000,1000000,10000000,100000000 --seed gate2 --count 3000 --jobs 2
# A calculator with small limits of forms meets one in many of these entries; hardly any entry meets a usual one. It may know less, and say nothing else.
step "small limits" python3 tools/oracle.py --small-limits --family roots --seed gate --count 6000 --jobs 2
# The time only ends one that hangs. A busy computer needs several times as long as an idle one.
step "page, as used" timeout 900 node tools/e2e.mjs
step "page, offline" timeout 900 node tools/offline.mjs
step "engine size"  engine_size
step "page size"    page_size
step "keeper size"  keeper_size
step "licence"      licence
wait

failed=0
for name in "${names[@]}"; do
    code=missing took=0   # a step that never reported its end has failed
    [ -f "$log/$name.end" ] && read -r code took <"$log/$name.end"
    if [ "$code" = 0 ]; then
        printf 'ok    %-18s %3ds\n' "$name" "$took"
    else
        printf 'FAIL  %-18s %3ds\n' "$name" "$took"; tail -40 "$log/$name.out"; failed=1
    fi
done
# Photographs need a graphics card, which this does without. Older ones only look a little unlike the picture, so nothing fails.
node tools/stills.mjs ready 2>&1 >/dev/null | sed 's/^/note: /'
if [ "$failed" = 0 ]; then echo "gate: green"; else echo "gate: RED"; fi
exit "$failed"
