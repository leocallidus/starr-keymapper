import test from "node:test";
import assert from "node:assert/strict";
import { validate, compare, select, tagPattern } from "../scripts/catalog.mjs";
import releases from "./fixtures/github.json" with { type: "json" };
import data from "./fixtures/v0.4.1-1.json" with { type: "json" };
import plan from "../content/releases/v0.4.1-1/release-input.json" with { type: "json" };
const release = releases[0];
test("Later checks extend only approved targets and preserve the original manifest", () => {
  const pkg = data.packages[0];
  const { distribution, session, runtime } = pkg.compatibility[0];
  const check = {
    version: "0.1.0-71",
    distribution,
    session,
    assets: [pkg.assetKey],
  };
  const verify = (...additionalChecks) =>
    validate(data, release, { ...plan, additionalChecks });
  const original = structuredClone(data);
  const updated = verify(check, { ...check, version: "0.1.0-70" });
  assert.deepEqual(updated.packages[0].compatibility, [
    { distribution, session, runtime: "0.1.0-71", image: "0.1.0-71" },
    { distribution, session, runtime: "0.1.0-70", image: "0.1.0-70" },
    ...pkg.compatibility,
  ]);
  assert.deepEqual(data, original);
  assert.throws(() => verify(check, check));
  for (const change of [
    { assets: ["rpm-x86_64"] },
    { assets: [] },
    { version: runtime },
    { version: "0.1" },
    { distribution: "Fedora 44" },
    { session: "X11" },
  ])
    assert.throws(() => verify({ ...check, ...change }));
  const altered = structuredClone(data);
  altered.packages[0].compatibility[0].runtime = check.version;
  altered.packages[0].compatibility[0].image = check.version;
  assert.throws(
    () => validate(altered, release, { ...plan, additionalChecks: [check] }),
    /Unapproved package/,
  );
});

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
  const { distribution, session } = pkg.compatibility[0];
  const later = validate(clone, published, {
    packages: clone.packages,
    additionalChecks: [
      { version: "0.1.0-71", distribution, session, assets: [pkg.assetKey] },
    ],
  });
  assert.equal(later.packages[0].compatibility[0].runtime, "0.1.0-71");
  assert.deepEqual(later.packages.slice(1), full.packages.slice(1));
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
