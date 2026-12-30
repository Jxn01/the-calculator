// What happens when an entry takes the last memory there is.
import assert from "node:assert/strict";
import { test } from "node:test";
import { WORKER, limited, primes, start, works } from "./engine.mjs";

test("where the memory ends there is still a reply", () => {
  // Sixty terms, and each of them gets a factor of nine million digits.
  const long = (times) => `(${primes(60).map((prime) => `${prime}^(10^10)`).join("+")})*(${Array(times).fill("(10^900000+1)").join("*")})`;
  for (const [megabytes, entry] of [
    [300, `-${long(2)} mod (-7^10^10)`],
    [1000, `${long(10)} mod 7^10^10`],
    [1000, `-${long(10)} mod (-7^10^10)`],
    [1200, `-${long(10)} mod (-7^10^10)`],
  ]) {
    const engine = start("en", limited(megabytes * 16));
    assert.equal(engine.ask(entry, 20, WORKER).kind, "much", `${megabytes} MB`);
    works(engine);
  }
});
