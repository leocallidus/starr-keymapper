import { chromium } from "@playwright/test";
import { base } from "./config.mjs";
const browser = await chromium.launch();
try {
  const page = await browser.newPage();
  for (const l of ["ru", "en"]) {
    for (const [w, h, path, file] of [
      [1366, 800, "", "home"],
      [390, 844, "", "mobile"],
      [320, 760, "", "small"],
      [1200, 900, "book/", "reader"],
      [1366, 870, "#download", "packages"],
    ]) {
      await page.setViewportSize({ width: w, height: h });
      await page.goto(
        (process.env.PREVIEW || "http://127.0.0.1:4321") +
          base +
          l +
          "/" +
          path,
      );
      await page.evaluate(() => document.fonts.ready);
      await page.waitForTimeout(250);
      await page.screenshot({ path: ".build/" + file + "-" + l + ".png" });
    }
  }
} finally {
  await browser.close();
}
