// The two alphabets of the calculator: dots for the entry and the tape, seven segments for the answer.

/*!
Most letters of the dots are those of glcdfont.c in the Adafruit GFX Library, https://github.com/adafruit/Adafruit-GFX-Library

Software License Agreement (BSD License)

Copyright (c) 2012 Adafruit Industries.  All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

- Redistributions of source code must retain the above copyright notice,
  this list of conditions and the following disclaimer.
- Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
*/

/** Five columns a letter, the lowest bit on top; the eighth row is for tails. */
export const DOTS: Record<string, readonly number[]> = {
  "0": [62, 81, 73, 69, 62], "1": [0, 66, 127, 64, 0], "2": [114, 73, 73, 73, 70], "3": [33, 65, 73, 77, 51], "4": [24, 20, 18, 127, 16], "5": [39, 69, 69, 69, 57],
  "6": [60, 74, 73, 73, 49], "7": [65, 33, 17, 9, 7], "8": [54, 73, 73, 73, 54], "9": [70, 73, 73, 41, 30], "+": [8, 8, 62, 8, 8], "−": [8, 8, 8, 8, 8],
  "×": [34, 20, 8, 20, 34], "÷": [8, 8, 42, 8, 8], "=": [20, 20, 20, 20, 20], "(": [0, 28, 34, 65, 0], ")": [0, 65, 34, 28, 0], "[": [0, 127, 65, 65, 0], "]": [0, 65, 65, 127, 0],
  "{": [8, 54, 65, 65, 0], "}": [0, 65, 65, 54, 8], ".": [0, 96, 96, 0, 0], ",": [0, 128, 112, 48, 0], ";": [0, 128, 118, 54, 0], ":": [0, 54, 54, 0, 0], "^": [4, 2, 1, 2, 4],
  "√": [16, 32, 64, 63, 1], "∛": [81, 149, 74, 48, 15], "∜": [39, 68, 143, 112, 15], "*": [20, 8, 62, 8, 20], "π": [4, 124, 4, 124, 4], "!": [0, 0, 79, 0, 0], "%": [35, 19, 8, 100, 98], "/": [32, 16, 8, 4, 2], "°": [0, 6, 9, 9, 6], "|": [0, 0, 127, 0, 0],
  "<": [8, 20, 34, 65, 0], ">": [0, 65, 34, 20, 8], "?": [2, 1, 89, 9, 6], "'": [0, 8, 7, 3, 0], "_": [64, 64, 64, 64, 64], "…": [64, 0, 64, 0, 64], "∫": [32, 64, 62, 1, 2], "≠": [20, 52, 28, 22, 20], "≤": [80, 88, 84, 82, 64], "≥": [66, 84, 88, 80, 64],
  a: [32, 84, 84, 120, 64], b: [127, 40, 68, 68, 56], c: [56, 68, 68, 68, 32], d: [56, 68, 68, 40, 127], e: [56, 84, 84, 84, 24], f: [0, 8, 126, 9, 2],
  g: [24, 164, 164, 156, 120], h: [127, 8, 4, 4, 120], i: [0, 68, 125, 64, 0], j: [32, 64, 64, 61, 0], k: [127, 16, 40, 68, 0], l: [0, 65, 127, 64, 0], m: [124, 4, 120, 4, 120],
  n: [124, 8, 4, 4, 120], o: [56, 68, 68, 68, 56], p: [252, 24, 36, 36, 24], q: [24, 36, 36, 24, 252], r: [124, 8, 4, 4, 8], s: [72, 84, 84, 84, 36], t: [4, 4, 63, 68, 36],
  u: [60, 64, 64, 32, 124], v: [28, 32, 64, 32, 28], w: [60, 64, 48, 64, 60], x: [68, 40, 16, 40, 68], y: [76, 144, 144, 144, 124], z: [68, 100, 84, 76, 68],
  é: [56, 84, 86, 85, 24], á: [32, 84, 86, 121, 64], í: [0, 68, 126, 65, 0], ó: [56, 68, 70, 69, 56], ö: [56, 69, 68, 69, 56], ő: [56, 70, 69, 70, 57], ú: [60, 64, 66, 33, 124],
  ü: [60, 65, 64, 33, 124], ű: [60, 66, 65, 34, 125], " ": [0, 0, 0, 0, 0],
};

/** The small signs: three columns of five dots, that stand at the top of a letter or hang below its line. */
const SMALL = [[14, 17, 14], [18, 31, 16], [25, 21, 18], [17, 21, 10], [7, 4, 31], [23, 21, 9], [30, 21, 29], [1, 29, 3], [31, 21, 31], [23, 21, 15], [4, 4, 4]];
SMALL.forEach((columns, i) => {
  DOTS["⁰¹²³⁴⁵⁶⁷⁸⁹⁻"[i]!] = [0, ...columns, 0];
  if (i < 10) DOTS["₀₁₂₃₄₅₆₇₈₉"[i]!] = [0, ...columns.map((bits) => bits << 3), 0];
});

export const STEP = 6;
export const ROWS = 8;

/** Sets a text into a sheet of dots, one byte a dot, so that it ends at the right edge. What does not fit is cut on the left. */
export function print(text: string, sheet: Uint8Array, width: number, row: number): void {
  const letters = [...text];
  for (let i = 0; i < letters.length; i++) {
    const letter = letters[letters.length - 1 - i]!;
    const columns = DOTS[letter] ?? DOTS[letter.toLowerCase()] ?? DOTS["?"]!;
    const left = width + 1 - (i + 1) * STEP;
    if (left < 0) return;
    columns.forEach((bits, x) => {
      for (let y = 0; y < ROWS; y++) if ((bits >> y) & 1) sheet[(row * ROWS + y) * width + left + x] = 255;
    });
  }
}

/** What part of the blow each dot gets that a sign is printed with: the pieces of a sign are struck alike, so a point alone gets all of it, and one of many next to nothing. */
export function blows(sheet: Uint8Array, width: number): Uint8Array {
  const out = new Uint8Array(sheet.length), seen = new Uint8Array(sheet.length);
  sheet.forEach((on, first) => {
    if (!on || seen[first]) return;
    const piece = [first], line = Math.floor(first / width / ROWS);
    seen[first] = 1;
    for (const at of piece) for (const down of [-width, 0, width]) for (const next of [at + down - 1, at + down, at + down + 1]) {
      if (sheet[next] && !seen[next] && Math.floor(next / width / ROWS) === line) { seen[next] = 1; piece.push(next); }
    }
    if (piece.length <= FEW) for (const at of piece) out[at] = 255 / piece.length;
  });
  return out;
}
/** All operations and marks have no more dots than that, and of the digits only the 1, which nothing but its flag tells from an l. */
export const FEW = 10;

/** Which segments a sign lights: a on top, then clockwise to f, and g in the middle. */
const LIT: Record<string, string> = {
  "0": "abcdef", "1": "bc", "2": "abged", "3": "abgcd", "4": "fgbc", "5": "afgcd", "6": "afgedc", "7": "abc", "8": "abcdefg", "9": "abcdfg", "−": "g", n: "ceg", o: "cdeg", " ": "",
};
export const POINT = 128;
/** An arrow in a cell of its own: more digits to the right after the last one, or to the left before the first one. */
export const RIGHT = 256, LEFT = 512;

/** The cells of an answer, or null when it needs letters that seven segments cannot form. Longer answers keep their first digits. */
export function segments(answer: string, cells: number): { cells: number[]; more: boolean } | null {
  const signs = [...answer.replace(/…$/, "")], out: number[] = [];
  for (const [i, sign] of signs.entries()) {
    if (sign === "◂" && i === 0) { out.push(LEFT); continue; }
    if (sign === "▸" && i === signs.length - 1) { out.push(RIGHT); continue; }
    if ((sign === "." || sign === ",") && out.length) { out[out.length - 1]! |= POINT; continue; }
    const lit = LIT[sign];
    if (lit === undefined) return null;
    out.push([...lit].reduce((bits, s) => bits | (1 << (s.charCodeAt(0) - 97)), 0));
  }
  const more = out.length > cells;
  out.length = Math.min(out.length, cells);
  while (out.length < cells) out.unshift(0);
  return { cells: out, more };
}
