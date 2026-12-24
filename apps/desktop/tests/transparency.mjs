import assert from "node:assert/strict";
import test from "node:test";
import { transparencyLevel } from "../src/transparency.ts";

test("system levels override the manual setting without replacing it", () => {
  for (const manual of [0, 27, 50, 84, 100]) {
    assert.equal(transparencyLevel(manual, true, false, true), 50);
    assert.equal(transparencyLevel(manual, true, true, true), 0);
    for (const reduced of [true, false]) {
      assert.equal(transparencyLevel(manual, false, reduced, true), manual);
    }
  }
});
test("fall back to opaque surfaces when the backdrop is unavailable", () => {
  for (const sync of [true, false])
    assert.equal(transparencyLevel(100, sync, false, false), 0);
});
