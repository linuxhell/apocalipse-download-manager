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
  assert.match(main, /preview_hls_in_progress\(&state, id, player\)/);
});

test("preview problems are explained in the user's language", () => {
  for (const key of ["hlsPreviewNotPlayable", "hlsPreviewNoSegmentYet"]) {
    assert.equal((app.match(new RegExp(`${key}: "`, "g")) || []).length, 3, key);
  }
});
