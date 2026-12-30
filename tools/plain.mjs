// Finishes the page in a folder: node tools/plain.mjs FOLDER draws the legends on the keys and puts every key where the picture shows it.
import { readFileSync, writeFileSync } from "node:fs";
import { drawn, lean, seats } from "../web/src/plain.ts";

const [, , folder] = process.argv, page = `${folder}/index.html`, style = `${folder}/style.css`;
writeFileSync(page, drawn(readFileSync(page, "utf8")));
writeFileSync(style, lean(readFileSync(style, "utf8") + seats()));
