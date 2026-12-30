#!/usr/bin/env bash
# The way out when what keeps the page on a device is itself what is broken: builds the site into $CALC_SITE-off, with a sw.js that lets go of the page.
# That folder can be put live as it is, and stay as long as it is needed. The next usual build is kept again.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$CALC_ROOT"

tools/build.sh
rm -rf -- "${CALC_SITE:?}-off"
cp -r "$CALC_SITE" "$CALC_SITE-off"
node tools/names.mjs --off "$CALC_SITE-off"
echo "to be put live: $CALC_SITE-off"
