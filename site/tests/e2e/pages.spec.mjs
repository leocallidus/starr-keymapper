import { readFileSync } from "node:fs";
const { tag } = JSON.parse(readFileSync("dist/version.json", "utf8"));
import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
test("Quick start links work in both languages without JavaScript", async ({
  browser,
  baseURL,
}) => {
  const page = await browser.newPage({
    baseURL,
    javaScriptEnabled: false,
    viewport: { width: 360, height: 800 },
  });
  for (const lang of ["en", "ru"]) {
    await page.goto("./" + lang + "/");
    await page.locator('.hero a[href="#quick-start"]').click();
    await expect(page).toHaveURL(baseURL + lang + "/#quick-start");
    const section = page.locator("#quick-start");
    await expect(section.locator("h2")).toBeInViewport();
    await expect(section.locator("li")).toHaveCount(4);
    await expect(section.locator('a[href="#download"]')).toBeVisible();
    const readme = lang === "en" ? "README.md" : "README.ru.md";
    await expect(page.locator(`footer a[href$="/${readme}"]`)).toBeVisible();
    await section.locator('a[href$="/first-tap.html"]').click();
    await expect(page).toHaveURL(baseURL + lang + "/book/start/first-tap.html");
  }
  await page.close();
});
test("Root selection, deep links, saved language and automatic reset", async ({
  browser,
  baseURL,
}) => {
  const page = await browser.newPage({ locale: "ru-RU", baseURL });
  await page.goto("./?from=test#download");
  await expect(page).toHaveURL(baseURL + "ru/?from=test#download");
  await page.locator(".locale summary").click();
  await page.locator("[data-lang=en]").click();
  await expect(page).toHaveURL(baseURL + "en/?from=test#download");
  await page.goto("./ru/changelog/");
  await expect(page.locator("html")).toHaveAttribute("lang", "ru");
  await page.goto("./");
  await expect(page).toHaveURL(baseURL + "en/");
  await page.locator(".locale summary").click();
  await page.locator("[data-auto]").click();
  await expect(page).toHaveURL(baseURL + "ru/");
  await page.close();
});
test("Android notice leaves packages and checksums accessible", async ({
  browser,
  baseURL,
}) => {
  const page = await browser.newPage({
    userAgent: "Mozilla/5.0 (Linux; Android 15) Mobile",
    baseURL,
    viewport: { width: 390, height: 850 },
  });
  await page.addInitScript(() =>
    Object.defineProperty(window, "localStorage", {
      get() {
        throw Error("disabled");
      },
    }),
  );
  await page.goto("./en/");
  await expect(page.locator(".conditions .other-os")).toBeVisible();
  await page.locator(".hero .action").click();
  if (tag) {
    await expect(page.locator("#pkg-arch .action")).toHaveAttribute(
      "href",
      /^https:\/\/github.com\/.+\.pkg\.tar\.zst$/,
    );
    await page.locator("#pkg-arch summary").click();
    await expect(
      page.locator("#pkg-arch details code:last-of-type"),
    ).toHaveText(/^[0-9a-f]{64}$/);
  } else {
    await expect(page.locator(".pkg .action")).toHaveCount(0);
  }
  await page.locator("#burger").click();
  await expect(page.locator("#menu")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.locator("#menu")).toBeHidden();
  await page.close();
});
test("Desktop Linux, demo, dialog and motion preferences", async ({
  browser,
  baseURL,
}) => {
  const page = await browser.newPage({
    userAgent: "X11 Linux x86_64",
    baseURL,
  });
  await page.goto("./ru/");
  if (tag) await expect(page.locator(".only-linux")).toBeVisible();
  for (const reducedMotion of ["no-preference", "reduce"]) {
    await page.emulateMedia({ reducedMotion });
    await page.locator(".try").click();
    await expect(page.locator(".playing")).toBeVisible();
    await page.locator(".reset").click();
    await expect(page.locator(".playing")).toBeHidden();
  }
  const opener = page.locator(".enlarge");
  await opener.focus();
  await page.keyboard.press("Enter");
  await expect(page.locator("dialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(opener).toBeFocused();
  await page.locator(".step button").last().click();
  await expect(page.locator(".step .frame").last()).toBeVisible();
  await page.close();
});
test("Static downloads and chapter list without scripts", async ({
  browser,
  baseURL,
}) => {
  const page = await browser.newPage({
    javaScriptEnabled: false,
    colorScheme: "dark",
    baseURL,
  });
  await page.goto("./");
  await page.getByText("Русский", { exact: true }).click();
  await expect(page.locator(".pkg")).toHaveCount(4);
  await expect(page.locator("#theme")).toBeHidden();
  await expect(page.locator("html")).toHaveCSS(
    "background-color",
    "rgb(20, 23, 35)",
  );
  await expect(page.locator(".step .details").last()).toBeVisible();
  await page.goto("./en/book/");
  await expect(page.locator("#toc nav a")).toHaveCount(41);
  await page.locator('a[href$="install/arch.html"]').first().click();
  if (tag) await expect(page.locator("pre").first()).toContainText("pacman");
  await page.close();
});
test("System theme and saved preference follow navigation across the site", async ({
  page,
}) => {
  const toggle = page.locator("#theme");
  const auto = page.locator("#theme-auto");
  await page.emulateMedia({ colorScheme: "dark" });
  await page.goto("./ru/");
  await expect(toggle).toHaveAttribute("aria-pressed", "true");
  await expect(auto).toBeHidden();
  await page.emulateMedia({ colorScheme: "light" });
  await expect(toggle).toHaveAttribute("aria-pressed", "false");
  await toggle.press("Enter");
  await expect(toggle).toHaveAttribute("aria-pressed", "true");
  await page.goto("./en/changelog/");
  await expect(page.locator("html")).toHaveCSS("color-scheme", "dark");
  await page.goto("./en/book/");
  await expect(toggle).toHaveAttribute("aria-pressed", "true");
  await toggle.click();
  await page.emulateMedia({ colorScheme: "dark" });
  await page.goto("./en/");
  await expect(toggle).toHaveAttribute("aria-pressed", "false");
  await auto.click();
  await expect(toggle).toHaveAttribute("aria-pressed", "true");
  await page.emulateMedia({ colorScheme: "light" });
  await expect(toggle).toHaveAttribute("aria-pressed", "false");
  await page.reload();
  await expect(auto).toBeHidden();
});
test("Switching themes works without browser storage", async ({ page }) => {
  await page.addInitScript(() =>
    Object.defineProperty(window, "localStorage", {
      get() {
        throw Error("disabled");
      },
    }),
  );
  await page.emulateMedia({ colorScheme: "light" });
  await page.goto("./ru/");
  await page.locator("#theme").click();
  await expect(page.locator("html")).toHaveCSS("color-scheme", "dark");
  await page.locator("#theme-auto").click();
  await expect(page.locator("html")).toHaveCSS("color-scheme", "light");
});
test("All package actions share one column and stay aligned with checksums open", async ({
  page,
}) => {
  test.skip(!tag || tag === "v0.4.1-1", "Requires the four-format catalog");
  for (const lang of ["en", "ru"]) {
    for (const path of ["", "changelog/" + tag + "/"]) {
      await page.goto("./" + lang + "/" + path);
      await page.evaluate(() => document.fonts.ready);
      const buttons = page.locator(".variant .action");
      await expect(buttons).toHaveCount(4);
      for (const width of [320, 390, 768, 1024, 1280, 1920]) {
        await page.setViewportSize({ width, height: 820 });
        const bounds = () =>
          buttons.evaluateAll((items) =>
            items.map((item) => {
              const { x, width, height } = item.getBoundingClientRect();
              return [x, width, height];
            }),
          );
        const before = await bounds();
        expect(before).toEqual(Array(4).fill(before[0]));
        await page.locator("#pkg-deb summary").click();
        expect(await bounds()).toEqual(before);
        await page.locator("#pkg-deb summary").click();
      }
    }
  }
});
test("Handbook search, mobile contents and language parity", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 840 });
  await page.goto("./ru/book/");
  await page.locator("#query").fill("счетчик");
  await page.locator('#results a[href$="display/fps.html"]').click();
  await page.locator("#lang").click();
  await expect(page.locator("h1")).toContainText("FPS");
  await page.locator("#theme").click();
  await page.locator("summary").click();
  await page.keyboard.press("Escape");
  await expect(page.locator("#toc nav")).toBeHidden();
});
for (const lang of ["ru", "en"])
  test("Widths · " + lang, async ({ page }) => {
    for (const path of ["", "book/maintenance/config.html", "changelog/"]) {
      await page.goto("./" + lang + "/" + path);
      await page.evaluate(() => document.fonts.ready);
      for (const width of [320, 390, 768, 1024, 1366, 1920]) {
        await page.setViewportSize({ width, height: 820 });
        if (!path) {
          const aligned = await page.locator(".top").evaluate((top) => {
            const center = (el) => el.offsetTop + el.offsetHeight / 2;
            return (
              Math.abs(
                center(top.querySelector(".brand")) -
                  center(top.querySelector(".tools")),
              ) <= 1
            );
          });
          expect(aligned, lang + " header at " + width).toBe(true);
        }
        await expect
          .poll(
            () => page.evaluate(() => document.documentElement.scrollWidth),
            { message: path + " " + width, timeout: 1400 },
          )
          .toBeLessThanOrEqual(width);
      }
    }
  });
for (const colorScheme of ["light", "dark"])
  test(
    "Automated accessibility checks · " + colorScheme,
    async ({ page, browserName }) => {
      test.skip(browserName !== "chromium");
      await page.emulateMedia({ colorScheme });
      for (const path of ["ru/", "en/", "ru/book/", "en/changelog/"]) {
        await page.goto("./" + path);
        const { violations } = await new AxeBuilder({ page })
          .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
          .analyze();
        expect(
          violations.map((v) => [v.id, v.nodes.map((n) => n.target)]),
          path,
        ).toEqual([]);
      }
    },
  );
test("Windows with blocked images and clipboard still has a direct URL", async ({
  browser,
  baseURL,
}) => {
  const page = await browser.newPage({
    baseURL,
    userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64)",
  });
  await page.route(/\.(png|svg|webp)$/, (r) => r.abort());
  await page.addInitScript(() =>
    Object.defineProperty(navigator, "clipboard", { value: undefined }),
  );
  await page.goto("./ru/");
  await expect(page.locator(".conditions .other-os")).toBeVisible();
  if (tag) {
    const copy = page.locator("#pkg-arch [data-copy]").first();
    await copy.click();
    await expect(
      page.locator("#pkg-arch .copy [role=status]").first(),
    ).toHaveText(await copy.getAttribute("data-copy"));
  }
  await page.goto("./ru/changelog/v0.4.0-1/");
  await page.locator(".locale summary").click();
  await page.locator("[data-lang=en]").click();
  await expect(page).toHaveURL(baseURL + "en/changelog/v0.4.0-1/");
  await expect(page.locator(".pkg .action")).toHaveCount(0);
  const response = await page.goto("./unknown/page/");
  expect(response.status()).toBe(404);
  await expect(page.locator('a[href$="ru/book/"]')).toBeVisible();
  await page.close();
});
