import {
  existsSync,
  readFileSync,
  writeFileSync,
  readdirSync,
  statSync,
} from "node:fs";
import { load } from "cheerio";
import { base, origin } from "./config.mjs";
import { gzipSync } from "node:zlib";
import assert from "node:assert/strict";
const ids = new Map(),
  refs = [],
  errors = [],
  urls = new Set();
const info = JSON.parse(readFileSync("dist/version.json"));
const files = readdirSync("dist", { recursive: true }).filter((p) =>
  statSync("dist/" + p).isFile(),
);
let size = 0,
  js = 0;
for (const f of files) {
  const path = "dist/" + f;
  assert(!/\.(?:deb|rpm|AppImage|zst|log|env|tar\.gz)$/.test(f), f);
  size += statSync(path).size;
  if (f.startsWith("_astro/") && f.endsWith(".js"))
    js += gzipSync(readFileSync(path)).length;
  if (!f.endsWith(".html")) continue;
  const src = readFileSync(path, "utf8"),
    $ = load(src);
  assert.equal($("h1").length, 1, f);
  assert(
    !/MEDIA\/|SITE\/|{{[a-z]|\/home\/[^/]+\/|localhost:\d+|127\.0\.0\.1:/.test(
      src,
    ),
    f,
  );
  assert(!$("img:not([alt])").length, f);
  if (!info.fixture) assert(!$(".fixture").length, f);
  const url = origin + base + f.replace(/index\.html$/, "");
  const canonical = $("[rel=canonical]").attr("href");
  if (canonical || f === "index.html") urls.add(canonical || url);
  const set = new Set();
  ids.set(f, set);
  $("[id]").each((_, e) => {
    const id = $(e).attr("id");
    if (set.has(id)) errors.push(f + " duplicate #" + id);
    set.add(id);
  });
  $("img[srcset]").each((_, e) => {
    for (const candidate of $(e).attr("srcset").split(",")) {
      const resource = candidate.trim().split(/\s+/)[0];
      assert(
        resource.startsWith(base) &&
          existsSync("dist/" + resource.slice(base.length)),
        resource,
      );
    }
  });
  $("a[href],link[href],img[src],script[src]").each((_, e) => {
    const href = $(e).attr("href") || $(e).attr("src");
    if (!href) {
      errors.push(f + " empty href");
      return;
    }
    const target = new URL(href, url);
    if (target.origin !== origin) {
      if (target.protocol !== "https:")
        errors.push("unsafe URL " + target.href);
      return;
    }
    if (!target.pathname.startsWith(base))
      errors.push(f + " lost prefix " + href);
    const file =
      target.pathname.slice(base.length) +
      (target.pathname.endsWith("/") ? "index.html" : "");
    refs.push({ f, file, fragment: decodeURIComponent(target.hash.slice(1)) });
  });
}
for (const { f, file, fragment } of refs)
  if (
    !existsSync("dist/" + file) ||
    (fragment && !ids.get(file)?.has(fragment))
  )
    errors.push(f + " → " + file + "#" + fragment);
if (errors.length) throw Error([...new Set(errors)].slice(0, 20).join("\n"));
assert(
  size < 500 * 1024 * 1024 && js < 75 * 1024,
  "Static payload exceeds budget",
);
writeFileSync(
  "dist/sitemap.xml",
  '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n' +
    [...urls].map((u) => "<url><loc>" + u + "</loc></url>").join("\n") +
    "\n</urlset>\n",
);
console.log({
  pages: ids.size,
  links: refs.length,
  bytes: size,
  jsGzip: js,
  largest: files
    .map((f) => [statSync("dist/" + f).size, f])
    .sort((a, b) => b[0] - a[0])
    .slice(0, 3),
});
