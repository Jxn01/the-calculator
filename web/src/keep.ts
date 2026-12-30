/** Has this page kept on the device, so that it opens without a network. A browser that cannot do that, or will not, loses nothing by it. */
export async function keep(): Promise<void> {
  const { serviceWorker } = navigator;
  if (!serviceWorker) return;
  await serviceWorker.register("sw.js");
  (await serviceWorker.ready).active!.postMessage(performance.getEntriesByType("resource").map(({ name }) => name));
}
