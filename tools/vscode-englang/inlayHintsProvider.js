const vscode = require("vscode");
const { documentationFromLsp } = require("./signatureHelpProvider");

class EngInlayHintsProvider {
  constructor(context, options = {}) {
    this.context = context;
    this.isEngDocument = options.isEngDocument ?? (() => true);
    this.inlayHintsForDocumentRange = options.inlayHintsForDocumentRange;
    this.changeEmitter = new vscode.EventEmitter();
    this.onDidChangeInlayHints = this.changeEmitter.event;
  }

  async provideInlayHints(document, range, cancellationToken) {
    if (!this.isEngDocument(document) || !inlayHintsEnabled(document)) {
      return [];
    }
    const documentVersion = document.version;
    const payload = await this.inlayHintsForDocumentRange?.(
      document,
      range,
      this.context,
      cancellationToken
    );
    if (document.version !== documentVersion || cancellationToken?.isCancellationRequested) {
      return [];
    }
    return inlayHintsFromLsp(payload);
  }

  refresh() {
    this.changeEmitter.fire(undefined);
  }

  dispose() {
    this.changeEmitter.dispose();
  }
}

function inlayHintsEnabled(document) {
  return vscode.workspace
    .getConfiguration("englang", document?.uri)
    .get("inlayHints.enabled", true) !== false;
}

function inlayHintsFromLsp(payload) {
  return (Array.isArray(payload) ? payload : [])
    .map(inlayHintFromLsp)
    .filter((hint) => hint !== undefined);
}

function inlayHintFromLsp(payload) {
  const line = payload?.position?.line;
  const character = payload?.position?.character;
  const label = inlayHintLabel(payload?.label);
  if (
    !Number.isInteger(line)
    || !Number.isInteger(character)
    || line < 0
    || character < 0
    || !label
  ) {
    return undefined;
  }
  const kind = payload.kind === 2
    ? vscode.InlayHintKind.Parameter
    : vscode.InlayHintKind.Type;
  const hint = new vscode.InlayHint(new vscode.Position(line, character), label, kind);
  hint.tooltip = documentationFromLsp(payload.tooltip);
  hint.paddingLeft = payload.paddingLeft === true;
  hint.paddingRight = payload.paddingRight === true;
  return hint;
}

function inlayHintLabel(label) {
  if (typeof label === "string") {
    return label.trim().length > 0 ? label : undefined;
  }
  if (!Array.isArray(label)) {
    return undefined;
  }
  const value = label
    .map((part) => typeof part?.value === "string" ? part.value : "")
    .join("");
  return value.trim().length > 0 ? value : undefined;
}

module.exports = {
  EngInlayHintsProvider,
  inlayHintFromLsp,
  inlayHintLabel,
  inlayHintsFromLsp
};
