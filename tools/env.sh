# Sourced by the other tools: where the toolchain is and where build output goes.
CALC_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
export CALC_ROOT
export CALC_CACHE="${CALC_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/the-calculator}"
# The built site and what cargo has compiled: a folder for each checkout, so that two at work at the same time never measure, serve or link each other's.
export CALC_SITE="$CALC_CACHE/sites/${CALC_ROOT//\//_}"
export CARGO_TARGET_DIR="$CALC_CACHE/targets/${CALC_ROOT//\//_}"
export PATH="$HOME/.cargo/bin:$PATH"
