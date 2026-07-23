"use strict";

const assert = require("assert");
const fs = require("fs");
const Module = require("module");
const path = require("path");

class Range {
  constructor(startLine, startCharacter, endLine, endCharacter) {
    this.start = { line: startLine, character: startCharacter };
    this.end = { line: endLine, character: endCharacter };
  }
}

class MarkdownString {
  constructor() {
    this.value = "";
    this.isTrusted = false;
  }

  appendMarkdown(value) {
    this.value += value;
    return this;
  }

  appendText(value) {
    this.value += value;
    return this;
  }
}

class ThemeColor {
  constructor(id) {
    this.id = id;
  }
}

const createdDecorationTypes = [];
const vscodeMock = {
  MarkdownString,
  OverviewRulerLane: { Right: 4 },
  Range,
  ThemeColor,
  Uri: {
    file(fsPath) {
      return { fsPath };
    }
  },
  window: {
    visibleTextEditors: [],
    createTextEditorDecorationType(options) {
      const type = { options, dispose() {} };
      createdDecorationTypes.push(type);
      return type;
    }
  },
  workspace: {
    getConfiguration() {
      return { get(_key, fallback) { return fallback; } };
    }
  }
};

const originalLoad = Module._load;
let createDecorationController;
let fallbackDecorationOptions;
let reviewRiskDecorationOptions;
let reviewValidationDecorationOptions;
let timeAlignmentDecorationOptions;
let fnv1a64;
let fallbackReviewMatchesDocument;
let reviewSourceUri;
let runtimeReviewMatchesDocument;
let timeAlignmentReportMatchesDocument;
let renderReviewSummaryHtml;
try {
  Module._load = function loadWithVscodeMock(request, parent, isMain) {
    if (request === "vscode") {
      return vscodeMock;
    }
    return originalLoad.call(this, request, parent, isMain);
  };
  ({
    createDecorationController,
    fallbackDecorationOptions,
    reviewRiskDecorationOptions,
    reviewValidationDecorationOptions,
    timeAlignmentDecorationOptions
  } = require("../decorations"));
  ({
    fallbackReviewMatchesDocument,
    fnv1a64,
    reviewSourceUri,
    runtimeReviewMatchesDocument,
    timeAlignmentReportMatchesDocument
  } = require("../commandHandlers"));
  ({ renderReviewSummaryHtml } = require("../reviewPanelRenderer"));
} finally {
  Module._load = originalLoad;
}

function testDocument() {
  const lines = [
    "class Construction {",
    "good = Construction {}",
    "middle = 1",
    "bad = Construction {}",
    "other = 2",
    "validate value > 0",
    "aligned = align measured.T with simulated.T",
    "resampled = resample measured.T to simulated.T",
    "missing = align absent.T with simulated.T",
    "done = 3",
    "partial_fill = fill missing weather.wind_speed",
    "complete_fill = fill missing complete.wind_speed",
    "coverage = check coverage sensors.time",
    "fallback_target = run process",
    "deferred_fill = fill missing deferred.wind_speed"
  ];
  return {
    lineCount: lines.length,
    lineAt(index) {
      return { text: lines[index] };
    }
  };
}

function objectValidation(target, line, status, expression, leftValue, rightValue) {
  return {
    kind: "class_object_validation",
    target,
    class_name: "Construction",
    expression,
    operator: ">",
    left_value: leftValue,
    right_value: rightValue,
    status,
    source_span: { line, column: 1 },
    rule_source_span: {
      line: 1,
      column: 5,
      source_origin: "import",
      source_path: "rules/Construction.eng"
    }
  };
}

const document = testDocument();
const review = {
  review_document: {
    validations: [
      objectValidation("good", 2, "pass", "conductance > 0 W/K", "10 W/K", "0 W/K"),
      objectValidation("good", 2, "pass", "thickness > 0 m", "0.2 m", "0 m"),
      objectValidation("bad", 4, "pass", "thickness > 0 m", "0.2 m", "0 m"),
      objectValidation("bad", 4, "fail", "conductance > 0 W/K", "0 W/K", "0 W/K"),
      { kind: "class_validation", status: "declared", line: 1 },
      { kind: "command_validation", status: "pending_runtime", line: 6 },
      objectValidation("outside", 99, "fail", "x > 0", "0", "0")
    ]
  }
};

const options = reviewValidationDecorationOptions(document, review);
assert.strictEqual(options.pass.length, 1);
assert.strictEqual(options.fail.length, 1);
assert.deepStrictEqual(options.pass[0].range.start, {
  line: 1,
  character: document.lineAt(1).text.length
});
assert.deepStrictEqual(options.fail[0].range.start, {
  line: 3,
  character: document.lineAt(3).text.length
});
assert.match(options.pass[0].hoverMessage.value, /validation passed/);
assert.match(options.pass[0].hoverMessage.value, /good \(Construction\)/);
assert.match(options.pass[0].hoverMessage.value, /good \(Construction\) - passed/);
assert.match(options.pass[0].hoverMessage.value, /thickness > 0 m/);
assert.match(options.fail[0].hoverMessage.value, /validation failed/);
assert.match(options.fail[0].hoverMessage.value, /bad \(Construction\) - failed/);
assert.match(options.fail[0].hoverMessage.value, /Observed: 0 W\/K > 0 W\/K/);

const snapshotOptions = reviewValidationDecorationOptions(document, {
  validations: [objectValidation("live", 2, "pass", "conductance > 0 W/K", "5 W/K", "0 W/K")]
});
assert.strictEqual(snapshotOptions.pass.length, 1);
assert.strictEqual(snapshotOptions.fail.length, 0);

const riskOptions = reviewRiskDecorationOptions(document, {
  review_document: {
    risks: [
      {
        category: "side_effect",
        level: "high",
        summary: "write output changes external state",
        line: 14
      },
      {
        category: "solver_or_numeric",
        level: "high",
        summary: "solver result needs review",
        line: 10
      },
      {
        category: "external_boundary",
        level: "medium",
        summary: "network response needs review",
        line: 9
      }
    ],
    external_boundaries: [
      {
        kind: "process",
        target: "solver.exe",
        side_effects: ["process_execution"],
        risk_level: "high",
        line: 14
      }
    ]
  },
  semantic_tokens: {
    tokens: [
      {
        line: 14,
        modifiers: ["sideEffect", "external", "riskHigh"]
      }
    ]
  }
});
assert.strictEqual(riskOptions.high.length, 3);
assert.strictEqual(riskOptions.medium.length, 1);
assert.strictEqual(riskOptions.highSideEffect.length, 2);
assert.deepStrictEqual(riskOptions.highSideEffect[0].range.start, {
  line: 13,
  character: 0
});
assert.deepStrictEqual(riskOptions.highSideEffect[1].range.start, {
  line: 14,
  character: 0
});
assert.match(riskOptions.highSideEffect[0].hoverMessage.value, /high-risk side effect/);
assert.match(riskOptions.highSideEffect[0].hoverMessage.value, /write output changes external state/);
assert.match(riskOptions.highSideEffect[1].hoverMessage.value, /semantic metadata/);
assert.ok(
  !riskOptions.highSideEffect.some((option) => (
    option.hoverMessage.value.includes("solver result needs review")
  ))
);

const alignmentOptions = timeAlignmentDecorationOptions(document, {
  time_alignments: [
    {
      binding: "aligned",
      left: "measured.T",
      right: "simulated.T",
      strategy: "align",
      method: "exact",
      materialization_status: "partial",
      materialization_reason: "exact matching omitted target timestamps without source samples",
      output_count: 2,
      target_count: 4,
      status: "overlap",
      step_status: "mismatch",
      line: 7
    },
    {
      binding: "resampled",
      left: "measured.T",
      right: "simulated.T",
      strategy: "resample",
      method: "linear",
      materialization_status: "materialized",
      output_count: 4,
      target_count: 4,
      status: "overlap",
      step_status: "mismatch",
      line: 8
    },
    {
      binding: "missing",
      left: "absent.T",
      right: "simulated.T",
      strategy: "align",
      method: "exact",
      materialization_status: "unavailable",
      materialization_reason: "source TimeSeries `absent.T` is unavailable",
      output_count: 0,
      target_count: 0,
      status: "mismatch",
      line: 9
    },
    {
      strategy: "rmse_comparison",
      materialization_status: "not_requested",
      status: "mismatch",
      line: 7
    }
  ]
});
assert.strictEqual(alignmentOptions.length, 2);
assert.strictEqual(alignmentOptions[0].renderOptions.after.contentText, "  alignment partial 2/4");
assert.strictEqual(alignmentOptions[1].renderOptions.after.contentText, "  alignment unavailable");
assert.deepStrictEqual(alignmentOptions[0].range.start, {
  line: 6,
  character: document.lineAt(6).text.length
});
assert.match(alignmentOptions[0].hoverMessage.value, /Latest saved run: aligned/);
assert.match(alignmentOptions[0].hoverMessage.value, /Materialization: partial \(2\/4 points\)/);
assert.match(alignmentOptions[1].hoverMessage.value, /absent\.T.*simulated\.T/);
assert.ok(!alignmentOptions.some((option) => option.hoverMessage.value.includes("resampled")));

const fallbackOptions = fallbackDecorationOptions(document, {
  timeseries_fill: [
    {
      binding: "partial_fill",
      source_table: "weather",
      source_column: "wind_speed",
      time_column: "time",
      strategy: "fill_missing",
      method: "interpolate",
      filled_count: 1,
      missing_count: 2,
      skipped_count: 1,
      fallback_required: true,
      status: "partial",
      reason: "one missing sample remains outside max_gap",
      line: 11
    },
    {
      binding: "complete_fill",
      source_table: "complete",
      source_column: "wind_speed",
      time_column: "time",
      strategy: "fill_missing",
      method: "interpolate",
      filled_count: 2,
      missing_count: 2,
      skipped_count: 0,
      fallback_required: false,
      status: "applied",
      line: 12
    },
    {
      binding: "weather.Time.coverage",
      source_table: "weather",
      source_column: "time",
      time_column: "time",
      strategy: "not_applied",
      method: "not_applied",
      missing_count: 2,
      skipped_count: 2,
      fallback_required: true,
      status: "recorded",
      line: 13
    },
    {
      binding: "sensors.Time.coverage",
      source_table: "sensors",
      source_column: "time",
      time_column: "time",
      strategy: "not_applied",
      method: "not_applied",
      missing_count: 3,
      skipped_count: 3,
      fallback_required: true,
      status: "recorded",
      reason: "missing samples require an explicit fill policy",
      line: 13
    },
    {
      binding: "deferred_fill",
      source_table: "deferred",
      source_column: "wind_speed",
      time_column: "time",
      strategy: "fill_missing",
      method: "record_only",
      missing_count: 1,
      skipped_count: 1,
      fallback_required: true,
      status: "deferred",
      reason: "fill policy recorded without changing values",
      line: 15
    }
  ],
  review_document: {
    fallbacks: [
      {
        kind: "timeseries_fill_policy",
        target: "weather.Time.coverage",
        risk_level: "medium",
        line: 13
      },
      {
        kind: "allowed_failure",
        target: "fallback_target",
        method: "continue",
        status: "recorded",
        risk_level: "medium",
        reason: "process failure is allowed",
        line: 14
      }
    ]
  }
});
assert.strictEqual(fallbackOptions.length, 4);
assert.strictEqual(fallbackOptions[0].renderOptions.after.contentText, "  fill partial 1/2");
assert.strictEqual(fallbackOptions[1].renderOptions.after.contentText, "  fill policy required");
assert.strictEqual(fallbackOptions[2].renderOptions.after.contentText, "  fallback review required");
assert.strictEqual(fallbackOptions[3].renderOptions.after.contentText, "  fill deferred");
assert.match(fallbackOptions[0].hoverMessage.value, /Latest saved run: partial_fill/);
assert.match(fallbackOptions[0].hoverMessage.value, /Filled: 1\/2; skipped: 1/);
assert.match(fallbackOptions[1].hoverMessage.value, /sensors\.time/);
assert.match(fallbackOptions[2].hoverMessage.value, /process failure is allowed/);
assert.ok(!fallbackOptions.some((option) => option.hoverMessage.value.includes("complete_fill")));
assert.ok(!fallbackOptions.some((option) => option.hoverMessage.value.includes("weather.Time.coverage")));

const workspaceRoot = path.resolve("workspace");
const sourcePath = path.join(workspaceRoot, "main.eng");
const sourceText = "aligned = align measured.T with simulated.T\n";
assert.strictEqual(fnv1a64("hello"), "a430d84680aabd0b");
const matchingDocument = {
  uri: { fsPath: sourcePath },
  getText: () => sourceText
};
const matchingReport = {
  source_path: sourcePath,
  source_hash: fnv1a64(sourceText),
  time_alignments: []
};
assert.strictEqual(
  timeAlignmentReportMatchesDocument(matchingReport, matchingDocument, workspaceRoot),
  true
);
assert.strictEqual(
  timeAlignmentReportMatchesDocument(
    { ...matchingReport, source_path: `\\\\?\\${sourcePath}` },
    matchingDocument,
    workspaceRoot
  ),
  true
);
assert.strictEqual(
  timeAlignmentReportMatchesDocument(
    matchingReport,
    { ...matchingDocument, getText: () => `${sourceText}changed = 1\n` },
    workspaceRoot
  ),
  false
);
const matchingFallbackReview = {
  source_path: sourcePath,
  source_hash: fnv1a64(sourceText),
  timeseries_fill: []
};
assert.strictEqual(
  fallbackReviewMatchesDocument(matchingFallbackReview, matchingDocument, workspaceRoot),
  true
);
assert.strictEqual(
  fallbackReviewMatchesDocument(
    { ...matchingFallbackReview, source_path: `\\\\?\\${sourcePath}` },
    matchingDocument,
    workspaceRoot
  ),
  true
);
assert.strictEqual(
  fallbackReviewMatchesDocument(
    { ...matchingFallbackReview, source_hash: fnv1a64(`${sourceText}stale`) },
    matchingDocument,
    workspaceRoot
  ),
  false
);
const matchingRuntimeReview = {
  source_path: sourcePath,
  source_hash: fnv1a64(sourceText),
  review_document: {
    runtime_evidence: { numeric_value_count: 1 }
  }
};
assert.strictEqual(
  runtimeReviewMatchesDocument(matchingRuntimeReview, matchingDocument, workspaceRoot),
  true
);
assert.strictEqual(
  runtimeReviewMatchesDocument(
    { ...matchingRuntimeReview, source_hash: fnv1a64(`${sourceText}stale`) },
    matchingDocument,
    workspaceRoot
  ),
  false
);
assert.strictEqual(
  runtimeReviewMatchesDocument(
    { ...matchingRuntimeReview, review_document: { status: "metadata_ready" } },
    matchingDocument,
    workspaceRoot
  ),
  false
);
assert.strictEqual(
  timeAlignmentReportMatchesDocument(
    { ...matchingReport, source_path: path.join(workspaceRoot, "other.eng") },
    matchingDocument,
    workspaceRoot
  ),
  false
);

createDecorationController({ isEngDocument: () => true });
const highSideEffectType = createdDecorationTypes[2].options;
assert.strictEqual(highSideEffectType.gutterIconSize, "contain");
assert.match(highSideEffectType.gutterIconPath.fsPath, /risk-high-side-effect\.svg$/);
assert.ok(fs.existsSync(highSideEffectType.gutterIconPath.fsPath));
const validationPassType = createdDecorationTypes[3].options;
const validationFailType = createdDecorationTypes[4].options;
assert.strictEqual(validationPassType.after.contentText, "  validation passed");
assert.strictEqual(validationPassType.after.color.id, "testing.iconPassed");
assert.strictEqual(validationFailType.after.contentText, "  validation failed");
assert.strictEqual(validationFailType.after.color.id, "testing.iconFailed");
const timeAlignmentType = createdDecorationTypes[7].options;
assert.strictEqual(timeAlignmentType.after.color.id, "editorWarning.foreground");
assert.strictEqual(timeAlignmentType.overviewRulerLane, 4);
const fallbackType = createdDecorationTypes[8].options;
assert.strictEqual(fallbackType.after.color.id, "editorWarning.foreground");
assert.strictEqual(fallbackType.overviewRulerLane, 4);

const reviewHtml = renderReviewSummaryHtml(review, "C:/workspace/main.eng", "nonce", []);
assert.match(reviewHtml, /<th>Result<\/th><th>Rule<\/th><th>Target<\/th><th>Expression<\/th>/);
assert.match(reviewHtml, /<strong>good<\/strong>/);
assert.match(reviewHtml, /conductance &gt; 0 W\/K/);
assert.match(reviewHtml, /pill good">pass<\/span>/);
assert.match(reviewHtml, /data-source-path="rules\/Construction\.eng"/);
assert.match(reviewHtml, /Construction\.eng L1:C5/);
assert.match(reviewHtml, /openSourceLine", line, column, sourcePath/);

const runtimeReviewHtml = renderReviewSummaryHtml({
  review_document: {
    status: "runtime_ready",
    format: "eng-review-document-preview-1",
    semantic_hash: "runtime-hash",
    runtime_evidence: { numeric_value_count: 1 },
    inputs: [{
      kind: "arg",
      name: "weather",
      type: "CsvFile",
      runtime_result: {
        value: "data/weather.csv",
        source: "default",
        status: "resolved"
      }
    }],
    symbols: [{
      name: "occupied",
      quantity_kind: "Duration",
      display_unit: "min",
      runtime_result: { value: 90, unit: "min", status: "computed" }
    }, {
      name: "surrogate_model",
      source_span: { line: 40, column: 1 },
      runtime_result: {
        provenance: "runtime_model",
        status: "trained_linear",
        target: "annual_electricity",
        target_quantity: "Energy",
        target_unit: "kWh",
        train_count: 6,
        test_count: 2,
        split_strategy: "seeded_shuffle",
        split_seed: "7",
        declared_seed: "7",
        metrics: { rmse: 590.905, mae: 565.518, r2: -28.825 },
        training_data_hash: "training-hash",
        evaluation_source: "case_result_collection",
        evaluation_data_hash: "evaluation-hash",
        model_artifact_hash: "model-hash"
      }
    }, {
      name: "model_card_summary",
      source_span: { line: 41, column: 1 },
      runtime_result: {
        provenance: "runtime_model_card",
        status: "documented",
        target: "annual_electricity",
        target_quantity: "Energy",
        target_unit: "kWh",
        train_count: 6,
        test_count: 2,
        metrics: { rmse: 590.905, mae: 565.518, r2: -28.825 },
        model_artifact_hash: "model-hash"
      }
    }, {
      name: "model_metrics",
      source_span: { line: 42, column: 1 },
      runtime_result: {
        provenance: "runtime_model_metrics",
        status: "evaluated_held_out",
        target: "annual_electricity",
        target_quantity: "Energy",
        target_unit: "kWh",
        train_count: 6,
        test_count: 2,
        split_strategy: "seeded_shuffle",
        split_seed: "7",
        metrics: { rmse: 590.905, mae: 565.518, r2: -28.825 },
        evaluation_source: "case_result_collection",
        evaluation_data_hash: "evaluation-hash",
        model_artifact_hash: "model-hash"
      }
    }, {
      name: "predictions",
      source_span: { line: 43, column: 1 },
      runtime_result: {
        provenance: "runtime_prediction",
        status: "predicted",
        target: "annual_electricity",
        output_quantity: "Energy",
        output_unit: "kWh",
        input_table: "designs",
        row_count: 3,
        model_artifact_hash: "model-hash",
        prediction_hash: "prediction-hash"
      }
    }],
    table_transforms: [{
      binding: "selected",
      operation: "filter",
      source_table: "weather",
      runtime_result: { output_row_count: 2, status: "filtered" }
    }],
    validations: [{
      kind: "command_validation",
      target: "occupied",
      expression: "occupied between 60 min and 120 min",
      evaluation_phase: "runtime",
      runtime_result: {
        left_value: 90,
        operator: "between",
        right: "60 min and 120 min",
        right_value: null,
        unit: "min",
        status: "passed"
      }
    }]
  }
}, "C:/workspace/main.eng", "nonce", []);
assert.match(runtimeReviewHtml, /Runtime values 1/);
assert.match(runtimeReviewHtml, /Models 1/);
assert.match(runtimeReviewHtml, /Evaluations 1/);
assert.match(runtimeReviewHtml, /Predictions 1/);
assert.match(runtimeReviewHtml, /<h2>Model Results<\/h2>/);
assert.match(runtimeReviewHtml, /Held-out evaluation/);
assert.match(runtimeReviewHtml, /6 train \/ 2 held out; seeded shuffle; split seed 7/);
assert.match(runtimeReviewHtml, /RMSE 590\.905 kWh; MAE 565\.518 kWh; R2 -28\.825/);
assert.match(runtimeReviewHtml, /case_result_collection \/ evaluation-hash/);
assert.match(runtimeReviewHtml, /pill good">evaluated held out<\/span>/);
assert.match(runtimeReviewHtml, /Prediction table/);
assert.match(runtimeReviewHtml, /annual_electricity \(Energy kWh\)/);
assert.match(runtimeReviewHtml, /3 predictions from designs/);
assert.doesNotMatch(runtimeReviewHtml, /runtime_model_metrics/);
assert.match(runtimeReviewHtml, /90 min/);
assert.match(runtimeReviewHtml, /90 min between 60 min and 120 min/);
assert.doesNotMatch(runtimeReviewHtml, /120 min min/);
assert.match(runtimeReviewHtml, /2 rows/);
assert.match(runtimeReviewHtml, /pill good">computed<\/span>/);
assert.match(runtimeReviewHtml, /pill good">passed<\/span>/);

const rootReviewUri = { fsPath: path.join(workspaceRoot, "main.eng") };
assert.strictEqual(reviewSourceUri(rootReviewUri, undefined), rootReviewUri);
assert.strictEqual(
  reviewSourceUri(rootReviewUri, "rules/Construction.eng").fsPath,
  path.resolve(workspaceRoot, "rules", "Construction.eng")
);

process.stdout.write("VS Code risk, validation, TimeSeries alignment, and fallback decoration smoke passed.\n");
