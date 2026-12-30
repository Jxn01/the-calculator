# The Calculator

A calculator. It adds, subtracts, multiplies and divides: <https://calc.jxn.hu>

## Build

Made and tried on Linux. The build needs [rustup](https://rustup.rs), Node 22.18 or newer, `esbuild`, `tsc` and `wasm-opt` (binaryen; with version 130 the engine is
16 bytes under its limit, another one may be over).

The gate needs besides: Chrome (`CHROME=` says where, if it is not `/opt/google/chrome/chrome`), ImageMagick, `rsync`, `curl`, PARI/GP, and Python 3 with `mpmath` and
`gmpy2`, because every answer is held against two other programs.

```bash
tools/build.sh    # the site, into a folder of this checkout in ~/.cache/the-calculator/sites
tools/gate.sh     # everything that must hold before a change is kept
tools/off.sh      # the site with a switch in it that lets go of the page, see below
```

Build output stays outside the source tree. Set `CALC_CACHE` to put it elsewhere.

The name of a built file says what is in it, and once opened the page is kept on the device, so it works without a network.

## Putting it live

```bash
tools/deploy.sh [COMMIT]      # a fresh clone of it, through the gate; main, when none is named
tools/deploy.sh --rollback    # the release that was live before
```

It needs `git`, `rsync` and `curl`; for another computer `ssh`, and `rsync` there too. Where to stands in the environment or in `.env.deploy`, which git
ignores: `DEPLOY_HOST` (none for a folder of this computer), `DEPLOY_FOLDER` and `DEPLOY_URL`. The releases go to `releases` in that folder, and `current`
leads to the live one. What serves it has to say `Cache-Control: immutable` for files that have a hash in their name or lie in `stills/HASH/`, and for
nothing else, a 404 least of all. A content policy it can live with stands in `tools/chrome.mjs`. The program looks at every file at the public address afterwards, and goes back by itself if one is not as it should be.
Before that it leaves a folder alone that the address does not show, or in which something is live that is no calculator; `--first` is for the last.

Only whole builds go live, and nothing is changed there by hand: a browser that keeps the page would not take it. The files of the last build stay beside
the next one, because pages that are still open may ask for them. A broken page is mended by the next build. Only when what keeps the page (`sw.js`) is
itself what is broken, `tools/deploy.sh --off` is the way out: at the second opening every device has the page from the network and nothing kept. It may
stay as long as it is needed, and the next usual build is kept again.

## Map

| Path | What |
|---|---|
| `crates/limbs` | products and quotients of long whole numbers, where the time goes |
| `crates/num` | exact numbers |
| `crates/lang` | reading and writing mathematics |
| `crates/calc` | evaluation, and the reply |
| `crates/wasm` | the layer the page calls |
| `crates/cli` | the same engine on a command line |
| `web` | the page |
| `web/look` | the picture by itself, with checks that need a graphics card and are not in the gate: `node web/look/shoot.mjs` |
| `web/surfaces`, `web/sound` | baked pictures of desk and case, and recordings. `SOURCES.txt` in each says what they are made of |
| `tools/surfaces` | bakes them, with every scratch |
| `tools/oracle.py` | makes entries by chance and lets two other programs judge the answers |
| `docs/reply.md` | the one format engine and page share |

The shipped code uses no third-party libraries. Most of the dot letters are those of the Adafruit GFX Library, whose licence stands in `web/src/picture/letters.ts`.
