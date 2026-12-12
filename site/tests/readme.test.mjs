import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";
import { marked } from "marked";
import { load } from "cheerio";
import manifest from "../package.json" with { type: "json" };

const published = "https://leocallidus.github.io/starr-keymapper/";
for (const dir of ["..", "."]) {
  for (const [file, other, title] of [
    ["README.md", "README.ru.md", "Quick start"],
    ["README.ru.md", "README.md", "Быстрый старт"],
  ]) {
    test(`${dir}/${file} links to its translation, images and built pages`, () => {
      const $ = load(marked.parse(readFileSync(join(dir, file), "utf8")));
      assert.equal($("h1").length, 1);
      assert.equal($("h2").first().text(), title);
      const anchor = title.toLowerCase().replaceAll(" ", "-");
      assert.equal($(`a[href="#${anchor}"]`).length, 1);
      assert.equal($(`a[href="${other}"]`).length, 1);
      assert.equal($("img:not([alt]),img[alt='']").length, 0);
      if (dir === ".") {
        for (const name of ["astro", "motion"]) {
          const label = name[0].toUpperCase() + name.slice(1);
          const version = manifest.dependencies[name];
          const badge = $(`img[alt="${label} ${version}"]`).attr("src");
          assert(
            badge?.startsWith(
              `https://img.shields.io/badge/${label}-${version}-`,
            ),
            label,
          );
        }
      }
      $("a[href],img[src]").each((_, el) => {
        const link = $(el).attr("href") || $(el).attr("src");
        if (link.startsWith(published)) {
          const [path, fragment] = link.slice(published.length).split("#");
          const page = join(
            "dist",
            path,
            path.endsWith("/") ? "index.html" : "",
          );
          assert(existsSync(page), link);
          if (fragment) {
            const html = load(readFileSync(page, "utf8"));
            assert.equal(html(`#${fragment}`).length, 1, link);
          }
        } else if (!/^(https?:|#)/.test(link)) {
          assert(existsSync(join(dir, decodeURIComponent(link))), link);
        }
      });
    });
  }
}
