// A tick in the hand. An iPhone gives a page none of its own, but a finger that turns a switch feels one. So each key of a page carries a switch over its
// whole face that nobody sees. Android has its vibration. Where neither is there nothing happens.
const touch = (): boolean => matchMedia("(pointer: coarse)").matches;

/** Lays the switch over a button. Its click reaches the button too, with the switch as its target. */
export function ticks(button: HTMLElement): void {
  if (!touch() || !("switch" in HTMLInputElement.prototype)) return;
  const turn = document.createElement("input");
  turn.type = "checkbox"; turn.tabIndex = -1; turn.setAttribute("switch", ""); turn.setAttribute("aria-hidden", "true");
  turn.style.cssText = "position:absolute;inset:0;width:100%;height:100%;margin:0;opacity:0;touch-action:none";
  button.append(turn);
}

/** Called when a finger lands. */
export function tick(): void {
  // Before the page was ever touched to its end a browser refuses, and says so in its console.
  if (touch() && navigator.userActivation?.hasBeenActive) navigator.vibrate?.(8);
}
