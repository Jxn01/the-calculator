#!/usr/bin/env bash
# Builds the engine and the page into $CALC_SITE.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$CALC_ROOT"

out="${CALC_SITE:?}"
rm -rf -- "${out:?}"
mkdir -p "$out"
cargo build --quiet --release --target wasm32-unknown-unknown -p wasm
# What the compilers note in it about themselves no browser reads.
wasm-opt -O4 --strip-producers --strip-target-features --enable-simd --enable-bulk-memory --enable-sign-ext --enable-nontrapping-float-to-int \
    -o "$out/calc.wasm" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/wasm.wasm"
echo "engine: $(stat -c %s "$out/calc.wasm") bytes, $(gzip -9 -c "$out/calc.wasm" | wc -c) compressed"

# The licence of the dot letters goes along once, in the picture, and not with every script that has them.
bundle() { esbuild --bundle --minify --format=esm --target=es2022 --log-level=warning --legal-comments="${notices:-none}" "$@"; }

cp -r web/static/. "$out/"
node tools/plain.mjs "$out"
bundle web/src/main.ts --outfile="$out/main.js"
esbuild --bundle --minify --format=iife --target=es5 --log-level=warning web/src/old.ts --outfile="$out/old.js"
bundle web/src/worker.ts --outfile="$out/worker.js"
notices=eof bundle web/src/picture/picture.ts --outfile="$out/picture.js"
# Photographs for browsers without a graphics card. They are taken with one, so not here; without them such a browser shows the plain face.
stills="$(node tools/stills.mjs ready)" || true
if [ -n "$stills" ]; then cp -r "$stills" "$out/stills"; bundle web/src/still.ts --outfile="$out/still.js"; fi
bundle web/src/later.ts "--define:STILLS=$([ -n "$stills" ] && echo true || echo false)" --outfile="$out/later.js"
bundle web/src/sound/sound.ts --outfile="$out/sound.js"
cp web/sound/keys-b.mp3 web/sound/printer.mp3 web/surfaces/*.avif "$out/"
node tools/names.mjs "$out"
find "$out" -type f ! -name '*.wasm' ! -path '*/stills/*' -printf '%P\n' | sort | while read -r file; do
    echo "$file: $(stat -c %s "$out/$file") bytes, $(gzip -9 -c "$out/$file" | wc -c) compressed"
done
