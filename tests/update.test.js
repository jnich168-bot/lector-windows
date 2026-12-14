import test from "node:test";
import assert from "node:assert/strict";
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { prepare, verifyUpdate } from "../scripts/release.mjs";

test("the release verifier accepts a signed fixture and rejects edits", () => {
  const bytes = readFileSync("tests/sample.txt");
  const signature = readFileSync("tests/sample.txt.sig", "utf8");
  verifyUpdate(bytes, signature);
  assert.throws(() => verifyUpdate(Buffer.concat([bytes, Buffer.of(0)]), signature));
  const changed = Buffer.from(signature, "base64").toString().replace("timestamp:", "edited:");
  assert.throws(() => verifyUpdate(bytes, Buffer.from(changed).toString("base64")));
});

test("beta and stable metadata cannot be interchanged or edited", t => {
  const version = JSON.parse(readFileSync("package.json")).version;
  const dir = mkdtempSync(join(tmpdir(), "lector-update-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const setup = join(dir, "Lector-Setup.exe");
  copyFileSync("tests/sample.txt", setup);
  copyFileSync("tests/sample.txt.sig", setup + ".sig");
  const stable = "v" + version;
  const beta = stable + "-beta";
  for (const invalid of [stable + "-rc", beta + ".1", "v0.0.0-beta", "../" + stable]) {
    assert.throws(() => prepare(dir, false, invalid), /Unexpected release tag/);
  }
  for (const tag of [stable, beta]) {
    prepare(dir, false, tag);
    prepare(dir, true, tag);
    assert.throws(() => prepare(dir, true, tag === beta ? stable : beta), /latest.json/);
    const file = join(dir, "latest.json");
    const { platforms } = JSON.parse(readFileSync(file));
    assert.equal(platforms["windows-x86_64"].url,
      "https://github.com/jnich168-bot/lector-windows/releases/download/" + tag + "/Lector-Setup.exe");
    writeFileSync(file, "{}");
    assert.throws(() => prepare(dir, true, tag), /latest.json/);
  }
  writeFileSync(setup, "modified");
  assert.throws(() => prepare(dir, false, beta), /Invalid installer signature/);
});
