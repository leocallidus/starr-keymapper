import test from "node:test";
import assert from "node:assert/strict";
import { language, desktopLinux } from "../src/lib/platform.ts";
test("Language order and manual selection", () => {
  assert.equal(language(["ru-RU"]), "ru");
  assert.equal(language(["de-DE", "ru_BY", "en"]), "ru");
  assert.equal(language(["en-GB", "ru"]), "en");
  assert.equal(language(["en-GB"], "ru"), "ru");
  assert.equal(language(["ru"], "ar"), "ru");
  assert.equal(language([]), "en");
});
test("Mobile Linux and unknown platforms do not claim desktop support", () => {
  for (const ua of [
    "",
    "Linux Android",
    "Linux iPhone",
    "Linux CrOS",
    "Linux Tablet",
    "Linux Windows",
    "Macintosh",
    "somethingLinux",
  ])
    assert(!desktopLinux(ua), ua);
  assert(desktopLinux("Mozilla/5.0 (X11; Linux x86_64)"));
});
