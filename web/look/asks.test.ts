import assert from "node:assert/strict";
import { test } from "node:test";
import { known, shot } from "./asks.ts";
import { scene } from "./scenes.ts";

/** What stops it. */
const stop = (body: () => unknown): string => { try { body(); } catch (error) { return (error as Error).message; } return "nothing"; };

test("a photograph is asked for by names that are known", () => {
  assert.deepEqual(shot("a=product,uhd,hour=18.4,lean=.5/-1"), { name: "a", scene: "product", size: "uhd", settings: "hour=18.4&lean=.5,-1" });
  assert.equal(shot("b=idle").size, "wide");
  assert.equal(shot("b=idle,hd,first=only").settings, "first=only", "what the page understands may be asked for");
  for (const [text, says] of [["e=evening,uhd", /no scene "evening"; there is idle, product/], ["e=product,big", /no size "big"; there is tiny, phone/], ["e=product,hd,time=18", /no setting "time"; there is hour/], ["e=product,hd,hour", /not setting=value/], ["product,hd", /not NAME=/], ["e=toString,hd", /no scene/]] as const) assert.ok(says.test(stop(() => shot(text))), text);
  assert.equal(stop(() => known("size", "", ["a"])), 'there is no size ""; there is a');
  assert.equal(stop(() => scene("evening", 3)), 'there is no scene "evening"');
});
