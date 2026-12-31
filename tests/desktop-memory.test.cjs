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

test("tray stops queue polling, keeps scheduling and resumes once visible", async () => {
  const timers = new Map();
  const calls = [];
  const window = {};
  let visibility, reads = 0;
  const document = { hidden: false, addEventListener(_, cb) { visibility = cb; } };
  const cache = new Map([["key", "data"]]);
  vm.runInNewContext(section("let nativeBackground", "}, 5000);") + "}, 5000);", {
    window, document, thumbnailDataCache: cache, refreshPreviewButtons() {},
    setInterval(fn, ms) { timers.set(ms, fn); return ms; },
    clearInterval(ms) { timers.delete(ms); },
    async refreshDownloads() { reads++; },
    localStorage: { getItem(key) { return key.endsWith("enabled") ? "true" : null; } },
    downloads: [], schedulerPaused: new Set([7]), stateKey: s => s,
    async invoke(cmd) { calls.push(cmd); return [{ id: 7, state: "paused" }]; }
  });
  await timers.get(250)();
  assert.equal(reads, 1); // concurrent tick skipped
  window.setAdmBackground(true);
  assert.equal(cache.size, 0);
  assert.ok(!timers.has(250));
  await timers.get(5000)();
  assert.deepEqual(calls, ["list_downloads", "resume_download"]);
  document.hidden = true;
  window.setAdmBackground(false);
  assert.equal(reads, 1);
  document.hidden = false;
  visibility();
  visibility();
  assert.equal(reads, 2);
  assert.ok(timers.has(250));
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
