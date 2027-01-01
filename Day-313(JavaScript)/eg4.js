// 1. Greedy vs lazy quantifiers
const html = "<b>bold</b> and <i>italic</i>";
console.log("Greedy  <.+>  :", html.match(/<.+>/)[0]);
console.log("Lazy    <.+?> :", html.match(/<.+?>/g));

// 2. The lastIndex trap: a regex with g or y remembers where it stopped
const re = /\d/g;
console.log("test() with g, three times on '1':", re.test("1"), re.test("1"), re.test("1"));
const safe = /\d/;                                          // no g flag for plain yes/no checks
console.log("without g:", safe.test("1"), safe.test("1"), safe.test("1"));

// 3. Escape user input before building a regex from it
const escapeRegExp = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const query = "c++ (beta)";
const catalogue = ["C++ (beta) course", "C programming", "c++ basics"];
console.log("Unescaped query throws:", (() => { try { new RegExp(query); return "no"; } catch (e) { return e.name; } })());
console.log("Escaped search:", catalogue.filter((t) => new RegExp(escapeRegExp(query), "i").test(t)));

// 4. Catastrophic backtracking: nested quantifiers explode on near-misses
const evil = /^(a+)+$/;
const better = /^a+$/;                                      // same language, no nesting
evil.test("aaaa!"); better.test("aaaa!");                   // warm up the regex engine first
let previous = null;
for (const n of [18, 20, 22, 24]) {
    const s = "a".repeat(n) + "!";                          // almost matches, so the engine tries every split
    let t0 = performance.now(); evil.test(s); const tEvil = performance.now() - t0;
    t0 = performance.now(); better.test(s); const tBetter = performance.now() - t0;
    const growth = previous ? ` (${(tEvil / previous).toFixed(1)}x the previous)` : "";
    console.log(`  n=${n}: (a+)+ took ${tEvil.toFixed(1)} ms${growth}, a+ took ${tBetter.toFixed(3)} ms`);
    previous = tEvil;
}
console.log("The nested pattern's time grows exponentially with n; never run such patterns on user input.");
