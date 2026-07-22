"use strict";

function diagnosticsStatusBarCountText(counts) {
  const parts = [];
  if (counts.errors > 0) parts.push(`${counts.errors}E`);
  if (counts.warnings > 0) parts.push(`${counts.warnings}W`);
  if (counts.infos > 0) parts.push(`${counts.infos}I`);
  if (counts.hints > 0) parts.push(`${counts.hints}H`);
  return parts.length > 0 ? parts.join(" ") : "clean";
}

function liveEditorState(clientStatus) {
  const state = String(clientStatus?.state ?? "unavailable");
  return ["running", "starting", "restarting", "stopping", "stopped"].includes(state)
    ? state
    : "unavailable";
}

function liveEditorStatusLabel(clientStatus) {
  switch (liveEditorState(clientStatus)) {
    case "running":
      return "running";
    case "starting":
      return "starting";
    case "restarting":
      return "restarting after a failure";
    case "stopping":
      return "stopping";
    case "stopped":
      return clientStatus?.last_error ? "offline after an error" : "offline";
    default:
      return "unavailable";
  }
}

function diagnosticsStatusBarText(mode, counts, clientStatus) {
  const countText = diagnosticsStatusBarCountText(counts);
  if (mode !== "live") {
    return countText;
  }
  switch (liveEditorState(clientStatus)) {
    case "running":
      return countText;
    case "starting":
      return "starting";
    case "restarting":
      return "restarting";
    case "stopping":
      return "stopping";
    default:
      return "offline";
  }
}

function diagnosticsStatusBarIcon(counts, updateState, mode, clientStatus) {
  if (mode === "live") {
    const state = liveEditorState(clientStatus);
    if (["starting", "restarting", "stopping"].includes(state)) {
      return "$(sync~spin)";
    }
    if (state !== "running") {
      return "$(debug-disconnect)";
    }
  }
  if (/off|disabled/.test(updateState)) {
    return "$(circle-slash)";
  }
  if (/last saved/.test(updateState)) {
    return "$(circle-large-outline)";
  }
  if (counts.errors > 0) {
    return "$(error)";
  }
  if (counts.warnings > 0) {
    return "$(warning)";
  }
  return "$(check)";
}

function diagnosticsStatusBarUpdateState(document, mode, config, clientStatus) {
  const lintOnSave = config.get("lintOnSave", true);
  const lintOnChange = config.get("lintOnChange", true);
  if (mode === "live") {
    switch (liveEditorState(clientStatus)) {
      case "starting":
        return "Live editor is starting; Problems and checked-code colors will refresh when it is ready.";
      case "restarting":
        return "Live editor stopped unexpectedly and is restarting; existing Problems may be stale.";
      case "stopping":
        return "Live editor is stopping; Problems will resume after it restarts.";
      case "running":
        break;
      default:
        return "Live editor is offline; run EngLang: Restart Live Editor to resume Problems and checked-code colors.";
    }
    if (document.isDirty && !lintOnChange) {
      return "Live typing diagnostics are off; run EngLang: Refresh Problems for an unsaved-buffer check.";
    }
    if (!document.isDirty && !lintOnSave) {
      return "Saved-file diagnostics are off; run EngLang: Refresh Problems for a manual check.";
    }
    return lintOnChange
      ? "Live typing diagnostics update after a short pause."
      : "Live diagnostics are selected; saved files refresh on open, save, or manual check.";
  }
  if (!lintOnSave) {
    return "Saved-file diagnostics are off; run EngLang: Refresh Problems for a manual check.";
  }
  if (document.isDirty) {
    return "File diagnostics use the saved file; save before refreshing, or switch Diagnostics Mode to live for unsaved Problems.";
  }
  return "File diagnostics refresh on open, save, or manual check.";
}

module.exports = {
  diagnosticsStatusBarCountText,
  diagnosticsStatusBarIcon,
  diagnosticsStatusBarText,
  diagnosticsStatusBarUpdateState,
  liveEditorStatusLabel
};
