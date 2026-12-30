#!/usr/bin/env bash
# Puts a commit live: a fresh clone of it goes through the gate and is built, laid down as a release of its own, compared, and made the live one by one rename.
# Then every file is asked for at the public address, and if anything is wrong there, the last release is live again by itself.
#   tools/deploy.sh [--no-gate] [COMMIT]    main, when no commit is named. --no-gate: for one whose gate was green already
#   tools/deploy.sh --off [COMMIT]          with the switch that lets go of the page, see the README
#   tools/deploy.sh --rollback              the release that was live before; once more, and it goes forward again
#   tools/deploy.sh --first [COMMIT]        where something is live that is no calculator, and is to go. Without this it is left alone
# Where to stands in the environment, or else in .env.deploy, which is never committed:
#   DEPLOY_HOST      as ssh knows it; empty for a folder of this computer
#   DEPLOY_FOLDER    from its root on. The releases go to its folder "releases", and "current" is a link to the live one: that is what has to be served
#   DEPLOY_URL       where everybody finds it
set -euo pipefail
shopt -s inherit_errexit
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$CALC_ROOT"

SSH="ssh -o BatchMode=yes -o ConnectTimeout=20 -o ServerAliveInterval=10"   # it asks nothing, and does not wait for ever for one that is gone
KEPT=3                           # so many releases of its own stay there
MARK="made by tools/deploy.sh as"   # with its name the first line of the file .release in each of them: nothing without it is ever deleted, nor a copy by another name
NAMED='[A-Za-z0-9_-]+\.[0-9a-f]{8}\.[a-z0-9]+|stills/[0-9a-f]{8}/'   # a name that says what is in it

die() { echo "$*" >&2; exit 1; }

# ---- What is done where the site is. These run there, each in a shell of its own; the first word is always the folder.
# What may fail stands in an assignment of its own, here and below: in a comparison, or where another command reads it, it would only look like an empty answer.

ours() {  # folder release: whether it was made here
    [ -d "$1/releases/$2" ] && [ ! -L "$1/releases/$2" ] && [ "$(head -n 1 "$1/releases/$2/.release" 2>/dev/null)" = "$MARK $2" ]
}

live() {  # folder: the name of the release that is live, or nothing
    [ -d "$1" ] || { echo "there is no $1" >&2; return 1; }
    [ -e "$1/current" ] || [ -L "$1/current" ] || return 0
    local at; at="$(readlink -f "$1/current")"
    if [ ! -L "$1/current" ] || [ ! -d "$at" ] || [ "${at%/*}" != "$(readlink -f "$1/releases")" ]; then echo "$1/current does not lead to a release" >&2; return 1; fi
    echo "${at##*/}"
}

about() {  # folder release: what was written down when it was made
    ! ours "$1" "$2" || cat "$1/releases/$2/.release"
}

shows() {  # folder release: what its page is, by its hash, and before it whether that is a calculator: one from here, or one that has the engine beside it
    local one is="" sum
    if ours "$1" "$2"; then is="calculator "; fi
    for one in "$1/releases/$2"/calc.wasm "$1/releases/$2"/calc.*.wasm; do [ ! -f "$one" ] || is="calculator "; done
    sum="$(sha256sum <"$1/releases/$2/index.html")"
    echo "$is${sum%% *}"
}

number() {  # folder release: its place in the order in which they were made. Only digits, because it is reckoned with
    local of; of="$(sed -nE '/^number [0-9]{1,15}$/{s/^number 0*([0-9])/\1/p;q}' "$1/releases/$2/.release")"
    echo "${of:-0}"
}

free() {  # folder name: this one, or the next like it that no release has
    local name="$2" i=2
    while [ -e "$1/releases/$name" ]; do name="$2-$i"; i=$((i + 1)); done
    echo "$name"
}

make() {  # folder release before sums: lays down an empty one
    local last=0 one
    for one in "$1"/releases/*/; do
        one="$(basename "$one")"
        if ours "$1" "$one"; then one="$(number "$1" "$one")"; [ "$one" -le "$last" ] || last="$one"; fi
    done
    mkdir -p "$1/releases"
    mkdir "$1/releases/$2"
    printf '%s %s\nnumber %s\nafter %s\n%s\n' "$MARK" "$2" "$((last + 1))" "$3" "$4" >"$1/releases/$2/.release"
}

# A page that is open while the next build goes live still asks for its own files. Those of the one release before are enough. Who keeps the page needs none of them, however many
# builds have gone by: the device has all, or gets the newest build at the next opening. Who does not (a private window, a first visit that is cut short) has nothing older open than
# the page of the last build, unless two go live while it is open: then a long calculation tells that it cannot be made, and everything else still works.
needed() {  # folder release: the files that its pages ask for. They stand in the three that everybody asks for by one name for ever
    cd "$1/releases/$2"
    local names one
    names="$(for one in index.html manifest.json sw.js; do [ ! -e "$one" ] || cat "$one"; done | { grep -oE "$NAMED" || [ $? = 1 ]; } | sort -u)"
    # One from before the files had such names: whatever it has may be asked for, except the page itself.
    if [ -z "$names" ]; then find . -type f ! -path ./index.html ! -path ./.release -printf '%P\n'; return; fi
    while read -r one; do
        if [ -d "$one" ]; then find "${one%/}" -type f; elif [ -f "$one" ]; then echo "$one"; else echo "note: $2 has no $one" >&2; fi
    done <<<"$names"
}

copy() {  # folder from to files...: copies what the other one does not have yet
    local from="$1/releases/$2" to="$1/releases/$3" file; shift 3
    for file in "$@"; do
        [ ! -e "$to/$file" ] || continue
        if [[ "$file" =~ \.([0-9a-f]{8})\.[a-z0-9]+$ ]] && [ "$(sha256sum <"$from/$file" | cut -c 1-8)" != "${BASH_REMATCH[1]}" ]; then echo "note: $from/$file is damaged and stays behind" >&2; continue; fi
        mkdir -p "$(dirname "$to/$file")"
        cp -- "$from/$file" "$to/$file"
        cmp -- "$from/$file" "$to/$file"
    done
}

sums() {  # folder: what is in each file of it
    cd "$1"
    find . -type f ! -path ./.release -printf '%P\0' | LC_ALL=C sort -z | xargs -0 -r sha256sum
}

swap() {  # folder from to: makes another release the live one, if the first still is
    local now; now="$(live "$1")"
    [ "$now" = "$2" ] || { echo "$2 is not live any more: somebody else is at work there" >&2; return 1; }
    if [ -z "$3" ]; then rm -f -- "$1/current"; return; fi
    [ -d "$1/releases/$3" ] || { echo "$3 is not there any more" >&2; return 1; }
    ln -sfn "releases/$3" "$1/current.new"
    mv -T "$1/current.new" "$1/current"
}

drop() {  # folder release: deletes one, if it was made here and is not live
    case "$2" in ""|.|..|*/*) return 1;; esac
    ours "$1" "$2" || { echo "$2 was not made here" >&2; return 1; }
    local now; now="$(live "$1")"
    [ "$now" != "$2" ] || { echo "$2 is live" >&2; return 1; }
    rm -rf -- "${1:?}/releases/${2:?}"
}

prune() {  # folder how-many back: the newest stay, and the one to which there has to be a way back, however many were broken off since
    local now one of; now="$(live "$1")"
    for one in "$1"/releases/*/; do
        one="$(basename "$one")"
        if ours "$1" "$one"; then of="$(number "$1" "$one")"; echo "$of $one"; fi
    done | sort -rn | tail -n "+$(($2 + 1))" | while read -r _ one; do
        [ "$one" = "$now" ] || [ "$one" = "$3" ] || drop "$1" "$one"
    done
}

there() {  # one of these, and what it is told
    local program
    program="set -euo pipefail; shopt -s inherit_errexit; umask 022; $(declare -p MARK NAMED)
$(declare -f ours live about shows number free make needed copy sums swap drop prune)
$(printf '%q ' "$@") </dev/null"
    if [ -n "$host" ]; then $SSH "$host" bash -s <<<"$program"; else bash -s <<<"$program"; fi
}

# ---- What everybody gets.

ask() {  # path: what comes goes to the files head and body, and its status is told. What breaks off on the way is asked for again
    local code i
    for i in 1 2 3; do
        : >"$work/head"; : >"$work/body"
        code="$(curl -sS --compressed --max-time 60 -D "$work/head" -o "$work/body" -w '%{http_code}' -- "$url/$1")" && [[ "$code" != 5* ]] && break
        [ "$i" = 3 ] || sleep 1
    done
    echo "$code"
}

says() { grep -qiE "^$1:.*($2)" "$work/head"; }   # header pattern: what the server says of that which has just come

came() { local sum; sum="$(sha256sum <"$work/body")"; echo "${sum%% *}"; }   # what it is, by its hash

seen() {  # sums: compares every file at the public address. The first that is wrong is enough: until it has gone back, everybody gets that build
    local sum file path code got kind
    while read -r sum file; do
        path="$file"; [ "$file" != index.html ] || path=""
        code="$(ask "$path")"; got="$(came)"
        if [ "$code" != 200 ] || [ "$got" != "$sum" ]; then echo "$url/$path is not what was put there (status $code)"; return 1; fi
        if [[ "$file" =~ ^stills/[0-9a-f]{8}/|^($NAMED)$ ]]; then says cache-control immutable || { echo "$url/$path may not be kept for ever, though its name says what is in it"; return 1; }
        elif says cache-control immutable || ! says cache-control 'no-cache|no-store'; then echo "$url/$path may be kept without asking again, though its name does not say what is in it"; return 1; fi
        # Without these a browser does not take it for what it is, and the page stands still.
        case "$file" in *.html) kind=text/html;; *.css) kind=text/css;; *.js) kind=javascript;; *.wasm) kind=application/wasm;; *) continue;; esac
        says content-type "$kind" || { echo "$url/$path comes as another kind of file than $kind"; return 1; }
    done <<<"$1"
    # Or a file that is missing for a moment would be missing for a year.
    code="$(ask nothing.00000000.js)"
    if [ "$code" != 404 ] || says cache-control 'immutable|max-age=[1-9]'; then echo "$url/nothing.00000000.js is not there, and that has to be told by a 404 that nobody keeps (status $code)"; return 1; fi
}

# ---- The work.

gate=1 off="" back="" first="" commit=""
for word in "$@"; do
    case "$word" in
        --no-gate) gate="";;
        --off) off=1;;
        --rollback) back=1;;
        --first) first=1;;
        -*) die "$word is nothing that this knows";;
        *) [ -z "$commit" ] || die "only one commit can go live"; commit="$word";;
    esac
done
[ -z "$back" ] || [ -z "$off$commit$first" ] || die "--rollback goes to the release before, and to nothing else"

# All of it from one place: a folder meant for this computer never goes to a host that stands in the file.
if [ -z "${DEPLOY_HOST+x}${DEPLOY_FOLDER+x}${DEPLOY_URL+x}" ] && [ -f .env.deploy ]; then source ./.env.deploy; fi
host="${DEPLOY_HOST:-}" folder="${DEPLOY_FOLDER:-}" url="${DEPLOY_URL:-}"
unset DEPLOY_HOST DEPLOY_FOLDER DEPLOY_URL   # the gate tries this program too, and what it tries must never find the real place
folder="${folder%/}" url="${url%/}"
[[ "$folder" = /* ]] && [ -n "$url" ] || die "DEPLOY_FOLDER (from the root on) and DEPLOY_URL say where it goes, in the environment or in .env.deploy"

mkdir -p "$CALC_CACHE"
exec 9>"$CALC_CACHE/deploy.lock"
flock -n 9 || die "another one is going live from this computer"

work="$(mktemp -d "$CALC_CACHE/deploy-XXXXXX")" built="" new="" before="" unsure="" job=""

apart() {  # command...: runs it as a group of its own, so that all of it can be ended, and waits
    setsid "$@" &
    job=$!
    local code=0; wait "$job" || code=$?
    job=""
    return "$code"
}

finish() {
    local code=$? i
    set +e
    trap - EXIT
    trap '' INT TERM HUP PIPE   # going back is not to be stopped, nor to end because nobody reads any more what is said
    if [ -n "$job" ]; then
        kill -TERM -- "-$job"
        for i in {1..50}; do kill -0 -- "-$job" || break; sleep .1; done
        kill -KILL -- "-$job"
    fi 2>/dev/null
    if [ -n "$unsure" ]; then
        # The connection may be what has failed, so it asks again, and does not believe that it is done before it has heard that another one is live.
        for i in 1 2 3 4; do
            if ! now="$(there live "$folder")"; then now="$new"; sleep 1; continue; fi
            [ "$now" = "$new" ] || break
            there swap "$folder" "$new" "$before"
        done
        if [ "$now" != "$new" ]; then echo "${now:-nothing} is live again" >&2
        else echo "IT COULD NOT GO BACK, or nobody can tell: look whether $folder/current leads to releases/$before" >&2; new=""; fi
    fi
    [ -z "$new" ] || there drop "$folder" "$new"
    if [ -n "$built" ]; then
        rm -rf -- "${CALC_CACHE:?}/sites/${built:?}" "${CALC_CACHE:?}/sites/${built:?}-off" "${CALC_CACHE:?}/targets/${built:?}"
    fi
    rm -rf -- "${work:?}"
    exit "$code"
}
trap finish EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP

holds() {  # lines lines: whether all of the second are among the first
    local line
    while read -r line; do [[ $'\n'"$1"$'\n' = *$'\n'"$line"$'\n'* ]] || return 1; done <<<"$2"
}
hashes() { grep -E '^[0-9a-f]{64}  ' <<<"$1" || [ $? = 1 ]; }   # those of its own files, in what is written down of a release
after() { sed -n 's/^after //p' <<<"$1"; }                      # the one that was live before it, in the same
names() { cut -c 67- <<<"$1"; }                                 # the files that hashes are of
lay() {  # release files: copies these of it into the new one
    [ -n "$2" ] || return 0
    local files; mapfile -t files <<<"$2"
    there copy "$folder" "$1" "$new" "${files[@]}"
}

before="$(there live "$folder")" note=""
if [ -n "$before" ]; then
    note="$(there about "$folder" "$before")"
    page="$(there shows "$folder" "$before")"
    [ -n "$first" ] || [[ "$page" = "calculator "* ]] || die "$folder/current leads to $before, and that is no calculator. If it is to go: --first"
    # Before anything is changed: with a wrong word in one of the two it would be somebody else's page that goes.
    code="$(ask "")"; got="$(came)"
    [ "$code" = 200 ] && [ "$got" = "${page##* }" ] || die "$url does not show the page that is live in $folder, so they do not belong together (status $code)"
fi
back_to="$before"   # where --rollback leads from the new one

if [ -n "$back" ]; then
    source="$(after "$note")"
    [ -n "$source" ] || die "no release before ${before:-this one} is known"
    told="$(there about "$folder" "$source")"
    mine="$(hashes "$told")"
    [ -n "$mine" ] || die "$source was not made here, or is not there any more. Name a commit instead"
    lies="$(there sums "$folder/releases/$source")"
    holds "$lies" "$mine" || die "$source is not whole any more"
    name="$(sed -E 's/-[0-9]+$//' <<<"$source")"
else
    commit="$(git rev-parse --verify --quiet "${commit:-main}^{commit}")" || die "there is no commit ${commit:-main}"
    git clone --quiet --no-checkout -- "$CALC_ROOT" "$work/calculator"
    git -C "$work/calculator" checkout --quiet --detach "$commit"
    site="$(bash -c 'source "$0/tools/env.sh"; echo "$CALC_SITE"' "$work/calculator")"
    built="$(basename "$site")"
    if [ -n "$gate" ]; then apart "$work/calculator/tools/gate.sh" || die "the gate is red"; fi
    if [ -n "$off" ]; then apart "$work/calculator/tools/off.sh" >"$work/log" 2>&1 || die "$(cat "$work/log")"; site="$site-off"
    else apart "$work/calculator/tools/build.sh" >"$work/log" 2>&1 || die "$(cat "$work/log")"; fi
    mine="$(sums "$site")"
    name="$(git rev-parse --short "$commit")${off:+-off}"
fi
# A browser that keeps the page asks for sw.js alone to hear of the next build. Where there is none, it stays with the one it has.
{ grep -q '  index\.html$' <<<"$mine" && grep -q '  sw\.js$' <<<"$mine"; } || die "this build has no index.html or no sw.js: whoever keeps the page would never leave the last one"
need="" last="$(hashes "$note")"
if [ "$mine" = "$last" ]; then
    lies="$(there sums "$folder/releases/$before")"
    if holds "$lies" "$mine"; then echo "this is live already, as $before"; exit 0; fi
    echo "this is live already, as $before, but not whole any more: it goes live anew" >&2
    # Whatever lies beside it may still be asked for, and there must be no way back to this one.
    need="$(names "$lies")" back_to="$(after "$note")"
elif [ -n "$before" ]; then need="$(there needed "$folder" "$before")"; fi

name="$(there free "$folder" "$name")"
there make "$folder" "$name" "$back_to" "$mine"
new="$name"
if [ -n "$back" ]; then own="$(names "$mine")"; lay "$source" "$own"
else rsync -r --checksum --chmod=D755,F644 -e "$SSH" "$site/" "${host:+$host:}$folder/releases/$new/"; fi
whole="$(there sums "$folder/releases/$new")"
[ "$whole" = "$mine" ] || die "what lies there now is not as it is here:
$(diff <(echo "$mine") <(echo "$whole") || true)"
if [ -n "$need" ]; then
    lay "$before" "$need"
    whole="$(there sums "$folder/releases/$new")"
    holds "$whole" "$mine" || die "what lies there now is not as it is here"
fi

unsure=1
there swap "$folder" "$before" "$new"
seen "$whole" >&2 || die "so this does not stay live"
unsure="" new=""
echo "live: $name, $(wc -l <<<"$mine") files, and $(($(wc -l <<<"$whole") - $(wc -l <<<"$mine"))) of ${before:-nothing} beside them"
there prune "$folder" "$KEPT" "$back_to" || echo "note: the older releases there are still to be tidied up; the next time does it" >&2
