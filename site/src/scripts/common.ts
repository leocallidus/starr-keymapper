import { initialLanguage } from "../lib/platform";
const base = document.documentElement.dataset.base!;
const burger = document.querySelector<HTMLButtonElement>("#burger")!;
const menu = document.querySelector<HTMLElement>("#menu")!;
const locale = document.querySelector<HTMLDetailsElement>(".locale")!;
const key = "starr.lang:" + base;
burger.hidden = false;
menu.classList.add("ready");
function toggle(on: boolean) {
  burger.setAttribute("aria-expanded", String(on));
  menu.classList.toggle("open", on);
}
burger.onclick = () => toggle(!menu.classList.contains("open"));
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    if (locale.open) {
      locale.open = false;
      locale.querySelector("summary")?.focus();
    }
    if (menu.classList.contains("open")) {
      toggle(false);
      burger.focus();
    }
  }
});
document.addEventListener("click", (e) => {
  const el = e.target as Element;
  if (!locale.contains(el)) locale.open = false;
  if (!burger.contains(el)) toggle(false);
});
for (const el of document.querySelectorAll<HTMLAnchorElement>("[data-lang]")) {
  el.onclick = () => {
    el.search = location.search;
    el.hash = location.hash;
    try {
      localStorage.setItem(key, el.dataset.lang!);
    } catch {}
  };
}
const auto = document.querySelector<HTMLButtonElement>("[data-auto]")!;
auto.hidden = false;
auto.onclick = () => {
  try {
    localStorage.removeItem(key);
  } catch {}
  location.href =
    base +
    initialLanguage(base) +
    location.pathname.slice(base.length + 2) +
    location.search +
    location.hash;
};
const dlg = document.querySelector<HTMLDialogElement>("#viewer")!;
const file = dlg.querySelector<HTMLAnchorElement>("[data-file]")!;
const pic = dlg.querySelector("img")!;
dlg.querySelector("button")!.onclick = () => dlg.close();
dlg.onclick = (e) => {
  if (e.target === dlg) dlg.close();
};
for (const a of document.querySelectorAll<HTMLAnchorElement>("[data-zoom]")) {
  a.onclick = (e) => {
    if (!dlg.showModal || e.ctrlKey || e.metaKey || e.shiftKey) return;
    e.preventDefault();
    pic.src = file.href = a.href;
    pic.alt = a.dataset.zoom!;
    dlg.querySelector("h2")!.textContent = pic.alt;
    dlg.showModal();
  };
}
for (const btn of document.querySelectorAll<HTMLButtonElement>("[data-copy]")) {
  btn.hidden = false;
  btn.onclick = async () => {
    const text = btn.dataset.copy!;
    const output = btn.nextElementSibling!;
    try {
      await navigator.clipboard.writeText(text);
      output.textContent =
        document.documentElement.lang === "ru" ? "Скопировано" : "Copied";
    } catch {
      output.textContent = text;
    }
  };
}
