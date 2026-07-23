"use strict";

const assert = require("assert");
const Module = require("module");

let hintsEnabled = true;

class EventEmitter {
  constructor() {
    this.listeners = [];
    this.event = (listener) => {
      this.listeners.push(listener);
      return { dispose: () => undefined };
    };
  }

  fire(value) {
    for (const listener of this.listeners) listener(value);
  }

  dispose() {
    this.listeners = [];
  }
}

class InlayHint {
  constructor(position, label, kind) {
    this.position = position;
    this.label = label;
    this.kind = kind;
  }
}

class MarkdownString {
  constructor(value = "") {
    this.value = value;
    this.isTrusted = false;
  }
}

class Position {
  constructor(line, character) {
    this.line = line;
    this.character = character;
  }
}

const vscodeMock = {
  EventEmitter,
  InlayHint,
  InlayHintKind: { Type: 1, Parameter: 2 },
  MarkdownString,
  Position,
  workspace: {
    getConfiguration: () => ({
      get: (_key, fallback) => hintsEnabled ?? fallback
    })
  }
};

const originalLoad = Module._load;
let EngInlayHintsProvider;
let inlayHintFromLsp;
let inlayHintLabel;
let lspPositionIsInsideRange;
try {
  Module._load = function loadWithVscodeMock(request, parent, isMain) {
    if (request === "vscode") return vscodeMock;
    return originalLoad.call(this, request, parent, isMain);
  };
  ({
    EngInlayHintsProvider,
    inlayHintFromLsp,
    inlayHintLabel
  } = require("../inlayHintsProvider"));
  ({ lspPositionIsInsideRange } = require("../lspRequests"));
} finally {
  Module._load = originalLoad;
}

const payload = [{
  position: { line: 4, character: 8 },
  label: ": HeatRate [kW]",
  kind: 1,
  tooltip: { kind: "markdown", value: "`Q_load` is inferred." },
  paddingLeft: false,
  paddingRight: true
}];

const converted = inlayHintFromLsp(payload[0]);
assert.ok(converted instanceof InlayHint);
assert.deepStrictEqual(converted.position, new Position(4, 8));
assert.strictEqual(converted.label, ": HeatRate [kW]");
assert.strictEqual(converted.kind, 1);
assert.strictEqual(converted.tooltip.value, "`Q_load` is inferred.");
assert.strictEqual(converted.tooltip.isTrusted, false);
assert.strictEqual(converted.paddingLeft, false);
assert.strictEqual(converted.paddingRight, true);
assert.strictEqual(inlayHintLabel([{ value: ": " }, { value: "String" }]), ": String");
assert.strictEqual(inlayHintFromLsp({ position: { line: -1, character: 0 }, label: "x" }), undefined);
assert.strictEqual(lspPositionIsInsideRange(
  { line: 4, character: 8 },
  { start: { line: 4, character: 8 }, end: { line: 5, character: 0 } }
), true);
assert.strictEqual(lspPositionIsInsideRange(
  { line: 5, character: 0 },
  { start: { line: 4, character: 8 }, end: { line: 5, character: 0 } }
), false);

async function main() {
  const document = { languageId: "englang", uri: { toString: () => "file:///main.eng" }, version: 1 };
  const range = {
    start: new Position(0, 0),
    end: new Position(20, 0)
  };
  let requestCount = 0;
  const provider = new EngInlayHintsProvider({}, {
    isEngDocument: (candidate) => candidate.languageId === "englang",
    inlayHintsForDocumentRange: async () => {
      requestCount += 1;
      return payload;
    }
  });
  let refreshCount = 0;
  provider.onDidChangeInlayHints(() => refreshCount += 1);
  const hints = await provider.provideInlayHints(
    document,
    range,
    { isCancellationRequested: false }
  );
  assert.strictEqual(hints.length, 1);
  assert.strictEqual(requestCount, 1);
  provider.refresh();
  assert.strictEqual(refreshCount, 1);

  hintsEnabled = false;
  assert.deepStrictEqual(
    await provider.provideInlayHints(document, range, { isCancellationRequested: false }),
    []
  );
  assert.strictEqual(requestCount, 1);
  hintsEnabled = true;

  const staleProvider = new EngInlayHintsProvider({}, {
    inlayHintsForDocumentRange: async () => {
      document.version += 1;
      return payload;
    }
  });
  assert.deepStrictEqual(
    await staleProvider.provideInlayHints(document, range, { isCancellationRequested: false }),
    []
  );
  provider.dispose();
  staleProvider.dispose();
  console.log("VS Code inferred type inlay hint smoke passed.");
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
