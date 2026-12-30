// The address bar follows the entry.

/** Browsers refuse an address that changes many times a second. */
const PAUSE_MS = 400;

export class Address {
  #history: Pick<History, "replaceState">;
  #page: Pick<Location, "pathname" | "hash">;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** The last link written here. If the address says anything else, somebody has opened that. */
  #own = "";

  constructor(history: Pick<History, "replaceState">, page: Pick<Location, "pathname" | "hash">) {
    this.#history = history;
    this.#page = page;
  }

  /**
   * Shows a link once typing pauses. It replaces the last one, so the back button still leaves the page. Another link that has been opened meanwhile stays:
   * the page is told of that one only a moment later. `null`, as long as nobody knows the link, takes away that of an earlier entry, and leaves one that was opened.
   */
  follow(link: string | null): void {
    clearTimeout(this.#timer);
    const page = this.#page, { hash } = page;
    if (link === null && (!hash || hash !== this.#own)) return;
    this.#timer = setTimeout(() => {
      if (page.hash !== hash) return;
      this.#history.replaceState(null, "", link || page.pathname);
      this.#own = page.hash;
    }, PAUSE_MS);
  }
}
