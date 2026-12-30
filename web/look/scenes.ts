// The scenes that are photographed.
import type { Scene } from "../src/picture/picture.ts";

const DIGITS =
  "262537412640768743.99999999999925007259719818568887935385633733699086270753741037821064791011860731295118134618606450419308388794975386404490572871447719681485232243203911647829148864228272013117831706501045222687801444841770346969463355707681723887681000923706539519386506362757657888558223948114276912100830886651107284710623465811298183012459132836100064982665923651726178";

/** The tape of an endless answer: what was entered, then its digits, 25 a line. */
export function tape(entry: string, lines: number): string[] {
  return [entry, ...Array.from({ length: Math.max(0, lines - 1) }, (_, i) => DIGITS.slice(i * 25, i * 25 + 25))].filter(Boolean).slice(0, lines);
}

const rest: Scene = { entry: "", answer: "0", dim: false, mark: ".", down: new Map(), tape: [], covered: 0, hour: 10.2, lean: [0, 0] };

export const SCENES: Record<string, Partial<Scene> & { printing?: boolean }> = {
  idle: {},
  product: { entry: "128×7", answer: "896" },
  sums: { entry: "48×1.27", answer: "60.96", tape: ["12.5+7.25", "19.75", "", "19.75×4", "79", "", "48×1.27", "60.96", ""] },
  endless: { entry: "e^(π√163)", answer: DIGITS, printing: true },
  no: { entry: "1÷0", answer: "no." },
  words: { entry: "∫ e^(x²)", answer: "there isn't one." },
  dim: { entry: "128×", answer: "128", dim: true },
  caret: { entry: "12×(3+4)−5", answer: "79", caret: [5, 5] },
  drawn: { entry: "∛2×∜3+x⁻¹⁰", answer: "◂262154439▸", caret: [3, 6] },
  small: { entry: "a₀₁₂₃₄₅₆₇₈₉*2⁰¹⁴⁵⁶⁷⁸⁹", answer: "9332621544▸" },
};

/** A scene by name, with as much tape as the window has room for. */
export function scene(name: string, room: number, changes: Partial<Scene> = {}): Scene {
  if (!Object.hasOwn(SCENES, name)) throw new Error(`there is no scene "${name}"`);
  const { printing, ...given } = SCENES[name]!;
  const now = { ...rest, ...given, ...changes };
  return printing ? { ...now, tape: [...tape(now.entry, room - 1), ""].slice(0, room) } : now;
}
