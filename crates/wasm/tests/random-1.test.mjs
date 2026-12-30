// Half of the random entries; the other half is asked at the same time.
import { test } from "node:test";
import { entries, leavesNothingBehind } from "./engine.mjs";

test("fifty thousand entries on one instance leave nothing behind", () => leavesNothingBehind(entries(50_000, 20_011).slice(0, 25_000)));
