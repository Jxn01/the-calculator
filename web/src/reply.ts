// What the engine answers, as described in docs/reply.md.

export type Locale = "en" | "hu";

export type Kind =
  | "number"
  | "true"
  | "false"
  | "no"
  | "none"
  | "open"
  | "cant"
  | "much"
  | "pardon"
  | "offline"
  | "notyet"
  | "unfinished"
  | "over";

export interface Reply {
  kind: Kind;
  entry: string;
  /** Empty when the page itself had to answer, before the engine had read the entry. */
  link: string;
  sign?: "" | "−";
  int?: string;
  frac?: string;
  more?: boolean;
  e?: number;
  exact?: string;
  huge?: { count?: string; first?: string; last: string };
}

/** The decimal mark a reader of each language expects. */
export const MARK: Record<Locale, "." | ","> = { en: ".", hu: "," };
