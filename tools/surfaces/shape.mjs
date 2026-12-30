// Tells the bakers how the calculator is built, in millimetres:  node tools/surfaces/shape.mjs FILE
import { writeFileSync } from "node:fs";
import { DEPTH, DISPLAY, KEYS, LCD, MM, SHEET, SLOT, SOLAR, cellsOf, keyRect } from "../../web/src/picture/layout.ts";
import { KEY_TOP } from "../../web/src/picture/measures.ts";
import { OUT, SHAPES } from "../../web/src/picture/shapes.ts";

/** The middle of a part and half its size. */
const box = ({ x, y, width, height }) => [(x + width / 2 - SHEET.width / 2) * MM, (SHEET.height / 2 - y - height / 2) * MM, width / 2 * MM, height / 2 * MM];
const used = /USED\[20\]=float\[\]\(([^)]*)\)/.exec(SHAPES)[1].split(",").map(Number);
const keys = KEYS.map((name) => { const { column, row } = cellsOf(name); return { name, box: box(keyRect(name)), used: used[row * 5 + column] }; });
writeFileSync(process.argv[2], JSON.stringify({ body: [SHEET.width / 2 * MM, SHEET.height / 2 * MM], corner: DEPTH.corner, out: OUT, lid: (SHEET.height / 2 - 28.5) * MM, gap: DEPTH.gap, keyCorner: DEPTH.keyCorner, display: box(DISPLAY), lcd: box(LCD), solar: box(SOLAR), slot: box(SLOT), top: KEY_TOP, keys }));
