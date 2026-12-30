// A page with nothing but the picture. The part after # says what to show: scene, hour, enough, passes, down, on (x,y: where on the key), lean (x,y), covered,
// stub (0: no paper), lines (of tape), bottom (what the device keeps for itself below), brow (how far the upper edge fades), dpr, camera (0 to 1),
// first (only: the first picture and nothing after it; 1: as a page opens, the first and then the whole one; without it only the whole one).
import { open, type KeyName } from "../src/picture/picture.ts";
import { check } from "./check.ts";
import { scene } from "./scenes.ts";

const asked = new URLSearchParams(location.hash.slice(1));
const number = (name: string, or: number): number => Number(asked.get(name) ?? or);
const state = window as unknown as { look?: unknown; failed?: string; checked?: string; pace?: number };

if (asked.has("check")) check(asked.get("check")!).then((said) => { state.checked = said; }, (error: unknown) => { state.failed = String(error); });
else open(document.getElementById("c") as HTMLCanvasElement, { folder: "surfaces/", enough: number("enough", 1024), passes: number("passes", 0), camera: number("camera", 1), stub: number("stub", 1) > 0, first: asked.get("first") === "only" ? "only" : asked.get("first") === "1" }).then((picture) => {
  if (!picture) { state.failed = "no graphics card"; return; }
  const pair = (name: string): [number, number] => { const [x = 0, y = 0] = (asked.get(name) ?? "0,0").split(",").map(Number); return [x, y]; }, on = pair("on");
  const changes = { hour: number("hour", 10.2), lean: pair("lean"), covered: number("covered", 0), down: new Map([...(asked.get("down") ?? "")].map((k) => [k as KeyName, on] as const)) };
  const fit = (): void => {
    picture.resize(innerWidth, innerHeight, number("dpr", devicePixelRatio), number("bottom", 0), number("brow", 0));
    picture.show(scene(asked.get("scene") ?? "idle", number("lines", picture.places().room + 2), changes));
  };
  fit();
  addEventListener("resize", fit);
  state.look = picture;
  // The pace over a long run, by the clock on the wall: the card's own timer has no say in it.
  const first = { at: 0, samples: 0 };
  const pace = (): void => {
    const now = picture.stats();
    if (now.samples > 200 && !first.at) Object.assign(first, { at: performance.now(), samples: now.samples });
    if (now.still) { if (first.at) state.pace = (performance.now() - first.at) / (now.samples - first.samples); } else requestAnimationFrame(pace);
  };
  pace();
}).catch((error: unknown) => { state.failed = String(error); });
