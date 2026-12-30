import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { search } from "../public/search.js";
for (const lang of ["en", "ru"])
  test("Local search · " + lang, () => {
    const items = JSON.parse(
      readFileSync("dist/" + lang + "/book/search.json"),
    );
    const cases = {
      F8: "help/input",
      "Ctrl+Shift+F9": "editor/open",
      "profiles-v2.json": "maintenance/config",
      ".AppImage": "install/appimage",
      "0.1.0-64": "start/compatibility",
      "0.1.0-66": "start/compatibility",
      "0.1.0-67": "start/compatibility",
      "0.1.0-68": "start/compatibility",
      "0.1.0-69": "start/compatibility",
      "0.1.0-70": "start/compatibility",
      "0.1.0-71": "start/compatibility",
      "0.1.0-73": "start/compatibility",
      "0.1.0-75": "start/compatibility",
      "expected INPUT ABI 9, found 10": "help/startup",
      ...(lang === "ru"
        ? {
            полотно: "editor/canvas",
            "штатный presenter": "help/startup",
            пробел: "start/first-tap",
            счётчик: "display/fps",
            счетчик: "display/fps",
            "Одиночный тап": "editor/tap",
            "Лимит FPS": "display/fps",
          }
        : {
            canvas: "editor/canvas",
            "standard presenter": "help/startup",
            Space: "start/first-tap",
            FPS: "display/fps",
            "Single tap": "editor/tap",
            "FPS limit": "display/fps",
          }),
    };
    for (const [query, id] of Object.entries(cases))
      assert(
        search(items, query)
          .slice(0, 5)
          .some((item) => item.href.endsWith(id + ".html")),
        query + " → " + id,
      );
  });
