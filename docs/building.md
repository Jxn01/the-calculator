# Building it

Made and tried on Linux. The build needs [rustup](https://rustup.rs), Node 22.18 or newer, `esbuild`, `tsc` and `wasm-opt` (binaryen; with version 130 the engine is
16 bytes under its limit, another one may be over).

The gate needs besides: Chrome (`CHROME=` says where, if it is not `/opt/google/chrome/chrome`), ImageMagick, `rsync`, `curl`, PARI/GP, and Python 3 with `mpmath` and
`gmpy2`, because every answer is held against two other programs.

```bash
tools/build.sh    # the site, into a folder of this checkout in ~/.cache/the-calculator/sites
tools/gate.sh     # everything that must hold before a change is kept
tools/off.sh      # the site with a switch in it that lets go of the page, see deploying.md
```

Build output stays outside the source tree. Set `CALC_CACHE` to put it elsewhere.

The name of a built file says what is in it, and once opened the page is kept on the device, so it works without a network.

The pictures of the README are made by the picture itself. `node web/look/shoot.mjs` takes single ones and `node web/look/record.mjs` films it frame by frame, each at
its exact moment, however long the frame takes. Both need a graphics card.
