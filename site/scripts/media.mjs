import { chromium } from "@playwright/test";
import { readFileSync } from "node:fs";
const browser = await chromium.launch();
try {
  const page = await browser.newPage({
    viewport: { width: 1120, height: 670 },
  });
  for (const l of ["ru", "en"]) {
    const dir = "media/" + l;
    const url =
      "data:image/svg+xml;base64," +
      readFileSync("public/icons/valley.svg").toString("base64");
    await page.setContent(
      `<!doctype html><body style="margin:0;background:#141b27 url('${url}') center/cover"><img alt="" width="1120" height="670" src="data:image/png;base64,${readFileSync(dir + "/tap.png").toString("base64")}"></body>`,
    );
    await page.screenshot({ path: dir + "/preview.png" });
    await page.locator("img").evaluate((i) => i.remove());

    await page.evaluate(() => {
      const button = document.createElement("button");
      button.style.cssText =
        "position:absolute;left:351px;top:379px;width:100px;height:100px;border-radius:100%;border:0;background:white;display:grid;place-items:center";
      document.body.append(button);
      button.style.opacity = 0;
      button.onclick = () => {
        button.style.opacity = 1;
        button.innerHTML =
          '<span style="display:block;width:12px;height:38px;border-inline:10px solid #191733"></span>';
      };
    });
    await page.screenshot({ path: dir + "/ready.png" });
    await page.locator("button").click();
    await page.screenshot({ path: dir + "/result.png" });
  }
} finally {
  await browser.close();
}
