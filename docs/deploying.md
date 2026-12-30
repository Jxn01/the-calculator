# Putting it live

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
