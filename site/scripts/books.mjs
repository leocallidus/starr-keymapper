import { execFileSync } from "node:child_process";
import {
  readFileSync,
  writeFileSync,
  mkdirSync,
  cpSync,
  rmSync,
  existsSync,
} from "node:fs";
import { resolve, dirname } from "node:path";
import { load } from "cheerio";
import { base, origin } from "./config.mjs";
import navigation from "../content/pages.json" with { type: "json" };
const { pages, parts } = navigation;
const file = (path, body) => {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, body);
};
const read = (path) => readFileSync(path, "utf8");
const themeScript = read("src/scripts/theme.js");
const pathFor = (l, id) =>
  base + l + "/book/" + (id === pages[0].id ? "" : id + ".html");
const escape = (s) =>
  s.replaceAll("&", "&amp;").replaceAll('"', "&quot;").replaceAll("<", "&lt;");
function materialize(src, l, release) {
  const ru = l === "ru";
  const packages = release?.packages || [];
  const filename = (format) =>
    packages.find((p) => p.status === "available" && p.format === format)
      ?.fileName;
  const code = (command) => "```sh\n" + command + "\n```";
  const unavailable = ru
    ? "Стабильный пакет пока недоступен. Проверьте раздел загрузок перед установкой."
    : "There is no stable package available yet. Check Downloads before installing.";
  function instructions(format) {
    const f = filename(format);
    if (!f) return "> " + unavailable;
    const cmd = {
      deb: "sudo apt install ./" + f,
      rpm: "sudo dnf install ./" + f,
      appimage:
        "chmod +x ./" + f + "\n./" + f + " --check && ./" + f + " --connect",
    }[format];
    return [
      ru
        ? "В каталоге проверенного файла выполните"
        : "From the verified download directory run",
      code(cmd),
      ru
        ? "При ошибке остановитесь. **Перезапуск закроет окна Android. Сохраните работу.** Затем от обычного пользователя выполните"
        : "Stop on errors. **Restart closes Android apps. Save your work.** Then run as your desktop user",
      code(
        "systemctl --user daemon-reload\nsystemctl --user restart droidloom.service",
      ),
      ru
        ? "Откройте Starr и проверьте статус службы."
        : "Open Starr and check service status.",
    ].join("\n\n");
  }
  if (!filename("arch"))
    src = src.replace(/```sh\n[^`]*?{{arch}}[^`]*?```/g, "> " + unavailable);
  return src
    .replaceAll("{{arch}}", filename("arch") || "")
    .replaceAll("{{version}}", release?.tag ?? "—")
    .replace(/{{install-(\w+)}}/g, (_, f) => instructions(f))
    .replaceAll("SITE/", base + l + "/")
    .replace(
      /MEDIA\/(\w+)\.png/g,
      (_, name) =>
        base +
        "media/" +
        (existsSync("media/shared/" + name + ".png") ? "shared" : l) +
        "/" +
        name +
        ".png",
    );
}
export function books(out, { current, fixture }) {
  const bin = process.env.MDBOOK || "mdbook";
  if (
    execFileSync(bin, ["--version"], { encoding: "utf8" }).trim() !==
    "mdbook v0.5.4"
  )
    throw Error("Use mdbook v0.5.4");
  for (const l of ["ru", "en"]) {
    const ru = l === "ru",
      other = ru ? "en" : "ru",
      home = base + l + "/",
      root = home + "book/";
    const t = (a, b) => (ru ? a : b);
    const tmp = ".build/book-" + l,
      raw = resolve(tmp, "book");
    rmSync(tmp, { recursive: true, force: true });
    cpSync("book/" + l, tmp, { recursive: true });
    for (const p of pages) {
      const path = tmp + "/src/" + p.id + ".md";
      file(path, materialize(read(path), l, current));
    }
    execFileSync(bin, ["build", tmp, "-d", raw], { stdio: "inherit" });
    const index = [];
    const link = (p) => pathFor(l, p.id);
    for (const [i, p] of pages.entries()) {
      const $ = load(read(raw + "/" + p.id + ".html"));
      const main = $("main");
      if (main.find("h1").text().trim() !== p[l])
        throw Error("Wrong heading " + p.id);
      main.find("a[href]").each((_, e) => {
        const a = $(e),
          h = a.attr("href");
        if (!h.startsWith("#")) {
          const url = new URL(h, origin + root + p.id + ".html");
          if (url.origin === origin)
            a.attr(
              "href",
              url.pathname.replace("/start/intro.html", "/") + url.hash,
            );
        }
      });
      main.find("h1,h2,h3,h4").each((j, e) => {
        const anchor = j ? "section-" + j : "title";
        $(e)
          .attr("id", anchor)
          .find("a.header")
          .attr("href", "#" + anchor);
      });
      main.find("img").each((_, e) => {
        const el = $(e),
          src = el.attr("src"),
          alt = el.attr("alt");
        const bytes = readFileSync(out + "/" + src.slice(base.length));
        el.attr({
          loading: "lazy",
          width: String(bytes.readUInt32BE(16)),
          height: String(bytes.readUInt32BE(20)),
        });
        const fig = $("<figure>").append(
          $("<a>").attr("href", src).append(el.clone()),
          $("<figcaption>").text(alt),
        );
        if (el.closest("p").length) el.closest("p").replaceWith(fig);
        else el.replaceWith(fig);
      });
      main.find("table").wrap('<div class="table" tabindex="0"></div>');
      const description = escape(
        main.find("p").first().text().slice(0, 175) || p[l],
      );
      index.push({
        title: p[l],
        href: link(p),
        text: main
          .clone()
          .find("h1")
          .remove()
          .end()
          .find("td,th,p,li,h2,h3")
          .append(" ")
          .end()
          .text()
          .replace(/\s+/g, " ")
          .trim(),
      });
      const toc = pages
        .map((item, k) => {
          const part = parts.find((part) => part.from === k);
          return (
            (part ? "<h2>" + part[l] + "</h2>" : "") +
            `<a href="${link(item)}" ${k === i ? 'aria-current="page"' : ""}><small>${String(k + 1).padStart(2, "0")}</small>${item[l]}</a>`
          );
        })
        .join("");
      const nav = (q, name) =>
        q
          ? `<a href="${link(q)}"><small>${name}</small>${q[l]}</a>`
          : "<span></span>";
      const title = t("Руководство", "Handbook");
      const template = `<!doctype html><html lang="${l}" data-base="${base}"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<script>${themeScript}</script>
<link rel="stylesheet" href="${base}theme.css">
<title>${p[l]} · ${title} Starr Keymapper</title><meta name="description" content="${description}">
<link rel="canonical" href="${origin + link(p)}">
<meta property="og:url" content="${origin + link(p)}">
<meta property="og:type" content="article">
<meta property="og:title" content="${escape(p[l])} · Starr Keymapper">
<meta property="og:description" content="${description}">
<meta property="og:image" content="${origin + (main.find("img").first().attr("src") || base + "media/" + l + "/preview.png")}">
${[l, other].map((k) => '<link rel="alternate" hreflang="' + k + '" href="' + origin + pathFor(k, p.id) + '">').join("")}
${fixture ? '<meta name="robots" content="noindex">' : ""}
<link rel="icon" href="${base}icons/starr.svg"><link rel="stylesheet" href="${base}fonts/type.css"><link rel="stylesheet" href="${base}book.css">
<script type="module" src="${base}book.js"></script></head><body>
<a class="skip" href="#chapter">${t("К тексту", "Skip to chapter")}</a>
<header><a class="brand" href="${home}"><img width="34" height="34" alt="" src="${base}icons/starr.svg">Starr<span> Keymapper</span></a>
<a href="${home}#download">${t("Скачать", "Download")}</a><a href="${pathFor(other, p.id)}" id="lang" lang="${other}">${other.toUpperCase()}</a>
<button id="theme" type="button" aria-label="${t("Тёмная тема", "Dark theme")}"></button></header>
<div class="layout"><aside>
<div id="search" hidden><label for="query">${t("Поиск по книге", "Search handbook")}</label>
<input id="query" type="search" placeholder="${t("Клавиша, команда…", "Key, command…")}"><div id="results" aria-live="polite"></div></div>
<details open id="toc"><summary>${t("Оглавление", "Contents")}</summary><nav>${toc}</nav></details></aside>
<main id="chapter"><div class="edition"><a href="${root}">${title}</a> / ${current?.tag || "Starr"} ${fixture ? " · Preview" : ""} <span>${i + 1} / ${pages.length}</span></div>
${main.html()}
<nav class="next">${nav(pages[i - 1], t("← Назад", "← Previous"))}${nav(pages[i + 1], t("Далее →", "Next →"))}</nav>
<a href="${home}changelog/">${t("История изменений", "Changelog")}</a>
<button id="theme-auto" type="button" hidden>${t("Использовать тему системы", "Use system theme")}</button></main></div></body></html>`;
      file(
        out + "/" + l + "/book/" + p.id + ".html",
        !i
          ? template.replace(
              "</head>",
              '<meta name="robots" content="noindex"></head>',
            )
          : template,
      );
      if (!i) file(out + "/" + l + "/book/index.html", template);
    }
    file(out + "/" + l + "/book/search.json", JSON.stringify(index));
  }
}
