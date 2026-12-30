<p>
<a href="https://calc.jxn.hu">
<picture>
<source media="(prefers-color-scheme: dark)" srcset="docs/pictures/night.webp">
<img src="docs/pictures/day.webp" alt="A worn pocket calculator on a wooden school desk, with a printed strip of paper coming out at its top">
</picture>
</a>
</p>

# The Calculator

It adds, subtracts, multiplies and divides.

**[calc.jxn.hu](https://calc.jxn.hu)**

[![gate](https://github.com/Jxn01/the-calculator/actions/workflows/gate.yml/badge.svg)](https://github.com/Jxn01/the-calculator/actions/workflows/gate.yml)
[![licence: MIT](https://img.shields.io/badge/licence-MIT-6b6b6b)](LICENSE)

<img align="right" width="320" src="docs/pictures/keys.webp" alt="The same calculator while 7×8, 0.1+0.2 and 9^9^9 are typed on it. The keys go down, and each sum is printed on the paper">

The answer is there before `=` is pressed. `=` prints it.

A key that is held does something else:

| 7 <sub>sin</sub> | 8 <sub>cos</sub> | 9 <sub>tan</sub> | ÷ <sub>√</sub> | C |
|:-:|:-:|:-:|:-:|:-:|
| **4** <sub>e</sub> | **5** <sub>\|</sub> | **6** <sub>ln</sub> | **×** <sub>^</sub> | **−** <sub>mod</sub> |
| **1** <sub>!</sub> | **2** <sub>²</sub> | **3** <sub>π</sub> | **+** <sub>%</sub> | **=** |
| **0** <sub>°</sub> | | **.** <sub>( )</sub> | | |

A keyboard works as well, and `sqrt`, `pi` and `**` are understood.

A tap on the answer turns it into its exact form, if it has one. Digits that do not fit on the display can be drawn along with a finger.

Once it has been opened it works without a network. It says little.

<br clear="right">

## Some sums

Each of them opens in the calculator.

| Entry | Display | |
|---|---|---|
| [`0.1+0.2`](https://calc.jxn.hu/#0.1%2B0.2) | `0.3` | not 0.30000000000000004 |
| [`√(3+2√2)`](https://calc.jxn.hu/#%E2%88%9A%283%2B2%E2%88%9A2%29) | `2.4142135623…` | tapped: `1 + √2` |
| [`sin(π/12)`](https://calc.jxn.hu/#sin%28%CF%80%2F12%29) | `0.2588190451…` | tapped: `(√6 − √2) ÷ 4` |
| [`4atan(1/5)-atan(1/239)=π/4`](https://calc.jxn.hu/#4atan%281%2F5%29-atan%281%2F239%29%3D%CF%80%2F4) | `true.` | how π was worked out by hand, in 1706 |
| [`e^(π√163)=262537412640768744`](https://calc.jxn.hu/#e%5E%28%CF%80%E2%88%9A163%29%3D262537412640768744) | `false.` | it is 262537412640768743.99999999999925… |
| [`sin(10^22)`](https://calc.jxn.hu/#sin%2810%5E22%29) | `−0.852200849…` | many calculators have failed on it |
| [`300000!=300000*299999!`](https://calc.jxn.hu/#300000%21%3D300000%2A299999%21) | `true.` | |
| [`2^82589933-1`](https://calc.jxn.hu/#2%5E82589933-1) | `1.4889444…⁠×10^24862047` | a prime with 24,862,048 digits |
| [`9^9^9`](https://calc.jxn.hu/#9%5E9%5E9) | `4.281247…⁠×10^369693099` | 369,693,100 digits, and it ends in 89 |
| [`9^9^9^9`](https://calc.jxn.hu/#9%5E9%5E9%5E9) | `…⁠40828233401045865289` | the last digits. Their number has 369,693,100 digits itself |
| [`1/0`](https://calc.jxn.hu/#1%2F0) | `no.` | |

## It keeps the number

An ordinary calculator keeps ten to sixteen digits of a number and rounds off the rest. In this one `√2` stays the square root of two, and digits are
worked out when somebody asks for them, as many as are asked for. They are cut and never rounded.

That leaves one hard question: whether two numbers are the same, or only agree for a long time. More digits never settle it. For everything made of whole numbers,
`+ − × ÷` and roots there is a distance below which a number cannot come to zero without being zero
([Burnikel, Funke, Mehlhorn, Schirra and Schmitt, 2001](crates/num/src/bound.rs)), and the engine works it out for each case and goes that far, unless that is too far.
For other numbers it looks for a proof by other means. `true.` means that it has one. When it has none, it says `can't tell.`

One guess is left, and [written down](docs/reply.md): a number with a function, π or e in it that agrees with a round one for a thousand places more than were asked for,
where no proof is found either, is shown as the round one with `…` behind it.

Nobody writes out `9^9^9` to answer a question about it. [Such numbers](crates/calc/src/huge.rs) stay powers of powers. The last digits come from the remainders, the first
ones and their count from bounds that close in on the logarithm.

**How this is checked.** A [referee](tools/oracle.py) makes up entries and puts them to the calculator, to [PARI/GP](https://pari.math.u-bordeaux.fr) and to
[mpmath](https://mpmath.org), and compares every digit. In the last long run, a million entries, there was no wrong digit, no wrong sign and no wrong verdict. In 124 cases
the calculator gave up where an answer was possible, and five took it longer than half a minute. The referee is on trial too: it is handed replies that were made wrong on purpose, and has to find each of them.

## It is not a photograph

![A day on the desk: sun and the shade of leaves move over it from the left to the right, and in the evening a lamp is lit](docs/pictures/a-day.webp)

The desk, the case, the keys and the paper are computed while you look, one ray of light at a time, each followed from surface to surface. The light is that of the
hour where you are: the sun comes through a window behind a tree, moves on, and in the evening a lamp is lit.

On the page one looks at it from above. These are the same picture from closer by.

<p>
<img width="49%" src="docs/pictures/keys-close.webp" alt="Keys from close by, their edges rubbed grey">
<img width="49%" src="docs/pictures/display.webp" alt="The display, scratched and milky, with 9^9^9 on it">
<img width="49%" src="docs/pictures/paper.webp" alt="The paper as it comes out, with the digits of a long answer">
<img width="49%" src="docs/pictures/corner.webp" alt="A corner of the case, chipped and scratched, and the desk below">
</p>

Samples add up while nothing moves. When a key goes down, only the light that may have changed is thrown away: every pixel knows how much its past is still worth. The rate of
the screen comes first, so a slow card gets fewer samples and not fewer frames.

- **The keys** stand on rubber domes. A press is a finger with a mass, a soft tip and a muscle, worked out in steps of 0.04 ms: the dome gives way, the key hits the ground, tilts
  if it was pressed at its edge, and comes back. [The figures](web/src/picture/dome.ts) are those of real domes and real fingers.
- **The sound** is a recording of a TI-5045 II, a desk calculator with a printer. How hard each blow lands decides how it sounds, and since the whole press is known when it begins, the sound
  is laid on the clock of the loudspeaker before it is due.
- **The paper** is printed inside, comes out line by line, curls and throws a shadow.
- **Without a graphics card** there are photographs that the picture has taken of itself, at ten hours of the day, and the keys and digits move on them.

## In numbers

| What | How much |
|---|---|
| The engine, compressed | 160 KB |
| Everything else the page needs to calculate, compressed | 19.8 KB |
| Third-party libraries in it | 0 |
| From an entry to its answer, in the engine | 0.06 ms |
| From a key to the answer on the screen | 2 ms on the plain page, 10 ms with the picture |
| `2^82589933-1`, from the entry to its digits | 0.3 ms |
| Checks that every change has to pass | 36, thousands of sums among them |

Measured on one desktop computer with a good graphics card. The sizes hold everywhere, because the [gate](tools/gate.sh) fails when one grows.

## How it is put together

```mermaid
flowchart TB
    subgraph page ["The page, TypeScript"]
        direction LR
        face["keys and<br/>display"] --> picture["picture<br/>WebGL 2"] --> sound["sound<br/>on its own clock"]
    end
    subgraph engine ["The engine, Rust as WebAssembly"]
        direction LR
        lang["lang<br/>reads"] --> calc["calc<br/>evaluates"] --> num["num<br/>exact numbers"] --> limbs["limbs<br/>long products"]
    end
    page <-- "an entry, and a reply" --> engine
```

The page calculates before the picture is there. It asks the engine directly, and a question that takes longer goes to a worker, so the keys never wait for an answer. Every
question has a budget of work, and one that would need more is told so instead of hanging.

| Path | What |
|---|---|
| [`crates/limbs`](crates/limbs) | products and quotients of long whole numbers, where the time goes |
| [`crates/num`](crates/num) | exact numbers |
| [`crates/lang`](crates/lang) | reading and writing mathematics, in English and Hungarian |
| [`crates/calc`](crates/calc) | evaluation, and the reply |
| [`crates/wasm`](crates/wasm) | the layer the page calls |
| [`crates/cli`](crates/cli) | the same engine on a command line |
| [`web`](web) | the page. `src/picture` is the picture, `src/sound` the sound, `keeper` what keeps it on the device |
| [`web/look`](web/look) | the picture by itself, with checks that need a graphics card |
| [`web/surfaces`](web/surfaces), [`web/sound`](web/sound) | baked pictures of desk and case, and recordings. `SOURCES.txt` in each says what they are made of |
| [`tools`](tools) | build, gate, deploy, the referee, and what bakes every scratch |
| [`docs/reply.md`](docs/reply.md) | the one format engine and page share |

```bash
tools/build.sh    # the site
tools/gate.sh     # everything that must hold before a change is kept
```

What they need is in [building.md](docs/building.md), and how it goes live in [deploying.md](docs/deploying.md).

## Thanks

The desk and the case began as scans by [Poly Haven](https://polyhaven.com), the clicks and the printer as [a recording by RdmnPrd](https://freesound.org/s/841322/), all given to
everybody. Most of the dot letters are those of the [Adafruit GFX Library](https://github.com/adafruit/Adafruit-GFX-Library), whose licence stands in
`web/src/picture/letters.ts`. The rest is under the [MIT licence](LICENSE).
