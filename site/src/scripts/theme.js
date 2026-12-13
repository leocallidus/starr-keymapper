// Inline in every page head so a saved choice applies before the first paint.
(() => {
  const root = document.documentElement;
  const key = "starr.theme:" + root.dataset.base;
  const system = matchMedia("(prefers-color-scheme: dark)");
  const ru = root.lang === "ru";
  let choice;

  function apply() {
    const theme = choice ?? (system.matches ? "dark" : "light");
    root.dataset.theme = theme;
    const toggle = document.getElementById("theme");
    if (!toggle) return;
    const dark = theme === "dark";
    toggle.setAttribute("aria-pressed", String(dark));
    toggle.title = dark
      ? ru
        ? "Включить светлую тему"
        : "Switch to light theme"
      : ru
        ? "Включить тёмную тему"
        : "Switch to dark theme";
    document.getElementById("theme-auto").hidden = !choice;
  }

  function restore() {
    try {
      const saved = localStorage.getItem(key);
      choice = saved === "light" || saved === "dark" ? saved : null;
    } catch {}
    apply();
  }

  function select(theme) {
    choice = theme;
    apply();
    try {
      if (theme) localStorage.setItem(key, theme);
      else localStorage.removeItem(key);
    } catch {}
  }

  restore();
  system.addEventListener("change", apply);
  window.addEventListener("storage", (event) => {
    if (event.key === key || event.key === null) restore();
  });
  window.addEventListener("pageshow", (event) => {
    if (event.persisted) restore();
  });
  document.addEventListener("DOMContentLoaded", () => {
    const toggle = document.getElementById("theme");
    if (!toggle) return;
    apply();
    toggle.onclick = () =>
      select(root.dataset.theme === "dark" ? "light" : "dark");
    document.getElementById("theme-auto").onclick = () => select(null);
  });
})();
