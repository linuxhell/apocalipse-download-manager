const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");

const read = (file) => fs.readFileSync(path.join(__dirname, "..", file), "utf8");

test("a YouTube player embedded in another site resolves to its watch page", () => {
  const content = read("browser-extension/content.js");
  const body = content.slice(content.indexOf("  const youtubeEmbedUrl = "), content.indexOf("  // Intercept ChatGPT Library links"));
  const resolve = (href, canonical) => new Function("location", "document", `${body}; return youtubeExtractorUrl();`)(
    { href }, { querySelector: () => (canonical ? { href: canonical } : null) });
  const watch = "https://www.youtube.com/watch?v=ol2Te_G7yAM";
  assert.equal(resolve("https://www.youtube.com/embed/ol2Te_G7yAM?feature=oembed&autoplay=1"), watch);
  assert.equal(resolve("https://www.youtube-nocookie.com/embed/ol2Te_G7yAM"), watch);
  assert.equal(resolve("https://www.youtube.com/embed/videoseries?list=PL1", watch), watch);
  assert.equal(resolve("https://www.youtube.com/embed/videoseries?list=PL1"), null);
  assert.equal(resolve("https://www.youtube.com/embed/live_stream?channel=x"), null);
  assert.equal(resolve("https://notyoutube.com/embed/ol2Te_G7yAM"), null);
  assert.equal(resolve(watch), watch);
  assert.equal(resolve("https://www.youtube.com/shorts/ol2Te_G7yAM"), "https://www.youtube.com/shorts/ol2Te_G7yAM");
});

test("an iframe player never receives the stream of another player of the page", () => {
  const background = read("browser-extension/background.js");
  const start = background.indexOf('  if (message?.type === "APOCALIPSE_RECENT_HLS_MANIFESTS") {');
  const body = background.slice(start, background.indexOf('  if (message?.type === "APOCALIPSE_VERIFY_REDDIT_HLS")'));
  const ask = (items, sender, extra = {}) => {
    let answer;
    new Function("message", "sender", "reply", "recentHlsManifests", "tabNavigationEpochs", body)(
      { type: "APOCALIPSE_RECENT_HLS_MANIFESTS", ...extra }, { tab: { id: 1 }, ...sender }, (value) => { answer = value; },
      items.map(([frameId, url], index) => ({ tabId: 1, frameId, url, capturedAt: index + 1 })), new Map());
    return answer.urls;
  };
  const page = [0, "https://a.test/page.m3u8"], frame = [5, "https://a.test/frame.m3u8"], worker = [-1, "https://a.test/sw.m3u8"];
  assert.deepEqual(ask([page], { frameId: 7 }), []);
  assert.deepEqual(ask([page, frame], { frameId: 5 }), [frame[1]]);
  assert.deepEqual(ask([page, worker], { frameId: 7 }), [worker[1]]);
  assert.deepEqual(ask([page, frame], { frameId: 0 }), [page[1]]);
  assert.deepEqual(ask([frame], { frameId: 0 }), [frame[1]]);
  assert.deepEqual(ask([page, frame], {}, { tabId: 1 }), [page[1]]);
});
