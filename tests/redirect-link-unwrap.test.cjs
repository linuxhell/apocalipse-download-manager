const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const root = path.resolve(__dirname, "..");
const context = { URL, globalThis: null };
context.globalThis = context;
vm.runInNewContext(fs.readFileSync(path.join(root, "browser-extension/download-url-policy.js"), "utf8"), context);
const unwrap = context.ADM_DOWNLOAD_URLS.unwrapRedirectUrl;

test("link shields such as href.li resolve to the real file address", () => {
  const iso = "https://rescuedisk.kaspersky-labs.com/updatable/2024/krd.iso";
  assert.equal(unwrap(`https://href.li/?${iso}`), iso);
  assert.equal(unwrap("https://href.li/?https%3A%2F%2Fexample.com%2Fa%2Fb.zip%3Fx%3D1"), "https://example.com/a/b.zip?x=1");
  assert.equal(unwrap("https://a.example/?https://b.example/?https://c.example/f.iso"), "https://c.example/f.iso");
});

test("ordinary URLs are never rewritten", () => {
  for (const url of [
    "https://example.com/download?https://other.example/f.iso",
    "https://example.com/?page=2",
    "https://example.com/",
    "https://example.com/?https://example.com/f.iso",
    "https://example.com/?javascript:alert(1)",
    "magnet:?xt=urn:btih:abc",
    "not a url",
  ]) assert.equal(unwrap(url), url);
});

test("content script and desktop apply the unwrap before naming and queueing", () => {
  const content = fs.readFileSync(path.join(root, "browser-extension/content.js"), "utf8");
  assert.match(content, /ADM_DOWNLOAD_URLS\?\.unwrapRedirectUrl\(wrapped\)/);
  const main = fs.readFileSync(path.join(root, "apps/desktop/src-tauri/src/main.rs"), "utf8");
  assert.match(main, /let url = unwrap_redirect_url\(&url\);\s*\n\s*inspect_url\(url\.clone\(\)\)\?;/);
  assert.match(main, /let unwrapped = unwrap_redirect_url\(&request\.url\);/);
});
