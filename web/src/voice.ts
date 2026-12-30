// The few words the calculator says.
import type { Kind, Locale, Reply } from "./reply.ts";

const WORDS: Record<Kind, Record<Locale, string> | null> = {
  // A number speaks for itself, and an entry still being typed or worked on is not commented.
  number: null,
  unfinished: null,
  over: null,
  true: { en: "true.", hu: "igaz." },
  false: { en: "false.", hu: "hamis." },
  no: { en: "no.", hu: "nem." },
  none: { en: "there isn't one.", hu: "ilyen nincs." },
  open: { en: "nobody knows.", hu: "senki sem tudja." },
  cant: { en: "can't tell.", hu: "nem tudom." },
  much: { en: "too much.", hu: "ez sok." },
  pardon: { en: "pardon?", hu: "tessék?" },
  offline: { en: "not offline.", hu: "net nélkül nem." },
  notyet: { en: "not yet.", hu: "még nem." },
};

/** The words for a reply, or nothing. */
export function say(kind: Kind, locale: Locale): string | null {
  return WORDS[kind]?.[locale] ?? null;
}

/** What stands on the display. */
export interface Shown {
  reply: Reply | null;
  dimmed: boolean;
}

/** While there is nothing to say yet, the last answer stays, dimmed. A blank entry has no answer. */
export function show(last: Shown, reply: Reply): Shown {
  if (!reply.entry.trim()) return { reply: null, dimmed: false };
  const same = last.reply?.kind === "number" && last.reply.entry === reply.entry;
  const missed = reply.kind === "over" || reply.kind === "much" || reply.kind === "offline";
  // A number stays true when more of its digits are late or cannot be had.
  if (same && missed) return { reply: last.reply, dimmed: false };
  if (reply.kind === "over" || reply.kind === "unfinished") return { reply: last.reply, dimmed: true };
  return { reply, dimmed: false };
}
