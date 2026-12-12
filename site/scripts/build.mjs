import { execFileSync } from "node:child_process";
import { mkdirSync, cpSync, rmSync, writeFileSync, existsSync } from "node:fs";
import { resolve } from "node:path";
import { catalog } from "./catalog.mjs";
import { books } from "./books.mjs";
import { base } from "./config.mjs";
const mode = process.argv[2];
if (!["dev", "fixture", "production"].includes(mode))
  throw Error("Missing build mode");
const out = ".build/public";
rmSync(out, { force: true, recursive: true });
mkdirSync(out, { recursive: true });
cpSync("public", out, { recursive: true });
cpSync("media", out + "/media", { recursive: true });
const data = catalog(mode);
if (existsSync(".build/bin/mdbook"))
  process.env.MDBOOK ??= resolve(".build/bin/mdbook");
books(out, data);
const commit =
  process.env.GITHUB_SHA ||
  execFileSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).trim();
writeFileSync(
  out + "/version.json",
  JSON.stringify(
    { commit, tag: data.current?.tag ?? null, fixture: data.fixture, base },
    null,
    2,
  ),
);
execFileSync(
  "node_modules/.bin/astro",
  [mode === "dev" ? "dev" : "build", ...process.argv.slice(3)],
  { stdio: "inherit" },
);
if (mode !== "dev") await import("./links.mjs");
