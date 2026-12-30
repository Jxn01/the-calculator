# The reply

The engine and the page meet in one question and one answer.

```
eval(entry, locale, digits, budget) -> reply
```

| Argument | Meaning |
|---|---|
| `entry` | what was typed, as UTF-8 |
| `locale` | `"en"` or `"hu"`: the decimal mark and the words used in `entry` of the reply |
| `digits` | how many digits after the decimal mark are wanted at most |
| `budget` | work units; one unit is about 0.8 ns of WebAssembly on a desktop computer, and for no kind of work much more than half or twice that |

The reply is JSON:

| Field | Type | Present | Meaning |
|---|---|---|---|
| `kind` | string | always | see below |
| `entry` | string | always | the entry as it was understood, in the locale's notation; the typed text unchanged when it was not understood |
| `link` | string | always | the same in link notation, which is one for all languages: decimal dot, `;` between arguments, and `root(3; 5)`, which a Hungarian `entry` has as `gyök(3; 5)` |
| `sign` | `""` or `"−"` | `number` | U+2212, never a hyphen |
| `int` | string | `number`, not huge | digits before the mark, not grouped |
| `frac` | string | `number`, not huge | digits after the mark, cut and never rounded, at most `digits` of them; may be empty |
| `more` | boolean | `number`, not huge | `true`: more digits exist, show `…`; `false`: this is all of it |
| `e` | whole number | when not 0 | scientific notation: the value is `sign int.frac × 10^e`, and `int` is one digit from 1 to 9. Never more than 2^53 in size, so that every reader of JSON gets it exactly: `1 ÷ 7^10^16` has one, and `1 ÷ 7^10^17` is `much`. How far other numbers are followed stands below, with the numbers of more than a million digits |
| `exact` | string | when the calculator finds one and it differs from the digits | the exact form, such as `1 + √2`, in the locale's notation |
| `huge` | object | a whole number of more than 1,000,000 digits | `last` always: its last 20 digits; `count`, how many digits it has, and `first`, the first 20, as long as `count` itself has no more than 1000 digits. For longer ones they may be missing, as for `9^9^9^9`. All three are strings |

`budget` is a promise: who asks with one gets a reply in about the time it is worth, whatever the entry is: two million units are worth 1.6 ms, twenty thousand million 16 s. Where no answer can come of it, as in `sin(9^9^9)`, which would need all 369,693,100 digits, the reply is `much` at once, and the budget is not used up first.

An exact form is always found for a fraction, and for a sum of fractions times roots of whole numbers and powers of `π` and `e`, whichever way it came about by adding, multiplying and dividing: `√8` is `2 √2`, and `1 ÷ (1 + √2)` is `√2 − 1`. Only where other than square roots are added up below the line there may be none, as for `1 ÷ (1 + ∛2)`. It is also always found for the sine, the cosine, the tangent and their reciprocals of every multiple of `π ÷ 12`, `π ÷ 10` and `π ÷ 8`, and for the way back: `atan(2 − √3)` is `π ÷ 12`. A square is taken out of a root of a whole number up to 5 × 10^11 always, and so is a cube out of a cube root; in a longer one that of a prime above 8192 may stay, because a longer number would have to be taken apart. `exact` is left out when it would have more than four terms, or a whole number in it more than 4096 binary digits, which is about 1233 decimal ones.

A form is written as a person would write it: no root of a whole number or of a sum stands below the line, a term has at most one root of a sum, `√(a + b √c)`, and what roots can say has no function's name, so `tan(π ÷ 8)` is `√2 − 1` and `1 ÷ (1 + √2 + √3)` is `(2 + √2 − √6) ÷ 4`. Where that is not possible there is none. Neither is there one for some products of angles, such as `tan(π ÷ 8) × tan(π ÷ 5)`, whose form in roots is not looked for, nor for a sum with both a root and a function below the line, such as `1 + √2 ÷ sin(π ÷ 7)`. A root of a sum that comes out as it was typed is no news and is left out too, unless something stands below the line: `√(1 − 2 ÷ √5)` is `√(25 − 10 √5) ÷ 5`.

Plain notation is used while the first non-zero digit is within 12 places after the mark, and for every whole number that is written out. Smaller values are scientific.

Next to a round number the digits are certain only when it is known on which side the number lies. For what is made of fractions and roots that can be proven, and so there is a sign and a first digit however small the number is, as far as numbers of that length are followed at all. What two quotients have in common cancels before that, so `1 − 9^9^9 ÷ (9^9^9 + 1)` has a first digit too. A root of a very high degree, such as `0.5^(10^−3000)`, is shown on its side of 1, and where the difference is wanted, its first digit is looked for with two thousand million units and no more: a number of which none is found by then, such as `√(7^10^12 ÷ (7^10^12 + 2)) − 1`, is shown as zeros. Only where the proof would take more than five million digits, as with more than a dozen different roots or with millions of digits under a root, it is not made, and neither is it for more than eight roots, or quotients with roots, inside one another. Two more kinds are left out. A power of a quotient is on its side of 1 however long the numbers in it are, as far as numbers are followed and for exponents of up to ten thousand digits, but what it lacks to 1 may be `much` if that has more than half a million digits below the line: `(10^800000 ÷ (10^800000 + 2))^2` is `0.999…`, and the same `− 1` is `much`. And a root of a very high degree may be too close to 1 where it is a factor of a sum, or stands beside a second one or a fraction of more than ten thousand digits: `(1 + √2) × 3^(10^−3000) > 1 + √2` and `1 + 10^−20000 + 10^−30000 > 2^(10^−300000)` are `cant`.

With functions, `π` or `e` in a number, something tiny in it is followed by the first terms of power series, up to nine of them, however small it is, as far as numbers of that size are followed at all: `sin(10^−5000) − 10^−5000` is `−1.666…e−15001`, and `e^(√2 × 10^−1000000) − 1` has all its digits too. They tell nothing where everything cancels up to their last term, as it always does in a zero that nobody knows to be one. Then a thousand places behind the last one asked for are looked at. If these do not tell either, a number without a function, `π` or `e` in it is `much`, and of any other the round number is shown, with `more: true`, and that is a guess: `1 ÷ 2 − abs(2 × atan(√2) + atan(2 √2) − π + 10^−1300)` is shown as `0.5000…`, though it is `0.4999…`, because nobody here knows that the first three parts are zero together. For zero it means `0.000…` without a sign: the number is smaller than 10^−(digits + 1000), and it is not known whether it is above zero, below or zero itself. Asked for more digits, it may be seen.

What has to be decided inside an entry is another matter: whether a divisor is 0, on which side of 0 something under a root lies, or whether a statement holds. There the series are asked in the same way, and then a thousand places behind the mark are looked at, however many digits are asked for, because no `cant` may turn into an answer by asking for more of them. So `abs(2 × atan(√2) + atan(2 √2) − π + 10^−900) > 0` is `true`, and the same with `10^−1300` is `cant`, with 20 digits and with 5000.

| `kind` | When |
|---|---|
| `number` | there is a value |
| `true`, `false` | the entry is a statement (`2+2=5`) |
| `no` | it has no value (`1÷0`), or a part of it has none |
| `none` | what was asked for is proven not to exist |
| `open` | an open problem |
| `cant` | it cannot be settled by this engine |
| `much` | too long or too much memory, whatever the budget |
| `pardon` | complete, but not mathematics |
| `offline` | needs data that is not here, and there is no connection |
| `notyet` | understood, not built |
| `unfinished` | the start of something valid |
| `over` | the budget ran out: ask again with a larger one |

An entry can be nested 200 levels deep, and what goes deeper is `much` and comes back as it was typed. Of the brackets, functions, roots, powers, signs, products and sums that stand around a number each counts for one level at most, so up to 200 of them are always read. Length is no depth: a sum of a million terms is one level.

An entry has no value if a part of it has none. So `√(−1) + 1÷0` is `no` and not `notyet`, the same goes for `1÷0 + √(−1)`, and `1÷0 = 2` is `no` and not `false`. Some parts decide alone, whatever the other one is: 0 as a divisor or as the index of a root, 0 or 1 as the base of a logarithm, and the logarithm of 0. So `x ÷ 0` and `√(−1) mod 0` are `no`, while `x + 1` and `0 ÷ x` are `notyet`. Where parts fail for other reasons, `notyet` goes before `cant` and `cant` before `much`. The order of the parts does not matter. Only `over` ends everything at once.

A number of more than a million digits before the mark is `huge` if it is a whole one, and `much` if it is not, or if nothing shows that it is one, as in `1 ÷ (1 − 9^9^9 ÷ (9^9^9 + 1))`. What comes out of it can be a number like any other all the same: `atan(9^9^9)` is `1.5707…`, `tanh(9^9^9)` is `0.9999…`, short of 1 like that of every giant, `1 ÷ 9^9^9` is `2.3357… × 10^−369693100`, and `√2 × 9^9^9 ÷ 9^9^9` is `√2`.

A whole number is `huge` however long it is. A power of a fraction is followed as far as its exponent can be said. Everything else, a sum with a giant in it or a power of `e`, `π` or a root, is followed to at least 2 × 10^11 digits before or behind the mark, and may be `much` beyond that unless what comes out can be seen without them. As far as it is followed, a number that is small by itself, and not because something in it cancels, has its first digit: `1 ÷ π^(10^9)` is `2.0223… × 10^−497149873`, and not `0.000…`. So `1 ÷ exp(10^11)` is a number and `1 ÷ exp(10^13)` is `much`, while `exp(10^13) > 5` is `true`.

The page groups digits and draws the decimal mark. It never computes with them.

## Conventions

- **Percentages.** After `+` or `−` a percentage is one of the whole sum before it within the same brackets: `100 + 10%` is `110`, `100 + 50 + 10%` is `165`, `100 + (50 + 10%)` is `155`, and `10% + 5%` is `0.105`. A sign directly before it belongs to it, so `100 + −10%` is `90` and `100 − −10%` is `110`. Alone in brackets it is a number of its own: `100 + (10%)` is `100.1`, and `100 + (−10%)` and `100 + −(10%)` are `99.9`. There `entry` keeps the brackets, because they make a difference. A factor is a number of its own without brackets, too: `100 + 10% × 2` is `100.2`, and the brackets in `100 + (10%) × 2` go.
- **Remainders.** `a mod b` has the sign of `b`: `−7 mod 3` is `2`, and `7 mod (−3)` is `−2`. Neither has to be a whole number: `7.5 mod 2` is `1.5`, and `7 mod π` is `7 − 2 π`.
- **Powers.** A tower of `^` goes from the right, `2^3^2` is `2^9`, but raised digits come first: `2³^2` is `(2^3)^2`. A power binds tighter than the sign before it: `−2^2` is `−4`. `0^0` is `1`.
- **Roots of negative numbers.** An odd root is the real one: `∛(−8)` is `−2`. The same goes for a fraction as the exponent, which is reduced first: `(−8)^(1 ÷ 3)` and `(−8)^(2 ÷ 6)` are `−2`, and `(−32)^0.4` is `4`. `root(n; x)` is `x^(1 ÷ n)`, so `root(2.5; −32)` is `4` as well, and `root(−2; 0)` is `no`, as `1 ÷ √0` is. An even root of a negative number is `notyet`: `√(−1)`, and `root(2 ÷ 3; −8)`, which is `(−8)^(3 ÷ 2)`.
- **Factorials.** That of a negative whole number is `no`, as in `(−1)!`, and that of a number between two whole ones is `notyet`, as in `0.5!`. A row of `!` is one sign, the double factorial and so on, and is `notyet`: `5!!` is not `(5!)!`.
- **Logarithms.** `log` alone has base 10. A negative base is `notyet`, as in `log(−2; 8)`, but `log(−2; 0)` is `no`, because the logarithm of 0 decides alone.
- **Angles** are in radians: `sin(180)` is `−0.8011…`, and `sin(180°)` is `0`.
- **Where a function has no real value,** the reply is `notyet`: `asin(1.5)`, `acosh(0.5)`, `atanh(2)`. Where it has none at all, it is `no`: `tan(π ÷ 2)`, `atanh(1)`.
- **A decimal mark without digits after it** says nothing behind a whole number written in digits alone: `5. + 3` is `8`, and `5.` is `5`. In Hungarian `5,` is `5` too. In English that is `unfinished`, as it may become `5,000`.
- **Invisible signs,** as copied from a web page: U+2062, times, leaves two factors side by side but does not make one number of them, so between `6` and `3` it gives `18`, and after `sin`, between `2` and `π`, `sin 2π`, which is `0`, and not `sin 2 × π`. U+2061, between a function and its argument, a tab and a line break part digits, so that `1` and `2` with one of these in between are `pardon` and not `12`, and are a space elsewhere. But with U+2061 in it `2e-3` is `pardon`: it looks like `0.002` and may be 2 × e − 3. U+200B, a space without width, changes nothing at either end of the entry and next to a space, a `+`, `−`, `×`, `÷` or `^`, a comparison, a bracket or a `|`. Anywhere else the entry is `pardon`: with one between `log10` and `5` it looks like `log105`. U+2063, a separator, U+2064, the plus between a whole number and a fraction, and U+202E, after which `12` is drawn as `21`, are `pardon`.
- **Letters** have no value yet: `x + 1` is `notyet`, and so is `x − x`.

## Examples

```json
{"kind":"number","entry":"0.1 + 0.2","link":"0.1 + 0.2","sign":"","int":"0","frac":"3","more":false}
{"kind":"number","entry":"1 ÷ 3","link":"1 ÷ 3","sign":"","int":"0","frac":"33333","more":true,"exact":"1/3"}
{"kind":"number","entry":"−2^(−40)","link":"−2^(−40)","sign":"−","int":"9","frac":"09494","more":true,"e":-13,"exact":"−1/1099511627776"}
{"kind":"number","entry":"9^9^9","link":"9^9^9","sign":"","huge":{"count":"369693100","first":"42812477317574704803","last":"99359681422627177289"}}
{"kind":"no","entry":"1 ÷ 0","link":"1 ÷ 0"}
```
