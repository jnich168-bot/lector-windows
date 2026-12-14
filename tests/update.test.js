import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { verifyUpdate } from "../scripts/release.mjs";

test("the release verifier accepts a signed fixture and rejects edits", () => {
  const bytes = readFileSync("tests/sample.txt");
  const signature = readFileSync("tests/sample.txt.sig", "utf8");
  verifyUpdate(bytes, signature);
  assert.throws(() => verifyUpdate(Buffer.concat([bytes, Buffer.of(0)]), signature));
  const changed = Buffer.from(signature, "base64").toString().replace("timestamp:", "edited:");
  assert.throws(() => verifyUpdate(bytes, Buffer.from(changed).toString("base64")));
});
