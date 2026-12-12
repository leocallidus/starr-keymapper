import { defineConfig } from "astro/config";
import { base, origin } from "./scripts/config.mjs";
export default defineConfig({
  publicDir: ".build/public",
  site: origin,
  base,
  output: "static",
  trailingSlash: "always",
  devToolbar: { enabled: false },
  build: { inlineStylesheets: "never" },
});
