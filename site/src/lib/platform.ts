export type Lang = "ru" | "en";
export const languages: Lang[] = ["en", "ru"];
export function language(
  preferred: readonly string[],
  saved?: string | null,
): Lang {
  if (saved === "ru" || saved === "en") return saved;
  for (const name of preferred) {
    const l = name.toLowerCase().split(/[-_]/)[0];
    if (l === "ru" || l === "en") return l;
  }
  return "en";
}
export function desktopLinux(ua: string): boolean {
  return (
    /\bLinux\b/i.test(ua) &&
    !/(Android|CrOS|iPhone|iPad|iPod|Windows|Macintosh|Mobile|Tablet)/i.test(ua)
  );
}
export function initialLanguage(base: string) {
  let saved = null;
  try {
    saved = localStorage.getItem("starr.lang:" + base);
  } catch {}
  return language(
    navigator.languages?.length ? navigator.languages : [navigator.language],
    saved,
  );
}
