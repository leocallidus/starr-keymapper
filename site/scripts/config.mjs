export const repo = process.env.RELEASE_REPO || "leocallidus/starr-keymapper";
export const origin =
  process.env.SITE_ORIGIN || "https://leocallidus.github.io";
export const base =
  process.env.SITE_BASE || process.env.BASE || "/starr-keymapper/";
if (
  !/^\/(?:[a-zA-Z0-9_-]+\/)*$/.test(base) ||
  new URL(origin).origin !== origin ||
  !/^[-\w.]+\/[-\w.]+$/.test(repo)
)
  throw Error("Invalid public configuration");
