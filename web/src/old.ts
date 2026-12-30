// Tells who comes with an old browser, in one sentence on the display. It runs before everything else and is written for browsers that cannot even read the rest,
// so it does without everything they do not know.

/** The smallest module with vector instructions. The engine is made of them. */
var VECTORS = [0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 10, 1, 8, 0, 65, 0, 253, 15, 253, 98, 11];

function old(): boolean {
  try {
    // The calculator is as large as its window lets it be, and is measured by it.
    return !WebAssembly.validate(new Uint8Array(VECTORS)) || !CSS.supports("width", "1cqw");
  } catch (e) {
    return true;
  }
}

function tell(): void {
  var languages = navigator.languages || [navigator.language], hungarian = false, page = document.documentElement;
  for (var i = 0; i < languages.length; i++) if (/^(hu|en)/i.test(languages[i]!)) { hungarian = /^hu/i.test(languages[i]!); break; }
  var sheet = document.getElementById("sheet")!, keys = document.getElementById("keys")!, line = document.createElement("p"), buttons = keys.getElementsByTagName("button"), drawn = keys.getElementsByTagName("svg");
  page.lang = hungarian ? "hu" : "en";
  document.title = hungarian ? "Számológép" : "Calculator";
  line.id = "old";
  line.appendChild(document.createTextNode(hungarian ? "Ehhez a számológéphez újabb böngésző kell." : "This calculator needs a newer browser."));
  sheet.replaceChild(line, document.getElementById("entry")!);
  sheet.removeChild(document.getElementById("answer")!);
  keys.setAttribute("aria-hidden", "true");
  for (i = 0; i < buttons.length; i++) buttons[i]!.disabled = true;
  if (!("translate" in page.style)) for (i = 0; i < drawn.length; i++) drawn[i]!.style.transform = "translate(-50%,-50%)";
  // The same places as in the style sheet, for browsers that do not know its units.
  function fit(): void {
    var width = page.clientWidth, height = page.clientHeight, upright = width < height, unit = Math.min(width / 354, height * (upright ? 0.8 : 0.75) / 588);
    sheet.style.setProperty("--u", unit + "px");
    sheet.style.setProperty("--low", height * (upright ? 0.035 : 0.135) + "px");
    sheet.style.left = (width - 330 * unit) / 2 + "px";
  }
  fit();
  addEventListener("resize", fit);
}

if (old()) tell();
