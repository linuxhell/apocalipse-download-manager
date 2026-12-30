const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const ui = (file) => fs.readFileSync(path.join(__dirname, "../apps/desktop/ui", file), "utf8");

test("a fallback warning is deduplicated only for a continuous failure", async () => {
  let tasks = [],
    warnings = 0;
  const ctx = {
    downloadListState: require("../apps/desktop/ui/task-list-state.js").createTaskListState(),
    invoke: async () => tasks,
    selectionPointerActive: false,
    selectedIds: new Set(),
    t: (key) => key,
    window: {
      alert() {
        warnings++;
      },
    },
    updateSpeeds() {},
    renderDownloads() {},
    reportUiError(...args) {
      throw args[2];
    },
  };
  const src = ui("app.js");
  vm.runInNewContext(
    src.slice(
      src.indexOf("const warnedFacebookRecordingFallbacks"),
      src.indexOf("function acceptEnqueuedTask"),
    ),
    ctx,
  );
  const failed = {
    id: 1,
    state: { failed: { message: "facebook_direct_download_unavailable_use_recording" } },
  };
  for (const list of [[failed], [failed], [{ id: 1, state: "downloading" }], [failed], [], [failed]]) {
    tasks = list;
    await ctx.refreshDownloads();
  }
  assert.equal(warnings, 3);
});
