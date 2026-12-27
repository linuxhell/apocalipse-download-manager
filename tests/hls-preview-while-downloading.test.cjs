const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");

const main = fs.readFileSync(path.join(__dirname, "../apps/desktop/src-tauri/src/main.rs"), "utf8");
const app = fs.readFileSync(path.join(__dirname, "../apps/desktop/ui/app.js"), "utf8");

test("HLS segments stay until ADM publishes the file, so a preview can link the last ones", () => {
  assert.match(main, /"--del-after-done=false"/);
  assert.doesNotMatch(main, /"--del-after-done=true"/);
  // The preview is closed both when the engine ends and when the task is cancelled.
  assert.ok((main.match(/server\.finish\(&id\.to_string\(\)\)/g) || []).length >= 2);
});

test("the Preview button also works for an HLS download in progress", () => {
  assert.match(main, /hls_preview::available\(&workspace\)/);
  assert.match(main, /preview_hls_in_progress\(&state, id, player\.clone\(\)\)/);
});

test("preview problems are explained in the user's language", () => {
  for (const key of ["hlsPreviewNotPlayable", "hlsPreviewNoSegmentYet", "hlsPreviewIndexNotReady"]) {
    assert.equal((app.match(new RegExp(`${key}: "`, "g")) || []).length, 3, key);
  }
});

test("a video in another site's iframe is requested with the player's address", () => {
  const source = fs.readFileSync(path.join(__dirname, "../browser-extension/background.js"), "utf8");
  const start = source.indexOf("const embeddedPlayerUrl = ");
  const body = source.slice(start, source.indexOf("const fileNameFromPath = "));
  const make = (manifests) => new Function("recentHlsManifests", `${body}; return embeddedPlayerUrl;`)(manifests);
  const page = "https://voirdrama.to/drama/x/";
  const frame = { frameId: 4, url: "https://voembed.net/embed-1.html" };
  const item = { url: "https://cdn.example/index.m3u8" };
  assert.equal(make([])(frame, item, page), "https://voembed.net/");
  assert.equal(make([])({ frameId: 0, url: page }, item, page), null);
  assert.equal(make([])({ frameId: 2, url: "https://voirdrama.to/player" }, item, page), null);
  assert.equal(make([])({ frameId: 2, url: "about:srcdoc" }, item, page), null);
  assert.equal(make([{ url: item.url, initiator: "https://voembed.net" }])({}, item, page), "https://voembed.net/");
  assert.match(app, /pendingReferer = request\.playerUrl \|\| request\.pageUrl/);
  assert.match(main, /referer: request\.player_url\.or\(request\.page_url\)/);
});

test("Firefox packages load the same background scripts as the Chromium worker", () => {
  const worker = fs.readFileSync(path.join(__dirname, "../browser-extension/background.js"), "utf8");
  const imported = [...worker.matchAll(/importScripts\(([^)]*)\)/g)]
    .flatMap((call) => [...call[1].matchAll(/["']([^"']+)["']/g)].map((name) => name[1]));
  assert.ok(imported.length >= 4);
  for (const workflow of ["ci.yml", "release.yml"]) {
    const text = fs.readFileSync(path.join(__dirname, "../.github/workflows", workflow), "utf8");
    const list = text.match(/manifest\["background"\] = \{"scripts": \[([^\]]*)\]/)[1];
    for (const name of imported) assert.ok(list.includes(`"${name}"`), `${workflow}: ${name}`);
  }
});

test("the engine leaves the segment list the preview needs, and a paused preview is closed", () => {
  assert.match(main, /"--write-meta-json=true"/);
  assert.match(main, /if !downloading \{\s*server\.finish\(&id\.to_string\(\)\);/);
  assert.match(main, /server\.resume\(&id\.to_string\(\)\);/);
});
