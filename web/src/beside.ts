/** A file beside this one, with its own code. The page is served from more than one folder, so the way to it begins here. */
export const beside = (name: string): string => new URL(name, import.meta.url).href;
