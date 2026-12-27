const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const read = (file) => fs.readFileSync(path.join(__dirname, "..", file), "utf8");
const policy = (() => {
  const context = vm.createContext({ URL });
  vm.runInContext(read("browser-extension/download-url-policy.js"), context);
  return context.ADM_DOWNLOAD_URLS;
})();

test("DASH and Smooth Streaming manifests are recognised outside social sites", () => {
  for (const url of ["https://cdn.test/a/manifest.mpd?t=1", "https://cdn.test/film.ism/Manifest",
    "https://cdn.test/live.isml/manifest?x", "https://cdn.test/play?id=1#adm.mpd", "https://cdn.test/play#adm.ism"]) {
    assert.equal(policy.isDashManifest(url), true, url);
    assert.equal(policy.isStreamManifest(url), true, url);
  }
  for (const url of ["https://v.redd.it/abc/DASHPlaylist.mpd", "https://cdn.test/a.mpd.zip", "https://cdn.test/a?f=x.mpd",
    "https://cdn.test/manifest", "blob:https://cdn.test/x", null]) assert.equal(policy.isDashManifest(url), false, String(url));
  assert.equal(policy.isStreamManifest("https://cdn.test/a.m3u8?x"), true);
  assert.equal(policy.isDashManifest("https://cdn.test/a.m3u8?x"), false);
});

test("a page offering HLS and DASH keeps the HLS route", () => {
  const hls = "https://cdn.test/a.m3u8", dash = "https://cdn.test/a.mpd";
  assert.deepEqual([...policy.preferHls([dash, hls])], [hls]);
  assert.deepEqual([...policy.preferHls([dash])], [dash]);
});

test("the length of a DASH or Smooth Streaming video is read from its manifest", () => {
  const background = read("browser-extension/background.js");
  const start = background.indexOf("function dashDuration(");
  const dashDuration = vm.runInNewContext(`(${background.slice(start, background.indexOf("async function hlsDuration("))})`);
  assert.equal(dashDuration('<MPD mediaPresentationDuration="PT1H2M3.5S">'), 3723.5);
  assert.equal(dashDuration("<MPD type='static' mediaPresentationDuration='P1DT1S'>"), 86401);
  assert.equal(dashDuration('<MPD type="dynamic">'), null);
  assert.equal(dashDuration('<SmoothStreamingMedia MajorVersion="2" Duration="200800000">'), 20.08);
  assert.equal(dashDuration('<SmoothStreamingMedia TimeScale="1000" Duration="5000">'), 5);
});

test("DRM is refused before the engine runs, and explained in every language", () => {
  const main = read("apps/desktop/src-tauri/src/main.rs"), app = read("apps/desktop/ui/app.js");
  assert.ok(main.indexOf("hls_refusal::is_drm_protected(") < main.indexOf("let attempt = match command.spawn()"));
  assert.equal((app.match(/drmProtectedStream: "/g) || []).length, 3);
});
