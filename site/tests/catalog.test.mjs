import test from "node:test";
import assert from "node:assert/strict";
import { validate, compare, select, tagPattern } from "../scripts/catalog.mjs";
import releases from "./fixtures/github.json" with { type: "json" };
import data from "./fixtures/v0.4.1-1.json" with { type: "json" };
import plan from "../content/releases/v0.4.1-1/release-input.json" with { type: "json" };
const release = releases[0];
test("Numeric versions, historical data, no stable release and withdrawal", () => {
  const r = validate(data, release, plan);
  assert.equal(select([r]).tag, data.tag);
  assert.equal(select([]), null);
  assert.equal(select([{ packages: [] }]), null);
  assert(compare({ tag: "v0.4.1-10" }, { tag: "v0.4.1-2" }) < 0);
  assert(!tagPattern.test("v0.4.1-2-rc.1"));
  const w = validate(data, release, plan, [
    { tag: r.tag, reason: { en: "withdrawn", ru: "отозван" } },
  ]);
  assert.equal(w.packages[0].downloadUrl, null);
  assert.equal(select([w]), null);
});
test("Refuse an incomplete, altered or unpublished release", () => {
  for (const change of [
    { draft: true },
    { prerelease: true },
    { assets: [] },
    { tag_name: "v0.4.1-4" },
  ])
    assert.throws(() => validate(data, { ...release, ...change }, plan));
  for (const change of [
    { digest: "sha256:0000" },
    { browser_download_url: "https://example.com/installer" },
    { state: "new" },
    { size: 1 },
  ]) {
    const copy = structuredClone(release);
    Object.assign(
      copy.assets.find((a) => a.name === data.packages[0].fileName),
      change,
    );
    assert.throws(() => validate(data, copy, plan));
  }
  assert.throws(() => validate(data, release, { ...plan, pilot: false }));
  assert.throws(() =>
    validate(
      { ...data, packages: [...data.packages, ...data.packages] },
      release,
      plan,
    ),
  );
});
test("A complete release wins and withdrawing it restores the prior selection", () => {
  const clone = structuredClone(data);
  const published = structuredClone(release);
  const pkg = clone.packages[0];
  const original = published.assets.find((a) => a.name === pkg.fileName);
  for (const [format, ext] of [
    ["deb", "deb"],
    ["rpm", "rpm"],
    ["appimage", "AppImage"],
  ]) {
    const fileName = "starr-keymapper-0.4.1-1." + ext;
    clone.packages.push({
      ...pkg,
      format,
      fileName,
      assetKey: format + "-x86_64",
      installPageId: "install/" + format,
    });
    published.assets.push({
      ...original,
      name: fileName,
      browser_download_url: original.browser_download_url.replace(
        original.name,
        fileName,
      ),
    });
  }
  const full = validate(clone, published, { packages: clone.packages });
  const old = { ...full, tag: "v0.4.0-1" };
  assert.equal(select([old, full]), full);
  published.assets = published.assets.filter((a) => !a.name.endsWith(".rpm"));
  assert.throws(() => validate(clone, published, { packages: clone.packages }));
  const withdrawn = validate(clone, published, { packages: clone.packages }, [
    {
      tag: data.tag,
      assetKey: "rpm-x86_64",
      reason: { ru: "Отзыв", en: "Withdrawn" },
    },
  ]);
  assert.equal(select([old, withdrawn]), old);
  assert.equal(
    withdrawn.packages.find((p) => p.format === "rpm").downloadUrl,
    null,
  );
});
