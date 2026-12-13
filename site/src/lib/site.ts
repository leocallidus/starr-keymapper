import { readFileSync } from "node:fs";
import { marked } from "marked";
import sanitizeHtml from "sanitize-html";
import type { Lang } from "./platform";
export const root = import.meta.env.BASE_URL.replace(/\/?$/, "/");
export const themeScript = readFileSync("src/scripts/theme.js", "utf8");
export type Format = "arch" | "deb" | "rpm" | "appimage";
export interface Package {
  format: Format;
  arch: string;
  sha256: string;
  fileName: string;
  bytes: number;
  status: string;
  reason?: Record<Lang, string>;
  downloadUrl: string;
  compatibility: {
    distribution: string;
    runtime: string;
    image: string;
    session: string;
  }[];
}
export interface Release {
  tag: string;
  packages: Package[];
  publishedAt: string;
  source?: string;
  sums?: string;
  releaseUrl?: string;
  pilot?: boolean;
  historical?: boolean;
}
export const { current, list, repo, fixture } = JSON.parse(
  readFileSync(".build/catalog.json", "utf8"),
) as {
  current: Release | null;
  list: Release[];
  repo: string;
  fixture: boolean;
};
export const git = "https://github.com/" + repo;
export const home = (l: Lang) => root + l + "/";
export function notes(tag: string, l: Lang) {
  const [title, lead, ...body] = readFileSync(
    `content/releases/${tag}/notes.${l}.md`,
    "utf8",
  )
    .trim()
    .split("\n\n");
  // Release notes also live on GitHub, where handbook links must be absolute.
  const markdown = body
    .join("\n\n")
    .replaceAll("](https://leocallidus.github.io/starr-keymapper/", "](" + root);
  return {
    title: title.slice(2),
    lead,
    html: sanitizeHtml(marked.parse(markdown, { async: false }), {
      allowedTags: ["p", "ul", "li", "h2", "h3", "code", "strong", "em", "a"],
      allowedSchemes: ["https"],
    }),
  };
}
export const date = (iso: string, l: Lang) =>
  new Date(iso).toLocaleDateString(l === "ru" ? "ru-RU" : "en-GB", {
    year: "numeric",
    month: "long",
    day: "numeric",
    timeZone: "UTC",
  });
