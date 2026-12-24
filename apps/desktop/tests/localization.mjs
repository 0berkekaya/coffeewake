import assert from "node:assert/strict";
import test from "node:test";
import { errorMessage } from "../src/errors.ts";

test("Known failures have specific Turkish and English messages", () => {
  const keys = [
    "Invalid PID",
    "Process 456 not found",
    "Rule not found",
    "Invalid preferences",
    "No pending battery warning",
    "IOKit error -1",
    "Windows refused the sleep request",
    "Connect power or disable plugged-in-only mode",
    "Cannot watch the Coffeewake engine",
    "Coffeewake engine busy",
    "Cannot start Coffeewake engine: access denied",
    "Cannot reach Coffeewake engine",
    "CLI changed during update",
    "Not a regular shell profile",
    "Invalid PATH",
    "invalid shortcut",
    "conflict",
    "modifier",
    "startup",
    "permission",
    "notification",
  ];
  for (const key of keys) {
    const tr = errorMessage(key, true);
    const en = errorMessage(key, false);
    assert.notEqual(tr, en, key);
    assert.notEqual(tr, errorMessage("unknown", true), key);
    assert.notEqual(en, errorMessage("unknown", false), key);
  }
  assert.match(errorMessage("Process 456 not found", true), /456 bulunamadı/);
  assert.match(errorMessage("Process 456 not found", false), /456 not found/);
});
test("Unrecognized errors and local paths stay out of alerts", () => {
  for (const tr of [true, false]) {
    for (const raw of [
      "constructor",
      "__proto__",
      "Unknown /Users/example",
      "Permission denied /Users/example",
    ]) {
      assert.equal(typeof errorMessage(raw, tr), "string");
      assert.doesNotMatch(errorMessage(raw, tr), /Users|example/);
    }
  }
});

import { diagnosticCode } from "../src/errors.ts";
test("diagnostics use numeric categories and keep paths out of alerts", () => {
  for (const [raw, id] of [
    ["Cannot reach Coffeewake engine", 1002],
    ["Coffeewake engine busy", 1004],
    ["Cannot start Coffeewake engine: /private", 1001],
    ["Cannot save settings: /private", 3001],
    ["conflict", 5001],
    ["notification", 4001],
    ["/private", 9001],
  ]) {
    assert.equal(diagnosticCode(raw), id);
    for (const tr of [true, false])
      assert(!errorMessage(raw, tr).includes("/private"));
  }
});
