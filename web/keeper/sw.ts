// Keeps the whole page on the device, so that it opens without a network. No two builds are ever mixed: the name of a file says what is in it, each build has a store of
// its own, and a new one is used from the first page that opens when all of it is here. Whatever goes wrong here, the page still comes from the network.
export {};
declare const self: ServiceWorkerGlobalScope;

/** The build fills these in: its name, its files with the page's own code first, those that every build has by the same name with the hash that a name would have, and the way to its photographs, if it has any. */
declare const BUILD: string, FILES: readonly string[], FIXED: Readonly<Record<string, string>>, STILLS: string;

const { caches, clients } = self;

/** The stores of the calculator. Others at the same address may have some of their own. */
const ours = async (): Promise<string[]> => (await caches.keys()).filter((name) => /^(calculator-)?[0-9a-f]{8}$/.test(name));

/** Puts a file into the store of this build, if it is not there, and only as it left the compiler. Gives whether it is there. */
async function keep(name: string, hash?: string): Promise<boolean> {
  const store = await caches.open(BUILD), get = (cache: RequestCache) => () => fetch(name, { cache });
  if (await store.match(name)) return true;
  // An older build may have the same file, and the browser what the page has just fetched. Either may be another one by the same name, or damaged.
  for (const from of [() => caches.match(name), get("force-cache"), get("reload")]) {
    const file = await from().catch(() => undefined);
    // The photographs have one hash together, which says nothing of a single one.
    if (file?.ok && (!hash || new DataView(await crypto.subtle.digest("SHA-256", await file.clone().arrayBuffer())).getUint32(0) === parseInt(hash, 16))) {
      await store.put(name, file);
      return true;
    }
  }
  return false;
}

const whole = async (): Promise<boolean> =>
  !(await Promise.all([...FILES.map((name) => keep(name, name.split(".")[1])), ...Object.entries(FIXED).map((file) => keep(...file))])).includes(false);

/** Of the photographs only those are kept that this browser has asked for, from this build or from one before. */
const photographs = (asked: readonly string[]): Promise<unknown> =>
  Promise.all(asked.filter((url) => STILLS && url.includes("/stills/")).map((url) => keep(STILLS + url.split("/").pop())));

self.addEventListener("install", (event) => {
  event.waitUntil((async () => {
    if (!await whole()) throw new Error("a file is missing");
    for (const name of await ours()) await photographs((await (await caches.open(name)).keys()).map(({ url }) => url));
    await self.skipWaiting();
  })());
});

// The first page that was ever opened needs no second visit to be kept.
self.addEventListener("activate", (event) => { event.waitUntil(clients.claim()); });

self.addEventListener("fetch", (event) => {
  const { request } = event;
  // A page of an older build that is still open finds its files in the store of that one.
  const here = (async () => await caches.match(request, { cacheName: BUILD, ignoreSearch: true }) ?? await caches.match(request) ?? Promise.reject())();
  /** What the stores have. It fails when they have nothing, when they refuse, and when they take longer than this. */
  const kept = (ms: number) => Promise.race([here, new Promise<never>((_, late) => { setTimeout(late, ms); })]);
  event.respondWith(kept(1000).catch(() => {
    const sent = fetch(request), came = sent.then((file) => {
      if (!file.ok) throw file;
      if (STILLS && request.url.includes(STILLS)) {
        const copy = file.clone();
        event.waitUntil(caches.open(BUILD).then((store) => store.put(request, copy)));
      }
      return file;
    });
    // Either may never answer: a store that only takes its time is as good as the network then. When neither has the file, it is as if nothing were kept.
    return Promise.any([kept(9000), came]).catch(() => sent);
  }));
});

// A page that stands tells what it has asked for. When it is of this build, what the browser has lost of it is fetched again, and when it is the only one, nobody needs the older ones any more.
self.addEventListener("message", (event) => {
  const asked = event.data as string[];
  if (!asked.some((url) => url.endsWith(FILES[0]!))) return;
  event.waitUntil((async () => {
    await whole();
    await photographs(asked);
    const stores = await ours();
    if ((await clients.matchAll()).length < 2) await Promise.all(stores.slice(0, stores.indexOf(BUILD)).map((name) => caches.delete(name)));
  })());
});
