// What the page fetches once the calculator answers: it does without, but nobody would want to.
export { Cover } from "./cover.ts";
export { Tape } from "./roll.ts";
export { Speaker, spoken } from "./spoken.ts";

// The name under the icon on a home screen: a phone from Apple asks the page for it when somebody puts it there. The others find it in the manifest.
document.head.append(Object.assign(document.createElement("meta"), { name: "apple-mobile-web-app-title", content: document.title }));
