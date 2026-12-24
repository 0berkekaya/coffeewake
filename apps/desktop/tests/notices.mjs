import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
const targets = process.argv.slice(2);
assert(targets.length, "Supply at least one staged Rust target");
for (const target of targets) {
  test(target + " includes source references and complete text links", () => {
    const base = join("src-tauri", "cli-dist", target);
    const { rows, texts } = JSON.parse(
      readFileSync(join(base, "notices.json"), "utf8"),
    );
    const standalone = readFileSync(
      join(base, "THIRD-PARTY-NOTICES.txt"),
      "utf8",
    );
    assert(rows.length > 0);
    assert.equal(new Set(texts).size, texts.length);
    for (const row of rows) {
      assert(row.ids.length && row.license && row.version, row.name);
      assert.match(row.source, /^https:\/\//);
      assert(standalone.includes(row.source), row.name);
      for (const id of row.ids) {
        assert(texts[id]?.trim().length > 0, row.name);
        assert(standalone.includes(texts[id]), row.name);
      }
    }
    for (const dep of ["react", "tauri", "selectors", "alloc-stdlib"])
      assert(
        rows.some((row) => row.name === dep),
        dep,
      );
    if (target.startsWith("x86_64-pc-windows"))
      assert(rows.some((row) => row.name === "WebView2Loader.dll"));
    if (target.includes("apple-darwin"))
      assert(rows.some((row) => row.name === "objc2"));
    assert.doesNotMatch(standalone, /\/Users\/berke\//);
  });
}
