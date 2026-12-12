import { defineConfig } from "@playwright/test";
import { base } from "./scripts/config.mjs";
const address = "http://127.0.0.1:4981";
export default defineConfig({
  testDir: "tests/e2e",
  timeout: 30000,
  workers: 3,
  webServer: {
    command: "node scripts/serve.mjs",
    url: address + base,
    reuseExistingServer: false,
  },
  use: { baseURL: address + base, trace: "retain-on-failure" },
  projects: ["chromium", "firefox", "webkit"].map((browserName) => ({
    name: browserName,
    use: { browserName },
  })),
});
