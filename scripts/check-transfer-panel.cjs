const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const path = require("node:path");
const { pathToFileURL } = require("node:url");
(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH });
  try {
    const page = await browser.newPage({ viewport: { width: 800, height: 650 } });
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.on("dialog", (d) => {
      errors.push(d.message());
      d.dismiss();
    });
    await page.addInitScript(() => {
      localStorage.setItem("apocalipse.language", "pt-BR");
      window.__TAURI__ = {
        core: {
          invoke: async (name, args) => {
            if (name === "transfer_preferences")
              return {
                policy: {
                  servers: [],
                  rules: [],
                  reserve_mib: 10,
                  require_sha256: false,
                  resume_interrupted: false,
                },
                recovery: [],
              };
            if (name === "save_transfer_preferences") {
              window.saved = args.policy;
              return;
            }
            if (name === "transfer_diagnostics")
              return {
                stats: {
                  ranges: 3,
                  retryCount: 1,
                  retries: [{ reason: "timeout", worker: 2 }],
                  etaSecondsQuartiles: [2, 6],
                },
              };
            if (name === "list_downloads") return [];
            if (name === "get_application_language") return "pt-BR";
            return null;
          },
        },
      };
    });
    await page.goto(pathToFileURL(path.resolve(__dirname, "../apps/desktop/ui/index.html")).href);
    await page.evaluate(() => document.getElementById("transfer-settings").click());
    const d = page.locator("#transfer-panel");
    await d.waitFor({ timeout: 3500 });
    await d.getByText("+ Servidor", { exact: true }).click({ timeout: 2000 });
    await d.locator('[placeholder="sftp://host:22"]').fill("sftp://files.example.org:22");
    assert(await d.locator('[placeholder="SHA256:…"]').isVisible());
    await d.locator('[placeholder="SHA256:…"]').fill("SHA256:" + "A".repeat(43));
    await d.getByText("+ Regra", { exact: true }).click();
    await d.locator('[placeholder="zip"]').fill("zip");
    assert(await d.evaluate((el) => el.scrollWidth <= el.clientWidth + 1));
    await d.getByText("Salvar", { exact: true }).click();
    const saved = await page.evaluate(() => window.saved);
    assert.equal(saved.rules[0].extension, "zip");
    assert.equal(saved.servers.length, 1);
    await page.evaluate(() => {
      const buttons = document.createElement("div");
      document.body.append(buttons);
      window.ADMTransfers.actions(
        {
          id: "1",
          source: "https://test.invalid/file",
          destination: "file",
          received: 12,
          total: 23,
          state: "downloading",
        },
        "downloading",
        buttons,
      );
      buttons.firstChild.click();
    });
    await d.getByText(/timeout/).waitFor({ timeout: 2000 });
    assert.match(await d.textContent(), /2–6 s/);
    assert.deepEqual(errors, []);
    console.log("Panel tests passed");
  } finally {
    await browser.close();
  }
})().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
