const test = require("node:test");
const assert = require("node:assert/strict");
const vm = require("node:vm");
const app = require("node:fs").readFileSync(require.resolve("../apps/desktop/ui/app.js"), "utf8");
function section(from, to) {
  const start = app.indexOf(from);
  const end = app.indexOf(to, start);
  assert.ok(start >= 0 && end > start);
  return app.slice(start, end);
}

test("thumbnail data and retry URLs stay bounded across a long history", () => {
  const [data, retry] = vm.runInNewContext(section("class ThumbnailCache", "async function resolveCachedThumbnail") +
    "[thumbnailDataCache, thumbnailRetryAfter]");
  for (let i = 0; i < 10000; i++) {
    data.set(String(i), "image");
    retry.set(String(i), Date.now());
  }
  assert.equal(data.size, 64);
  assert.equal(retry.size, 128);
  assert.ok(data.has("9999"));
  data.set("big", "x".repeat(2 ** 21));
  assert.ok(!data.has("big"));
  for (let i = 0; i < 3; i++) data.set(String(i), "x".repeat(900000));
  assert.equal(data.size, 2);
  data.set("2", "a");
  data.delete("1");
  assert.equal(data.chars, 2);
  data.clear();
  assert.equal(data.chars, 0);
});

const flush = () => new Promise(resolve => setImmediate(resolve));

function backgroundPage(overrides = {}) {
  const page = { timers: new Map(), calls: [], reads: 0, dialogOpen: false, released: false, window: {}, cache: new Map([["key", "data"]]) };
  page.document = { hidden: false, addEventListener(_, cb) { page.visibility = cb; }, querySelector: () => (page.dialogOpen ? {} : null) };
  page.context = {
    window: page.window, document: page.document, thumbnailDataCache: page.cache, refreshPreviewButtons() {}, reportUiError() {},
    setInterval(fn, ms) { page.timers.set(ms, fn); return ms; }, clearInterval(ms) { page.timers.delete(ms); },
    setTimeout(fn, ms) { page.timers.set(ms, fn); return ms; }, clearTimeout(ms) { page.timers.delete(ms); },
    async refreshDownloads() { page.reads++; },
    localStorage: { getItem: key => ({ "apocalipse.schedule.enabled": "true", "apocalipse.schedule.start": "22:00" })[key] ?? null },
    commandsInFlight: 0, consumingBridgeDownload: false, consumingBrowserAssistedDownload: false,
    clipboardMonitorPrimed: true, lastClipboardLink: "https://a.test/x",
    async invoke(cmd, args) { page.calls.push([cmd, args]); return cmd === "release_main_window" ? page.released : null; },
    ...overrides
  };
  vm.runInNewContext(section("let nativeBackground", 'setInterval(async () => {\n  try {\n    const link'), page.context);
  return page;
}

test("tray stops queue polling and resumes once visible", async () => {
  const page = backgroundPage();
  await page.timers.get(250)();
  assert.equal(page.reads, 1); // concurrent tick skipped
  page.window.setAdmBackground(true);
  assert.equal(page.cache.size, 0);
  assert.ok(!page.timers.has(250));
  page.document.hidden = true;
  page.window.setAdmBackground(false);
  assert.equal(page.reads, 1);
  page.document.hidden = false;
  page.visibility();
  page.visibility();
  assert.equal(page.reads, 2);
  assert.ok(page.timers.has(250));
});

test("the schedule kept by older versions is handed over once", async () => {
  const page = backgroundPage();
  await flush();
  assert.deepEqual(page.calls.map(([cmd]) => cmd), ["get_download_schedule", "set_download_schedule"]);
  assert.deepEqual({ ...page.calls[1][1].schedule }, { enabled: true, start: "22:00", end: "23:59" });
  const calls = [];
  backgroundPage({ async invoke(cmd) { calls.push(cmd); return { enabled: false }; } });
  await flush();
  assert.ok(!calls.includes("set_download_schedule"));
});

test("a hidden page releases itself only when nothing would be lost", async () => {
  const page = backgroundPage();
  await flush();
  const releases = () => page.calls.filter(([cmd]) => cmd === "release_main_window");
  const elapse = async () => { const run = page.timers.get(30000); page.timers.delete(30000); await run(); };
  assert.ok(!page.timers.has(30000));
  page.window.setAdmBackground(true);
  page.dialogOpen = true;
  await elapse();
  assert.equal(releases().length, 0);
  page.dialogOpen = false;
  page.context.commandsInFlight = 1;
  await elapse();
  assert.equal(releases().length, 0);
  page.context.commandsInFlight = 0;
  await elapse(); // refused, for example while only minimized
  assert.deepEqual({ ...releases()[0][1] }, { lastClipboardLink: "https://a.test/x" });
  assert.ok(page.timers.has(30000));
  page.window.setAdmBackground(false);
  assert.ok(!page.timers.has(30000));
  page.window.setAdmBackground(true);
  page.released = true;
  await elapse();
  assert.ok(!page.timers.has(30000));
});

test("late About media cannot restart playback after leaving the page", async () => {
  let plays = 0;
  const audio = { pause() {}, load() {}, removeAttribute() { delete this.src; }, async play() { plays++; } };
  const media = vm.runInNewContext(section("let aboutRevision", "const aboutAudio =") +
    "({loadAboutMedia, releaseAboutMedia})", {
      aboutAudio: audio, invoke: async () => ({audioDataUrl: "audio"}),
      document: { querySelector: () => ({removeAttribute() {}, style: {removeProperty() {}}}) }
    });
  const first = media.loadAboutMedia();
  media.releaseAboutMedia();
  await first;
  assert.equal(plays, 0);
  await media.loadAboutMedia();
  assert.equal(plays, 1);
  media.releaseAboutMedia();
  assert.equal(audio.src, undefined);
});
