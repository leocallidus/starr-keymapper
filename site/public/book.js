import { search } from "./search.js";
const html = document.documentElement;
const base = html.dataset.base;
const ru = html.lang === "ru";
const byId = (id) => document.getElementById(id);
const locale = byId("lang");
locale.onclick = () => {
  locale.hash = location.hash;
  try {
    localStorage.setItem("starr.lang:" + base, locale.lang);
  } catch {}
};
const theme = byId("theme");
theme.hidden = false;
html.dataset.theme = matchMedia("(prefers-color-scheme: dark)").matches
  ? "dark"
  : "light";
try {
  html.dataset.theme =
    localStorage.getItem("starr.theme:" + base) || html.dataset.theme;
} catch {}
theme.onclick = () => {
  html.dataset.theme = html.dataset.theme === "dark" ? "light" : "dark";
  try {
    localStorage.setItem("starr.theme:" + base, html.dataset.theme);
  } catch {}
};
const toc = byId("toc");
const media = matchMedia("(max-width:850px)");
function sync() {
  toc.open = !media.matches;
  const active = document.querySelector("[aria-current]");
  if (!media.matches)
    toc.parentElement.scrollTop = active.offsetTop - innerHeight * 0.5;
}
sync();
media.addEventListener("change", sync);
const input = byId("query");
const results = byId("results");
byId("search").hidden = false;
let index;
async function render() {
  const q = input.value.trim();
  results.replaceChildren();
  if (!q) {
    sync();
    return;
  }
  toc.open = false;
  try {
    index ??= await fetch(base + html.lang + "/book/search.json").then((r) =>
      r.json(),
    );
    if (q !== input.value.trim()) return;
    const list = search(index, q);
    if (!list.length) {
      const a = document.createElement("a");
      a.href = base + html.lang + "/book/help/diagnostics.html";
      a.textContent = ru
        ? "Нет совпадений. Откройте оглавление или диагностику →"
        : "No matches. Browse the contents or diagnostics →";
      results.append(a);
    }
    for (const item of list) {
      const a = document.createElement("a");
      a.href = item.href;
      a.textContent = item.title;
      const excerpt = document.createElement("span");
      excerpt.textContent = item.excerpt;
      a.append(excerpt);
      results.append(a);
    }
  } catch {
    results.textContent = ru
      ? "Поиск недоступен. Откройте оглавление."
      : "Search unavailable. Browse the contents.";
  }
}
input.oninput = render;
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    if (input.value) {
      input.value = "";
      render();
      input.focus();
    } else if (media.matches && toc.open) {
      toc.open = false;
      toc.querySelector("summary").focus();
    }
  }
});
