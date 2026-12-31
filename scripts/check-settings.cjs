// Exercise the real settings page with an in-memory substitute for Tauri IPC.
const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const { pathToFileURL } = require("node:url");
const path = require("node:path");

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH || undefined });
  try {
    const page = await browser.newPage({ viewport: { width: 1152, height: 768 } });
    page.setDefaultTimeout(4000);
    const alerts = [], errors = [];
    page.on("pageerror", e => errors.push(e.message));
    page.on("dialog", d => { alerts.push(d.message()); return d.dismiss(); });
    await page.addInitScript(() => {
      localStorage.setItem("apocalipse.language", "pt-BR");
      const limits = { globalBandwidthLimit: 1234567, maxActiveDownloads: 3, connectionsPerDownload: 8, adaptiveEfficiency: true };
      window.writes = [];
      const store = {
        get_transfer_limits: limits, get_autostart: { enabled: false }, get_clipboard_monitor: { enabled: false },
        get_dns_setting: { servers: [], enabled: false }, get_associations: ["m3u8", "torrent", "magnet", "ftp", "ftps", "ftpes", "sftp"].map(id => ({ id, enabled: false, supported: true })), list_host_rules: [],
        get_bridge_pairing: { token: "test" }, get_xtreme_rpc_settings: {}, get_user_agent: { userAgent: "" },
        get_log_editor: "", default_download_directory: "/tmp", get_proxy_setting: { url: "", username: "" },
        list_downloads: [], get_ui_theme: "light", get_app_version: "test",
      };
      window.__TAURI__ = { core: { invoke: async (cmd, args) => {
        if (cmd === window.fail) throw new Error("simulated_failure");
        if (cmd.startsWith("set_")) writes.push(cmd);
        if (cmd === "set_transfer_limits") Object.assign(limits, args);
        if (cmd === "set_clipboard_monitor") store.get_clipboard_monitor = args;
        return structuredClone(store[cmd] ?? null);
      } } };
    });
    await page.goto(pathToFileURL(path.resolve(__dirname, "../apps/desktop/ui/index.html")).href);
    const open = async () => {
      await page.click('nav [data-page="settings"]');
      await page.waitForSelector("#settings-panel:not([inert]) #save-settings:enabled");
    };
    await open();
    await page.click("#open-bandwidth-panel");
    await page.fill("#global-bandwidth-limit", "99");
    await page.click('[data-bandwidth-close][data-i18n="cancel"]');
    await page.locator("#connections").press("ArrowRight");
    await page.evaluate(() => { writes.length = 0; });
    await page.click("#save-settings");
    assert.deepEqual(await page.evaluate(() => writes), ["set_transfer_limits"]);
    assert.equal(await page.evaluate(async () => (await __TAURI__.core.invoke("get_transfer_limits")).globalBandwidthLimit), 1234567);
    await open();
    assert.equal(await page.inputValue("#connections"), "9");
    await page.evaluate(() => { window.fail = "set_clipboard_monitor"; });
    await page.locator("#capture-clipboard").evaluate(el => el.click());
    await page.click("#save-settings");
    await page.waitForFunction(() => !document.querySelector("#save-settings").disabled);
    assert.match(alerts.pop(), /set_clipboard_monitor/);
    assert.ok(await page.isVisible("#settings-panel"));
    await page.evaluate(() => { window.fail = null; });
    await page.click("#save-settings");
    await open();
    assert.equal(await page.isChecked("#capture-clipboard"), true);
    await page.click('nav [data-page="downloads"]');
    await page.evaluate(() => { window.fail = "get_dns_setting"; });
    await page.click('nav [data-page="settings"]');
    await page.waitForSelector("#settings-panel", { state: "hidden" });
    assert.match(alerts.pop(), /simulated_failure/);
    assert.ok(await page.isDisabled("#save-settings"));
    assert.deepEqual(errors, []);
    console.log("Settings save, cancel, reopen, failure and retry checks passed.");
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
