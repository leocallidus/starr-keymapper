import assert from "node:assert/strict";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import nav from "../content/pages.json" with { type: "json" };
const read = (f) => readFileSync(f, "utf8");
const registry = [];
const alt = {
  ru: {
    preview: "Редактор поверх учебного плеера",
    ready: "Плеер до касания",
    result: "Плеер после касания",
    compact: "Компактная панель",
    dock: "Закрепление панели",
    tap: "Настройки тапа",
    fps: "Счётчик FPS",
    presets: "Встроенные раскладки",
    portrait: "Вертикальное окно",
  },
  en: {
    preview: "Editor over a sample player",
    ready: "Player before tap",
    result: "Player after tap",
    compact: "Compact panel",
    dock: "Panel docking",
    tap: "Tap settings",
    fps: "FPS counter",
    presets: "Built-in layouts",
    portrait: "Portrait window",
  },
};
for (const l of ["ru", "en"]) {
  const folder = "book/" + l + "/src/";
  const toc = read(folder + "SUMMARY.md");
  assert.deepEqual(
    [...toc.matchAll(/^- \[(.+?)\]\((.+)\.md\)$/gm)].map((m) => [m[2], m[1]]),
    nav.pages.map((p) => [p.id, p[l]]),
  );
  const chapters = nav.pages.map((p) => {
    const text = read(folder + p.id + ".md");
    assert(text.startsWith("# " + p[l] + "\n") && text.length > 300, p.id);
    return [p.id, text];
  });
  for (const dir of [l, "shared"])
    for (const name of readdirSync("media/" + dir)) {
      const id = name.replace(".png", "");
      const path = "media/" + dir + "/" + name;
      const buffer = readFileSync(path);
      const pages = chapters.filter(([_, text]) =>
        text.includes("MEDIA/" + name),
      );
      const caption =
        pages[0]?.[1]
          .split("](MEDIA/" + name + ")")[0]
          .split("![")
          .pop() || alt[l][id];
      assert(caption, "Missing caption " + id);
      const sample = ["ready", "preview", "result"].includes(id);
      const versions = {
        rates: "0.5.0",
        settings: "0.3.0",
        presets: "0.3.0",
        portrait: "0.4.0",
        apps: "0.4.0",
        search: "0.4.0",
        warning: "0.2.1",
        zoom: "0.2.2",
        physical: "0.2.4",
        paused: "0.2.4",
        smart: "0.2.7",
        origin: "0.3.0",
      };
      const original = Object.hasOwn(versions, id);
      const refreshed = ["tap", "preview", "rates"].includes(id);
      registry.push({
        id,
        locale: l,
        path,
        source: original
          ? "application capture"
          : sample
            ? "sample player"
            : "Starr overlay renderer",
        capturedVersion: refreshed ? "0.5.0" : versions[id] ?? "0.4.1",
        verifiedVersion: refreshed ? "0.5.0" : "0.4.1",
        width: buffer.readUInt32BE(16),
        height: buffer.readUInt32BE(20),
        sha256: createHash("sha256").update(buffer).digest("hex"),
        alt: alt[l][id] || caption,
        caption,
        chapters: pages.map(([id]) => id),
        landing: [
          "apps",
          "preview",
          "tap",
          "result",
          "ready",
          "presets",
          "portrait",
        ].includes(id),
        ...(id === "tap" || sample ? { target: [0.358, 0.64] } : {}),
      });
    }
}
for (const tag of readdirSync("content/releases")) {
  for (const lang of ["en", "ru"]) {
    const note = read("content/releases/" + tag + "/notes." + lang + ".md");
    assert(note.startsWith("# ") && note.length > 100, tag);
  }
}
const path = "content/screenshots.json";
if (process.argv.includes("--update"))
  writeFileSync(path, JSON.stringify(registry, null, 2) + "\n");
else
  assert.deepEqual(
    JSON.parse(read(path)),
    registry,
    "Run node scripts/check.mjs --update after checking captures",
  );
console.log(
  nav.pages.length,
  "chapters per edition,",
  registry.length,
  "localized screenshot records",
);
