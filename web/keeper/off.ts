// Put in the place of what keeps the page, this lets go of it: every device that has it gets the page from the network again, as if it had never been kept.
export {};
declare const self: ServiceWorkerGlobalScope;

self.addEventListener("install", (event) => { event.waitUntil(self.skipWaiting()); });

self.addEventListener("activate", (event) => {
  event.waitUntil((async () => {
    // Only the stores of the calculator: others at the same address may have some of their own. This comes first: once let go, the browser ends this as soon as the last page is closed. But where the store is what fails, it must not be waited for.
    const empty = async () => { for (const name of await caches.keys()) if (/^(calculator-)?[0-9a-f]{8}$/.test(name)) await caches.delete(name); };
    await Promise.race([empty().catch(() => undefined), new Promise((late) => { setTimeout(late, 3000); })]);
    await self.registration.unregister();
  })());
});
