"use strict";

const assert = require("assert");
const {
  diagnosticsStatusBarCountText,
  diagnosticsStatusBarIcon,
  diagnosticsStatusBarText,
  diagnosticsStatusBarUpdateState,
  liveEditorStatusLabel
} = require("../diagnosticsStatus");

const clean = { errors: 0, warnings: 0, infos: 0, hints: 0 };
const problems = { errors: 2, warnings: 1, infos: 3, hints: 4 };
const config = (values = {}) => ({
  get(name, fallback) {
    return Object.prototype.hasOwnProperty.call(values, name) ? values[name] : fallback;
  }
});

assert.strictEqual(diagnosticsStatusBarCountText(clean), "clean");
assert.strictEqual(diagnosticsStatusBarCountText(problems), "2E 1W 3I 4H");
assert.strictEqual(
  diagnosticsStatusBarText("live", clean, { state: "running" }),
  "clean"
);
assert.strictEqual(
  diagnosticsStatusBarText("live", problems, { state: "restarting" }),
  "restarting",
  "stale Problems counts must not make a restarting live editor look current"
);
assert.strictEqual(
  diagnosticsStatusBarText("live", clean, { state: "stopped" }),
  "offline",
  "a stopped live editor must not be shown as clean"
);
assert.strictEqual(
  diagnosticsStatusBarText("file", problems, { state: "stopped" }),
  "2E 1W 3I 4H",
  "file diagnostics remain usable while the optional live editor is stopped"
);
assert.strictEqual(
  diagnosticsStatusBarIcon(clean, "", "live", { state: "starting" }),
  "$(sync~spin)"
);
assert.strictEqual(
  diagnosticsStatusBarIcon(clean, "", "live", { state: "stopped" }),
  "$(debug-disconnect)"
);
assert.strictEqual(
  diagnosticsStatusBarIcon(problems, "", "live", { state: "running" }),
  "$(error)"
);
assert.strictEqual(
  liveEditorStatusLabel({ state: "stopped", last_error: "exited" }),
  "offline after an error"
);
assert.match(
  diagnosticsStatusBarUpdateState(
    { isDirty: true },
    "live",
    config(),
    { state: "restarting" }
  ),
  /restarting/
);
assert.match(
  diagnosticsStatusBarUpdateState(
    { isDirty: false },
    "live",
    config(),
    { state: "stopped" }
  ),
  /Restart Live Editor/
);
assert.match(
  diagnosticsStatusBarUpdateState(
    { isDirty: true },
    "file",
    config(),
    { state: "stopped" }
  ),
  /saved file/
);

process.stdout.write("VS Code diagnostics status presentation smoke passed.\n");
