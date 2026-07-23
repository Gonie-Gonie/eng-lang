use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use eng_compiler::{
    all_quantity_completions, all_unit_infos, builtin_function_signatures,
    builtin_function_signatures_for_name, bundled_module_registry, check_source,
    check_source_with_import_overrides, classify_diagnostic_review_risk, classify_review_risk,
    is_percentile_statistic, parse_module_function_signature, read_only_io_expression,
    review_validation_records, uncertainty_argument_alias, BuiltinFunctionSignature, CheckOptions,
    CheckReport, ClassFieldInfo, ClassMethodInfo, CommandStyleInfo, Diagnostic,
    DomainTypeParameterInfo, FileOperationInfo, FunctionInfo, FunctionParamInfo,
    ImportSourceOverrides, ReviewValidationRecord, SemanticProgram, Severity, SourceSpan,
    TypeInfoSource, WithBlockInfo, WithOptionInfo, WriteInfo, DIMENSIONLESS_MATH_FUNCTIONS,
    PERCENTILE_STATISTIC_PATTERN, UNCERTAINTY_ARGUMENT_ALIASES,
};
use serde_json::{json, Value};

pub const LSP_SNAPSHOT_FORMAT: &str = "eng-lsp-snapshot-v1";
pub const LSP_EDITOR_METADATA_FORMAT: &str = "eng-lsp-editor-metadata-v2";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspSnapshot {
    pub diagnostics: Vec<LspDiagnostic>,
    pub validations: Vec<ReviewValidationRecord>,
    pub completions: Vec<LspCompletion>,
    pub hovers: Vec<LspHover>,
    pub inlay_hints: Vec<LspInlayHint>,
    pub semantic_tokens: LspSemanticTokens,
    pub document_symbols: Vec<LspDocumentSymbol>,
    pub folding_ranges: Vec<LspFoldingRange>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspDiagnostic {
    pub line: usize,
    pub start_character: usize,
    pub end_character: usize,
    pub severity: String,
    pub code: String,
    pub message: String,
    pub help: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspCompletion {
    pub label: String,
    pub kind: String,
    pub detail: String,
    pub insert: Option<String>,
    pub insert_snippet: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspHover {
    pub name: String,
    pub kind: String,
    pub line: usize,
    pub source_id: usize,
    pub source_path: Option<String>,
    pub detail: String,
    pub quantity_kind: String,
    pub display_unit: String,
    pub status: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspSignatureHelp {
    pub signatures: Vec<LspSignatureInformation>,
    pub active_signature: usize,
    pub active_parameter: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspSignatureInformation {
    pub label: String,
    pub documentation: String,
    pub parameters: Vec<LspParameterInformation>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspParameterInformation {
    pub label: String,
    pub documentation: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct LspInlayHint {
    pub line: usize,
    pub character: usize,
    pub name: String,
    pub label: String,
    pub tooltip: String,
}

impl LspHover {
    pub fn is_root_source(&self) -> bool {
        self.source_id == SourceSpan::ROOT_SOURCE_ID
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspSemanticTokens {
    pub legend: LspSemanticLegend,
    pub tokens: Vec<LspSemanticToken>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspSemanticLegend {
    pub token_types: Vec<String>,
    pub token_modifiers: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct LspSemanticToken {
    pub line: usize,
    pub start: usize,
    pub length: usize,
    pub token_type: String,
    pub modifiers: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspDocumentSymbol {
    pub name: String,
    pub detail: String,
    pub kind: u8,
    pub line: usize,
    pub character: usize,
    pub end_line: usize,
    pub end_character: usize,
    pub selection_line: usize,
    pub selection_character: usize,
    pub selection_end_line: usize,
    pub selection_end_character: usize,
    pub children: Vec<LspDocumentSymbol>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LspFoldingRange {
    pub start_line: usize,
    pub end_line: usize,
    pub kind: Option<String>,
}

impl Default for LspSemanticTokens {
    fn default() -> Self {
        Self {
            legend: semantic_legend(),
            tokens: Vec::new(),
        }
    }
}

pub const SEMANTIC_TOKEN_TYPES: &[&str] = &[
    "namespace",
    "type",
    "class",
    "interface",
    "parameter",
    "variable",
    "property",
    "function",
    "method",
    "keyword",
    "modifier",
    "string",
    "number",
    "operator",
    "comment",
];

pub const SEMANTIC_TOKEN_MODIFIERS: &[&str] = &[
    "declaration",
    "definition",
    "readonly",
    "local",
    "imported",
    "defaultLibrary",
    "deprecated",
    "documentation",
    "unit",
    "quantity",
    "axis",
    "timeseries",
    "uncertain",
    "sideEffect",
    "external",
    "validation",
    "report",
    "solver",
    "planned",
    "internal",
    "riskHigh",
    "riskMedium",
    "state",
    "input",
    "output",
    "model",
    "db",
    "cache",
    "workflowStep",
    "path",
    "temporal",
];

pub const MAX_LSP_SEMANTIC_TOKEN_MODIFIERS: usize = 31;
const _: () = assert!(SEMANTIC_TOKEN_MODIFIERS.len() <= MAX_LSP_SEMANTIC_TOKEN_MODIFIERS);

const COMPLETION_KEYWORDS: &[&str] = &[
    "across",
    "align",
    "and",
    "append",
    "apply",
    "args",
    "as",
    "assert",
    "bar",
    "between",
    "by",
    "cases",
    "check",
    "class",
    "command",
    "commit",
    "component",
    "connect",
    "const",
    "constraints",
    "conservation",
    "collect",
    "column",
    "columns",
    "continue",
    "continuous",
    "copy",
    "coverage",
    "csv",
    "delete",
    "derive",
    "der",
    "distribution",
    "domain",
    "download",
    "eq",
    "equation",
    "else",
    "evaluate",
    "expect",
    "fail",
    "export",
    "false",
    "fetch",
    "fill",
    "filter",
    "fn",
    "from",
    "golden",
    "grid",
    "head",
    "histogram",
    "get",
    "http",
    "if",
    "import",
    "input",
    "inputs",
    "index",
    "insert",
    "integrate",
    "interpolate",
    "in",
    "into",
    "is",
    "json",
    "leakage_lint",
    "lhs",
    "line",
    "log",
    "matches",
    "materialize",
    "method",
    "missing",
    "mkdir",
    "mlp",
    "mode",
    "model",
    "model_card",
    "monotonic",
    "move",
    "not",
    "none",
    "null",
    "on",
    "open",
    "operator",
    "or",
    "of",
    "output",
    "outputs",
    "over",
    "package",
    "parity",
    "patch",
    "parameter",
    "plot",
    "policy",
    "port",
    "post",
    "predict",
    "print",
    "promote",
    "put",
    "random",
    "read",
    "records",
    "regression",
    "render",
    "replace",
    "request",
    "require_one",
    "report",
    "residuals",
    "resample",
    "return",
    "results",
    "rollback",
    "run",
    "sample",
    "schema",
    "script",
    "select",
    "show",
    "simulate",
    "solve",
    "sort",
    "sqlite",
    "standard_text",
    "state",
    "states",
    "step",
    "struct",
    "summary",
    "summarize",
    "system",
    "template",
    "test",
    "text",
    "through",
    "to",
    "toml",
    "train",
    "train_test_split",
    "true",
    "uniform",
    "upsert",
    "use",
    "using",
    "validate",
    "version",
    "vs",
    "where",
    "with",
    "within",
    "write",
];

const WORKFLOW_BUILTIN_KEYWORDS: &[&str] = &[
    "file",
    "dir",
    "join",
    "parent",
    "stem",
    "extension",
    "exists",
    "url",
    "secret",
    "env",
    "date",
    "select_first_row",
    "filter",
    "select",
    "derive",
    "sort",
    "require_one",
    "check",
    "coverage",
    "fill",
    "fill_missing",
    "align",
    "resample",
    "sample",
    "uniform",
    "normal",
    "grid",
    "random",
    "lhs",
    "latin_hypercube",
    "latin-hypercube",
    "materialize",
    "apply",
    "collect",
    "run_case",
    "measured",
    "interval",
    "distribution",
    "ensemble",
    "propagate",
    "probability",
    "train",
    "train_test_split",
    "regression",
    "mlp",
    "ann",
    "evaluate",
    "model_card",
    "leakage_lint",
    "predict",
    "predictor",
    "mean",
    "time_weighted_mean",
    "min",
    "max",
    "median",
    "std",
    "p90",
    "p95",
    "rmse",
    "duration_above",
    "integrate",
    "der",
    "delay",
    "sum",
];

const HYPHENATED_WORKFLOW_BUILTIN_KEYWORDS: &[&str] = &["latin-hypercube"];
const EDITOR_WORKFLOW_BUILTIN_GROUP_DEPRECATED: &[&str] = &[
    "select_first_row",
    "regression_table",
    "train_regression",
    "ann",
];
const EDITOR_WORKFLOW_BUILTIN_GROUP_VALIDATION: &[&str] = &["fill_missing", "rmse"];
const EDITOR_WORKFLOW_BUILTIN_GROUP_EXTERNAL: &[&str] =
    &["file", "dir", "url", "env", "secret", "exists"];
const EDITOR_WORKFLOW_BUILTIN_GROUP_PATH: &[&str] = &["join", "parent", "stem", "extension"];
const EDITOR_WORKFLOW_BUILTIN_GROUP_TEMPORAL: &[&str] = &["date"];
const EDITOR_WORKFLOW_BUILTIN_GROUP_MODEL: &[&str] = &[
    "train_test_split",
    "regression",
    "mlp",
    "evaluate",
    "model_card",
    "leakage_lint",
];
const EDITOR_WORKFLOW_BUILTIN_GROUP_UNCERTAIN: &[&str] = &[
    "measured",
    "interval",
    "normal",
    "uniform",
    "distribution",
    "propagate",
    "ensemble",
    "probability",
];
const EDITOR_WORKFLOW_BUILTIN_GROUP_TIMESERIES: &[&str] = &[
    "integrate",
    "mean",
    "min",
    "max",
    "median",
    "std",
    "sum",
    "time_weighted_mean",
    "duration_above",
    "p90",
    "p95",
];
const EDITOR_WORKFLOW_BUILTIN_GROUP_SOLVER: &[&str] = &["der", "delay", "predictor"];
const EDITOR_WORKFLOW_BUILTIN_GROUP_WORKFLOW_STEP: &[&str] = &["apply", "run_case"];
const EDITOR_WORKFLOW_BUILTIN_GROUPS: &[(&str, &[&str])] = &[
    ("deprecated", EDITOR_WORKFLOW_BUILTIN_GROUP_DEPRECATED),
    ("validation", EDITOR_WORKFLOW_BUILTIN_GROUP_VALIDATION),
    ("external", EDITOR_WORKFLOW_BUILTIN_GROUP_EXTERNAL),
    ("path", EDITOR_WORKFLOW_BUILTIN_GROUP_PATH),
    ("temporal", EDITOR_WORKFLOW_BUILTIN_GROUP_TEMPORAL),
    ("model", EDITOR_WORKFLOW_BUILTIN_GROUP_MODEL),
    ("uncertain", EDITOR_WORKFLOW_BUILTIN_GROUP_UNCERTAIN),
    ("timeseries", EDITOR_WORKFLOW_BUILTIN_GROUP_TIMESERIES),
    ("solver", EDITOR_WORKFLOW_BUILTIN_GROUP_SOLVER),
    ("workflow_step", EDITOR_WORKFLOW_BUILTIN_GROUP_WORKFLOW_STEP),
];
const RMSE_COMPARISON_MODIFIERS: &[&str] = &["report", "timeseries", "validation"];

const PLOT_COMMAND_STYLE_WORDS: &[&str] = &[
    "and",
    "vs",
    "line",
    "bar",
    "histogram",
    "distribution",
    "parity",
    "residuals",
];

const PLOT_COMMAND_STYLE_FUNCTIONS: &[&str] = &[
    "line",
    "bar",
    "histogram",
    "distribution",
    "parity",
    "residuals",
];

const WORKFLOW_STATUS_LITERAL_KEYWORDS: &[&str] = &[
    "pending",
    "planned",
    "partial",
    "running",
    "passed",
    "failed",
    "succeeded",
    "skipped",
    "blocked",
    "completed",
    "rendered",
    "collected",
    "missing",
    "empty",
];
const LANGUAGE_CONSTANT_KEYWORDS: &[&str] = &[
    "true",
    "false",
    "none",
    "null",
    "info",
    "warn",
    "debug",
    "error",
    "fail",
    "continue",
    "safe",
    "normal",
    "repro",
    "append",
    "insert",
    "upsert",
    "replace",
    "commit",
    "rollback",
    "keep",
    "empty",
    "interpolate",
    "monotonic",
    "linear",
    "interval",
    "ensemble",
    "monte_carlo",
    "source_linear_terms",
    "finite_difference",
    "sequential",
    "parallel",
    "asc",
    "desc",
    "pending",
    "planned",
    "partial",
    "running",
    "passed",
    "failed",
    "succeeded",
    "skipped",
    "blocked",
    "completed",
    "rendered",
    "collected",
    "cached",
    "stale",
    "hit",
    "miss",
    "created",
    "updated",
    "metadata_ready",
    "warnings_present",
    "diagnostics_present",
    "fixed_step",
    "rk4",
    "adaptive_heun",
    "fixed_point",
    "newton",
    "implicit_euler_dae",
    "dynamic_component_explicit_euler",
    "dynamic_component_semi_implicit_euler",
    "dynamic_component_adaptive_heun",
    "trapezoidal",
];

const EDITOR_CONSTANT_EXTRA_KEYWORDS: &[&str] = &[
    "lhs",
    "latin_hypercube",
    "latin-hypercube",
    "grid",
    "random",
    "uniform",
];

const EDITOR_OPERATOR_WORD_KEYWORDS: &[&str] = &[
    "eq", "is", "and", "or", "not", "between", "over", "by", "using", "in", "into", "of", "vs",
    "to", "within", "matches",
];

const EDITOR_LEGACY_UNIT_ALIASES: &[&str] = &[
    "B",
    "byte",
    "bytes",
    "KB",
    "kilobyte",
    "kilobytes",
    "MB",
    "megabyte",
    "megabytes",
    "GB",
    "gigabyte",
    "gigabytes",
    "KiB",
    "kibibyte",
    "kibibytes",
    "MiB",
    "mebibyte",
    "mebibytes",
    "GiB",
    "gibibyte",
    "gibibytes",
    "kJ",
];

const EDITOR_IMPORT_KEYWORDS: &[&str] = &["use", "import", "from", "as"];
const EDITOR_DEPRECATED_KEYWORDS: &[&str] = &["script", "struct"];
const EDITOR_DECLARATION_KEYWORDS: &[&str] = &["schema", "class", "system", "domain", "component"];
const EDITOR_FUNCTION_KEYWORDS: &[&str] = &["fn", "method"];
const EDITOR_TEST_KEYWORDS: &[&str] = &["test"];
const EDITOR_BLOCK_KEYWORDS: &[&str] = &["args", "where", "with", "on"];
const EDITOR_MODIFIER_KEYWORDS: &[&str] = &[
    "const",
    "state",
    "input",
    "parameter",
    "output",
    "port",
    "across",
    "through",
    "operator",
    "index",
];
const EDITOR_REPORT_KEYWORDS: &[&str] = &[
    "report",
    "show",
    "plot",
    "line",
    "bar",
    "histogram",
    "summarize",
    "summary",
    "distribution",
];
const EDITOR_VALIDATION_KEYWORDS: &[&str] = &[
    "validate",
    "expect",
    "assert",
    "golden",
    "matches",
    "within",
    "constraints",
    "missing",
    "interpolate",
    "continuous",
    "monotonic",
    "step",
    "fill",
    "align",
    "resample",
    "check",
    "coverage",
];
const EDITOR_SIDE_EFFECT_KEYWORDS: &[&str] = &[
    "write", "export", "copy", "move", "delete", "mkdir", "render", "template", "print", "log",
];
const EDITOR_EXTERNAL_BOUNDARY_KEYWORDS: &[&str] = &[
    "run", "command", "open", "sqlite", "http", "get", "post", "put", "patch", "head", "request",
    "fetch", "download",
];
const EDITOR_SOLVER_KEYWORDS: &[&str] = &[
    "simulate",
    "solve",
    "connect",
    "conservation",
    "equation",
    "operator",
    "states",
    "inputs",
    "outputs",
];
const EDITOR_WORKFLOW_KEYWORDS: &[&str] = &[
    "promote",
    "read",
    "text",
    "standard_text",
    "json",
    "toml",
    "csv",
    "records",
    "column",
    "columns",
    "to",
    "policy",
    "package",
    "version",
    "model",
    "return",
    "if",
    "else",
    "sample",
    "filter",
    "select",
    "derive",
    "sort",
    "require_one",
    "materialize",
    "cases",
    "collect",
    "results",
    "apply",
    "train",
    "regression",
    "predict",
];

const PUBLIC_TYPE_COMPLETIONS: &[(&str, &str)] = &[
    ("Array[T]", "Schema array value"),
    ("Bool", "Boolean value"),
    ("CsvFile", "CSV file path"),
    ("Date", "Calendar date"),
    ("DateTime", "Timestamp value"),
    ("DbConnection", "SQLite connection handle"),
    ("DbTableRef", "SQLite table reference"),
    ("DirectoryPath", "Directory path"),
    ("Derivative[T]", "Derivative vector or scalar type"),
    ("Duration", "Time duration"),
    ("FilePath", "Generic file path"),
    ("Float", "Floating-point value"),
    ("InputVector[T]", "State-space input vector"),
    ("Int", "Integer value"),
    ("JsonFile", "JSON file path"),
    ("LinearOperator[From -> To]", "State-space linear operator"),
    ("List[T]", "Schema list value"),
    ("ModelArtifact", "Trained model artifact"),
    ("ModelCard", "Model-card review artifact"),
    ("Number", "Dimensionless numeric value"),
    ("Optional[T]", "Optional value"),
    ("OutputVector[T]", "State-space output vector"),
    ("Path", "Filesystem path"),
    ("Prediction", "Prediction table row"),
    ("ProcessResult", "External command result metadata"),
    ("Report", "Report artifact request metadata"),
    ("ReportFile", "Report output file path"),
    ("Secret[String]", "Redacted string value"),
    ("StateVector[T]", "State-space state vector"),
    ("String", "String value"),
    ("Table[T]", "Typed table value"),
    ("TextFile", "UTF-8 text file path"),
    ("TimeSeries[Time]", "Time-indexed series value"),
    ("TimeSeries[T]", "Typed time-indexed series value"),
    ("TomlFile", "TOML file path"),
    ("Url", "HTTP or HTTPS URL"),
    ("PlotFile", "Plot output file path"),
];

const EDITOR_LEGACY_WORKFLOW_BUILTIN_ALIASES: &[&str] =
    &["regression_table", "train_regression", "ann"];
const EDITOR_LEGACY_WORKFLOW_OPTION_ALIASES: &[&str] =
    &["fixture", "layers", "test_fraction", "x", "y"];

const SAMPLE_METHOD_COMPLETIONS: &[(&str, &str)] = &[
    ("grid", "deterministic Cartesian grid sampling method"),
    ("random", "deterministic seeded random sampling method"),
    (
        "lhs",
        "deterministic seeded Latin hypercube sampling method",
    ),
];

const WORKFLOW_BUILTIN_COMPLETIONS: &[(&str, &str)] = &[
    ("date", "calendar date constructor"),
    ("dir", "eng.path directory path helper"),
    ("env", "non-secret environment value with optional fallback"),
    ("exists", "eng.path existence check"),
    ("extension", "eng.path extension helper"),
    ("file", "eng.path file path helper"),
    ("join", "eng.path join helper"),
    ("parent", "eng.path parent directory helper"),
    ("secret", "redacted secret constructor"),
    ("stem", "eng.path filename stem helper"),
    ("url", "typed HTTP(S) URL constructor"),
    ("filter", "Filter table rows with a `where` block"),
    ("select", "Select named columns from a table"),
    ("derive", "Add a derived column to a table"),
    ("sort", "Sort table rows by a column"),
    (
        "require_one",
        "Require exactly one row from a filtered table",
    ),
    ("check", "Start a data-quality check"),
    (
        "coverage",
        "TimeSeries coverage target for `check coverage`",
    ),
    (
        "fill",
        "Fill missing TimeSeries values or record an explicit non-mutating policy",
    ),
    ("align", "Align TimeSeries values onto a shared axis"),
    (
        "resample",
        "Materialize TimeSeries values on a target series or explicit step",
    ),
    ("sample", "eng.sampling sample set helper"),
    ("uniform", "eng.sampling uniform distribution helper"),
    ("normal", "eng.sampling normal distribution helper"),
    ("grid", "eng.sampling grid construction helper"),
    ("random", "eng.sampling random generator helper"),
    ("lhs", "eng.sampling Latin hypercube helper"),
    (
        "materialize",
        "Create reviewable case rows and case directories",
    ),
    ("apply", "Apply a template or step across case rows"),
    ("collect", "Collect per-case outputs into a table"),
    (
        "run_case",
        "Evaluate typed native case results and record verified outputs",
    ),
    ("measured", "eng.uncertainty measured value helper"),
    ("interval", "eng.uncertainty interval helper"),
    ("distribution", "eng.uncertainty distribution helper"),
    ("ensemble", "eng.uncertainty ensemble helper"),
    ("propagate", "eng.uncertainty propagation helper"),
    ("probability", "eng.uncertainty probability helper"),
    (
        "train_test_split",
        "Create a deterministic train/test split",
    ),
    (
        "train regression",
        "Train a regression model from table columns",
    ),
    ("regression", "Train a small deterministic regression model"),
    ("mlp", "Train a small deterministic neural-network model"),
    ("evaluate", "Compute model evaluation metrics"),
    ("model_card", "Create a model-card review artifact"),
    ("leakage_lint", "Check model features for leakage risk"),
    ("predict", "Create predictions from a model and input table"),
    ("predictor", "Evaluate a typed component predictor signal"),
    ("mean", "eng.stats mean"),
    ("time_weighted_mean", "eng.stats time-weighted mean"),
    ("min", "eng.stats minimum"),
    ("max", "eng.stats maximum"),
    ("median", "eng.stats median"),
    ("std", "eng.stats population standard deviation"),
    ("p90", "eng.stats nearest-rank 90th percentile"),
    ("p95", "eng.stats nearest-rank 95th percentile"),
    (
        "rmse",
        "eng.quality native TimeSeries RMSE: rmse(left, right)",
    ),
    (
        "duration_above",
        "eng.stats native duration: duration_above(series, threshold) -> Duration [s]",
    ),
    ("integrate", "eng.timeseries integration helper"),
    ("der", "eng.timeseries derivative helper"),
    ("delay", "eng.timeseries delay helper"),
    ("sum", "eng.stats native sample sum: sum(series)"),
];

const WORKFLOW_OPTION_COMPLETIONS: &[(&str, &str)] = &[
    (
        "algebraic_initialization",
        "solver algebraic initialization policy",
    ),
    ("algorithm", "model training option"),
    (
        "allow_failure",
        "Whether an external command failure can continue",
    ),
    ("artifact_kind", "expected artifact kind"),
    ("args", "external command argument list"),
    ("backend", "execution backend option"),
    ("body", "HTTP request body option"),
    ("body_size_limit", "HTTP response body size limit"),
    ("cache", "cache behavior option"),
    ("cache_dir", "cache storage directory option"),
    ("cache_key", "cache identity option"),
    ("cache_ttl", "cache entry time-to-live option"),
    ("case_id", "case identifier expression"),
    ("confirm", "explicit filesystem mutation confirmation"),
    ("confidence_band", "plot confidence-band source"),
    ("consistency_tolerance", "solver consistency tolerance"),
    ("count", "sample count option"),
    ("cwd", "external command working directory"),
    ("duration", "solver or simulation duration"),
    ("damping", "solver damping factor"),
    ("display_unit", "display unit option"),
    ("env", "external command environment"),
    ("end", "range end option"),
    ("epochs", "MLP training epoch count"),
    ("expected_sha256", "expected SHA-256 hash"),
    ("expected_outputs", "declared process outputs"),
    ("expected_step", "expected TimeSeries step"),
    ("features", "model feature columns"),
    ("finite_difference_step", "solver finite difference step"),
    (
        "offline_response",
        "Pinned offline HTTP response used instead of live network",
    ),
    ("headers", "HTTP request headers"),
    ("hidden", "MLP hidden layer option"),
    ("initial", "solver initial value"),
    ("initial_algebraic", "solver initial algebraic value"),
    ("initial_derivative", "solver initial derivative value"),
    ("inputs", "solver input source"),
    ("jacobian", "solver Jacobian policy"),
    ("kind", "distribution kind option"),
    ("key", "database upsert key"),
    ("line_search_steps", "solver line-search step limit"),
    ("lower", "lower uncertainty or range bound"),
    ("manifest", "native case run manifest path"),
    ("mass_matrix", "solver mass-matrix policy"),
    ("max_gap", "maximum allowed gap option"),
    ("max_iter", "solver maximum iteration count"),
    (
        "method",
        "operation method; fill uses interpolate or record_only",
    ),
    ("missing", "missing value policy"),
    ("mode", "write mode"),
    (
        "on_many",
        "What to do when `require_one` finds multiple rows",
    ),
    ("on_none", "What to do when `require_one` finds no rows"),
    ("on_error", "native case run failure policy"),
    ("offset", "uncertainty propagation offset"),
    ("output", "generated output path"),
    ("output_root", "case output root directory"),
    ("overwrite", "output overwrite policy"),
    ("query", "HTTP query parameters"),
    ("recursive", "filesystem recursion option"),
    ("relaxation", "solver relaxation factor"),
    ("relative_error", "relative uncertainty error option"),
    ("residual_scale", "solver residual scale"),
    ("residual_scales", "solver residual scale list"),
    (
        "resume",
        "Reuse hash-verified case outputs or replay the local result cache",
    ),
    ("response_body_limit", "HTTP download body size limit"),
    ("result", "native calculated case result path"),
    ("results", "native case result expression map"),
    ("retry", "external command retry policy"),
    ("return_column", "projection return column"),
    ("samples", "uncertainty sample count"),
    ("scale", "uncertainty propagation scale"),
    (
        "scheduler",
        "Native case policy: sequential or bounded parallel",
    ),
    ("seed", "deterministic sampling seed"),
    ("sensor_std", "TimeSeries sensor standard deviation"),
    ("split", "Train/test split to evaluate or lint"),
    ("solver", "solver algorithm option"),
    ("start", "range start option"),
    ("status", "case or validation status"),
    ("status_code", "expected HTTP status code"),
    ("step", "case workflow step"),
    ("test", "model train/test split option"),
    ("target", "model target column"),
    ("template", "template source file"),
    ("timeout", "external command timeout"),
    ("timestep", "solver or simulation time step"),
    ("title", "plot or report title"),
    ("unit x", "plot x-axis display unit option"),
    ("unit y", "plot y-axis display unit option"),
    ("tool_version", "external tool version"),
    ("tolerance", "solver convergence tolerance"),
    ("transaction", "SQLite transaction policy"),
    ("type", "workflow display or command subtype option"),
    ("uncertainty", "uncertainty propagation policy"),
    ("upper", "upper uncertainty or range bound"),
    ("values", "template value map"),
    ("variable_scale", "solver variable scale"),
    ("variable_scales", "solver variable scale list"),
    ("workers", "Native parallel case worker limit from 2 to 64"),
    ("year", "calendar year option"),
];

const HTTP_RESPONSE_FIELD_COMPLETIONS: &[(&str, &str)] = &[
    (
        "body",
        "HTTP response body text from live, cached, or pinned response",
    ),
    ("text", "alias for HTTP response body text"),
    ("method", "HTTP request method"),
    (
        "response_source",
        "response source such as live, cached, or offline_response",
    ),
    ("status_code", "HTTP status code"),
    ("status_class", "HTTP status class"),
    ("response_hash", "response SHA-256 hash"),
    ("query_string", "resolved request query string"),
    (
        "request_url",
        "alias for resolved request URL with query string",
    ),
    ("url", "resolved request URL"),
    ("url_with_query", "resolved request URL with query string"),
];

const COVERAGE_RESULT_FIELD_COMPLETIONS: &[(&str, &str)] = &[
    ("status", "TimeSeries coverage status"),
    ("actual_count", "observed TimeSeries row count"),
    ("expected_count", "expected TimeSeries row count"),
    ("missing_count", "missing TimeSeries row count"),
    ("max_gap_hours", "maximum TimeSeries coverage gap in hours"),
    ("complete", "whether the TimeSeries coverage is complete"),
    ("leap_year_policy", "coverage leap-year policy"),
    ("year", "coverage calendar year"),
    ("coverage_year", "alias for coverage calendar year"),
];

const TIME_ALIGNMENT_RESULT_FIELD_COMPLETIONS: &[(&str, &str)] = &[
    (
        "materialized",
        "whether the command emitted any TimeSeries points",
    ),
    ("complete", "whether every target point was materialized"),
    (
        "materialization_status",
        "TimeSeries output materialization status",
    ),
    (
        "materialization_reason",
        "TimeSeries output materialization explanation",
    ),
    (
        "alignment_status",
        "source/reference time-axis alignment status",
    ),
    (
        "step_status",
        "source/reference nominal-step comparison status",
    ),
    ("strategy", "alignment strategy: align or resample"),
    ("method", "sampling method: exact, nearest, or linear"),
    ("source_count", "source TimeSeries point count"),
    ("reference_count", "reference TimeSeries point count"),
    ("target_count", "requested target-axis point count"),
    ("output_count", "materialized output TimeSeries point count"),
    (
        "matched_count",
        "exactly matched source/reference timestamp count",
    ),
    (
        "resample_step",
        "requested regular resample interval in seconds",
    ),
    (
        "tolerance",
        "exact or nearest matching tolerance in seconds",
    ),
];

const DB_CONNECTION_FIELD_COMPLETIONS: &[(&str, &str)] = &[
    (
        "summary",
        "SQLite connection status, table count, row count, and table list",
    ),
    ("tables_written", "written SQLite tables with row counts"),
    ("tables", "alias for written SQLite tables with row counts"),
    ("table_names", "written SQLite table names"),
    ("table_count", "written SQLite table count"),
    ("write_count", "alias for written SQLite table count"),
    ("row_count", "total written SQLite row count"),
    ("rows_written", "alias for total written SQLite row count"),
    ("status", "SQLite connection summary status"),
    ("path", "SQLite database path"),
    ("database", "alias for SQLite database path"),
];
const TABLE_FIELD_COMPLETIONS: &[(&str, &str)] = &[
    ("rows", "table row count"),
    ("row_count", "table row count"),
    ("column_count", "table column count"),
    ("schema_name", "runtime table schema name"),
    ("source_hash", "runtime table source hash"),
];

const SAMPLE_TABLE_FIELD_COMPLETIONS: &[(&str, &str)] = &[
    ("sample_count", "generated sample row count"),
    ("method", "sample generation method"),
    ("generation", "sample generation source label"),
    ("seed", "sample generation seed"),
    ("status", "sample table validation status"),
    ("parameter_count", "sample parameter column count"),
    ("row_hash_count", "sample row hash count"),
    ("row_preview", "sample row preview summary"),
    ("source_hash", "sample table source hash"),
    ("case_id_column", "case identifier column"),
];

const CASE_TABLE_FIELD_COMPLETIONS: &[(&str, &str)] = &[
    ("case_count", "case row count"),
    ("pending_count", "pending case count"),
    ("running_count", "running case count"),
    ("succeeded_count", "succeeded case count"),
    ("failed_count", "failed case count"),
    ("skipped_count", "skipped case count"),
    ("status", "case table aggregate status"),
    ("row_count", "table row count"),
    ("column_count", "table column count"),
    ("schema_name", "runtime table schema name"),
    ("source_hash", "runtime table source hash"),
];

const CASE_OUTPUT_TABLE_FIELD_COMPLETIONS: &[(&str, &str)] = &[
    ("case_count", "case output row count"),
    ("expected_count", "expected case output row count"),
    ("rendered_count", "rendered case output count"),
    ("blocked_count", "blocked case output count"),
    ("output_count", "rendered output path count"),
    ("manifest_count", "render manifest path count"),
    ("status", "case output aggregate status"),
    ("row_count", "table row count"),
    ("column_count", "table column count"),
    ("schema_name", "runtime table schema name"),
    ("source_hash", "runtime table source hash"),
];

const CASE_RUN_RESULT_TABLE_FIELD_COMPLETIONS: &[(&str, &str)] = &[
    ("case_count", "native case run row count"),
    ("ready_count", "case runs ready for native execution"),
    ("succeeded_count", "succeeded native case run count"),
    ("failed_count", "failed native case run count"),
    ("skipped_count", "skipped native case run count"),
    ("waiting_count", "case runs waiting for rendered input"),
    ("blocked_count", "blocked native case run count"),
    ("output_count", "native case result path count"),
    ("manifest_count", "native case run manifest path count"),
    ("runner", "native_expression_runner execution backend"),
    (
        "scheduler",
        "configured sequential or bounded parallel policy",
    ),
    (
        "worker_count",
        "configured workers: 1 sequential or 2 to 64 parallel",
    ),
    (
        "effective_worker_count",
        "workers actually assigned at least one case row",
    ),
    (
        "scheduler_hooks",
        "comma-separated lifecycle events reached by each case",
    ),
    (
        "parallel_policy",
        "bounded_static_partitions or disabled scheduling policy",
    ),
    ("status", "native case run aggregate status"),
    ("row_count", "table row count"),
    ("column_count", "table column count"),
    ("schema_name", "runtime table schema name"),
    ("source_hash", "runtime table source hash"),
];

const CASE_RESULT_COLLECTION_TABLE_FIELD_COMPLETIONS: &[(&str, &str)] = &[
    ("case_count", "case result row count"),
    ("collected_count", "collected case result count"),
    ("missing_count", "missing case result count"),
    ("blocked_count", "blocked case result count"),
    ("output_count", "collected output path count"),
    ("manifest_count", "collected manifest path count"),
    ("status", "case result collection aggregate status"),
    ("row_count", "table row count"),
    ("column_count", "table column count"),
    ("schema_name", "runtime table schema name"),
    ("source_hash", "runtime table source hash"),
];

const MODEL_FIELD_COMPLETIONS: &[(&str, &str)] = &[
    ("status", "model training or prediction readiness status"),
    ("target", "model target column"),
    ("target_quantity", "model target quantity kind"),
    ("target_unit", "model target display unit"),
    ("features", "comma-separated model feature columns"),
    ("feature_count", "model feature column count"),
    ("algorithm", "model training algorithm"),
    ("test_fraction", "model holdout test fraction"),
    ("declared_seed", "seed declared on this model expression"),
    (
        "split_strategy",
        "effective model train/test partition strategy",
    ),
    ("split_seed", "effective model train/test partition seed"),
    ("train_count", "model training row count"),
    ("test_count", "model test or prediction row count"),
    ("rmse", "model root-mean-square error"),
    ("mae", "model mean absolute error"),
    ("r2", "model coefficient of determination"),
    (
        "model_card",
        "model-card text generated for the trained model",
    ),
    ("training_data_hash", "model training data hash"),
    (
        "evaluation_source",
        "held-out evaluation split or table binding",
    ),
    ("evaluation_data_hash", "held-out evaluation row hash"),
    ("model_artifact_hash", "model artifact hash"),
    ("residual_point_count", "model residual point count"),
];

const PREDICTION_TABLE_FIELD_COMPLETIONS: &[(&str, &str)] = &[
    ("case_count", "prediction row count"),
    ("row_count", "prediction table row count"),
    ("column_count", "prediction table column count"),
    ("schema_name", "prediction table schema name"),
    ("source_hash", "prediction table source hash"),
    ("status", "prediction artifact status"),
    ("model", "model binding used for prediction"),
    (
        "prediction_input",
        "input table binding used for prediction",
    ),
    ("target", "predicted target column"),
    ("target_quantity", "predicted target quantity kind"),
    ("target_unit", "predicted target display unit"),
    ("output_column", "prediction output column name"),
    (
        "error_estimate_column",
        "prediction error estimate column name",
    ),
    ("error_estimate_method", "prediction error estimate method"),
    (
        "error_estimate_count",
        "non-missing prediction error estimate count",
    ),
    ("missing_count", "missing prediction output count"),
];

pub fn snapshot_for_path(path: &Path) -> std::io::Result<LspSnapshot> {
    let source = std::fs::read_to_string(path)?;
    let report = check_source(path, &source, &CheckOptions::default());
    Ok(snapshot_from_report_with_source(&report, Some(&source)))
}

pub fn snapshot_for_source(path: &Path, source: &str) -> LspSnapshot {
    let report = check_source(path, source, &CheckOptions::default());
    snapshot_from_report_with_source(&report, Some(source))
}

pub fn snapshot_for_source_with_import_overrides(
    path: &Path,
    source: &str,
    import_overrides: &ImportSourceOverrides,
) -> LspSnapshot {
    let report = check_source_with_import_overrides(
        path,
        source,
        import_overrides,
        &CheckOptions::default(),
    );
    snapshot_from_report_with_source(&report, Some(source))
}

pub fn completion_items_for_path_position(
    path: &Path,
    line: usize,
    character: usize,
) -> std::io::Result<Vec<LspCompletion>> {
    let source = std::fs::read_to_string(path)?;
    Ok(completion_items_for_source_position(
        path, &source, line, character,
    ))
}

pub fn completion_items_for_source_position(
    path: &Path,
    source: &str,
    line: usize,
    character: usize,
) -> Vec<LspCompletion> {
    let report = check_source(path, source, &CheckOptions::default());
    completion_items_at(&report, source, line, character)
}

pub fn completion_items_for_source_position_with_import_overrides(
    path: &Path,
    source: &str,
    line: usize,
    character: usize,
    import_overrides: &ImportSourceOverrides,
) -> Vec<LspCompletion> {
    let report = check_source_with_import_overrides(
        path,
        source,
        import_overrides,
        &CheckOptions::default(),
    );
    completion_items_at(&report, source, line, character)
}

pub fn snapshot_from_report(report: &CheckReport) -> LspSnapshot {
    snapshot_from_report_with_source(report, None)
}

pub fn snapshot_from_report_with_source(report: &CheckReport, source: Option<&str>) -> LspSnapshot {
    let semantic_tokens = source
        .map(|source| semantic_tokens(report, source))
        .unwrap_or_default();
    let mut hovers = hover_items(report, source);
    if let Some(source) = source {
        push_semantic_role_hovers(&mut hovers, source, &semantic_tokens.tokens);
    }
    LspSnapshot {
        diagnostics: report
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic_belongs_to_root_source(diagnostic))
            .map(|diagnostic| lsp_diagnostic(diagnostic, source))
            .collect(),
        validations: review_validation_records(report),
        completions: completion_items(report),
        hovers,
        inlay_hints: source
            .map(|source| inferred_type_inlay_hints(report, source))
            .unwrap_or_default(),
        semantic_tokens,
        document_symbols: source
            .map(|source| document_symbols(report, source))
            .unwrap_or_default(),
        folding_ranges: source.map(folding_ranges).unwrap_or_default(),
    }
}

fn inferred_type_inlay_hints(report: &CheckReport, source: &str) -> Vec<LspInlayHint> {
    let lines = source_lines(source);
    let mut hints = report
        .semantic_program
        .type_infos
        .iter()
        .filter(|info| info.source == TypeInfoSource::Inferred && info.span.is_root_source())
        .filter_map(|info| {
            inferred_type_inlay_hint(
                &lines,
                &info.name,
                &info.quantity_kind,
                &info.display_unit,
                info.span,
                None,
            )
        })
        .collect::<Vec<_>>();
    for function in &report.semantic_program.functions {
        let scope = format!("function `{}`", function.name);
        hints.extend(
            function
                .locals
                .iter()
                .filter(|local| local.status == "typed" && local.span.is_root_source())
                .filter_map(|local| {
                    inferred_type_inlay_hint(
                        &lines,
                        &local.name,
                        &local.quantity_kind,
                        &local.display_unit,
                        local.span,
                        Some(&scope),
                    )
                }),
        );
    }
    for block in &report.semantic_program.where_blocks {
        let scope = block.owner_line.map_or_else(
            || "a `where` block".to_owned(),
            |line| format!("the `where` block for line {line}"),
        );
        hints.extend(
            block
                .bindings
                .iter()
                .filter(|binding| binding.status == "typed" && binding.span.is_root_source())
                .filter_map(|binding| {
                    inferred_type_inlay_hint(
                        &lines,
                        &binding.name,
                        &binding.quantity_kind,
                        &binding.display_unit,
                        binding.span,
                        Some(&scope),
                    )
                }),
        );
    }
    hints.sort();
    hints.dedup();
    hints
}

fn inferred_type_inlay_hint(
    lines: &[&str],
    name: &str,
    quantity_kind: &str,
    display_unit: &str,
    span: SourceSpan,
    scope: Option<&str>,
) -> Option<LspInlayHint> {
    if !span.is_root_source() {
        return None;
    }
    let annotation = inferred_type_annotation(quantity_kind, display_unit)?;
    let line = span.line.checked_sub(1)?;
    let source_line = lines.get(line).copied()?;
    let byte_start = span.column.checked_sub(1)?;
    let byte_length = span.end.checked_sub(span.start)?;
    let byte_end = byte_start.checked_add(byte_length)?;
    if source_line.get(byte_start..byte_end)? != name {
        return None;
    }
    let tooltip = scope.map_or_else(
        || format!("`{name}` is inferred as `{annotation}`."),
        |scope| format!("`{name}` in {scope} is inferred as `{annotation}`."),
    );
    Some(LspInlayHint {
        line,
        character: utf16_len(&source_line[..byte_end]),
        name: name.to_owned(),
        label: format!(": {annotation}"),
        tooltip,
    })
}

fn inferred_type_annotation(quantity_kind: &str, display_unit: &str) -> Option<String> {
    let quantity_kind = quantity_kind.trim();
    if quantity_kind.is_empty()
        || quantity_kind == "-"
        || matches!(
            quantity_kind.to_ascii_lowercase().as_str(),
            "unknown" | "unresolved"
        )
    {
        return None;
    }
    let display_unit = display_unit.trim();
    let registered_quantity = all_quantity_completions().iter().any(|completion| {
        quantity_kind == completion.quantity_kind
            || quantity_kind.ends_with(&format!(" of {}", completion.quantity_kind))
            || quantity_kind.ends_with(&format!("[{}]", completion.quantity_kind))
    });
    if registered_quantity
        && !display_unit.is_empty()
        && display_unit != "-"
        && !display_unit.eq_ignore_ascii_case("unknown")
    {
        Some(format!("{quantity_kind} [{display_unit}]"))
    } else {
        Some(quantity_kind.to_owned())
    }
}

fn diagnostic_belongs_to_root_source(diagnostic: &Diagnostic) -> bool {
    diagnostic
        .source_span
        .is_none_or(SourceSpan::is_root_source)
}

fn lsp_diagnostic(diagnostic: &Diagnostic, source: Option<&str>) -> LspDiagnostic {
    let (start_character, end_character) = diagnostic_character_range(diagnostic, source);
    LspDiagnostic {
        line: diagnostic.line,
        start_character,
        end_character,
        severity: diagnostic.severity.as_str().to_owned(),
        code: diagnostic.code.clone(),
        message: diagnostic.message.clone(),
        help: diagnostic.help.clone(),
    }
}

fn diagnostic_character_range(diagnostic: &Diagnostic, source: Option<&str>) -> (usize, usize) {
    let Some(source) = source else {
        return (0, 1);
    };
    let lines = source_lines(source);
    let line_index = line_index_from_one_based(&lines, diagnostic.line);
    let line = lines.get(line_index).copied().unwrap_or_default();
    let Some((start_byte, end_byte)) = compiler_diagnostic_byte_range(line, diagnostic)
        .or_else(|| diagnostic_byte_range(line, diagnostic))
    else {
        return (0, 1);
    };
    byte_range_to_utf16(line, start_byte, end_byte)
}

fn compiler_diagnostic_byte_range(line: &str, diagnostic: &Diagnostic) -> Option<(usize, usize)> {
    let source_span = diagnostic.source_span?;
    if !source_span.is_root_source() || source_span.line != diagnostic.line {
        return None;
    }
    let start = source_span.column.checked_sub(1)?;
    let length = source_span.end.checked_sub(source_span.start)?;
    let end = start.checked_add(length)?;
    if start >= end || line.get(start..end).is_none() {
        return None;
    }
    Some((start, end))
}

fn diagnostic_byte_range(line: &str, diagnostic: &Diagnostic) -> Option<(usize, usize)> {
    if diagnostic.code.starts_with("E-DIM-ADD-") {
        if let Some(range) = binary_add_sub_operator_range(line) {
            return Some(range);
        }
    }

    if diagnostic.code == "W-NET-FIXTURE-ALIAS" {
        if let Some(range) = option_key_byte_range(line, "fixture") {
            return Some(range);
        }
    }

    if let Some(option_names) = diagnostic_option_names(diagnostic.code.as_str()) {
        if let Some(range) = option_value_byte_range(line, option_names) {
            return Some(range);
        }
    }

    if let Some(range) = format_interpolation_diagnostic_byte_range(line, diagnostic) {
        return Some(range);
    }

    match diagnostic.code.as_str() {
        "E-IO-JSON-FIELD-ACCESS-001" => {
            if let Some(range) = json_read_field_access_diagnostic_byte_range(line, diagnostic) {
                return Some(range);
            }
        }
        "W-NET-RESPONSE-HASH-ALIAS" => {
            if let Some(range) = member_field_byte_range(line, "hash") {
                return Some(range);
            }
        }
        "W-NET-RESPONSE-STATUS-ALIAS" => {
            if let Some(range) = member_field_byte_range(line, "status") {
                return Some(range);
            }
        }
        "W-STATS-SUM-001" => {
            if let Some(range) = sum_function_name_byte_range(line) {
                return Some(range);
            }
        }
        "E-PUBLIC-ANNOTATION-001" => {
            if let Some(range) = find_byte_range(line, "=") {
                return Some(range);
            }
        }
        "E-FS-CONFIRM-001" => {
            if let Some(range) =
                find_byte_range(line, "delete").or_else(|| find_byte_range(line, "move"))
            {
                return Some(range);
            }
        }
        "E-FS-DELETE-001" => {
            if let Some(range) = find_byte_range(line, "delete") {
                return Some(range);
            }
        }
        "E-LOG-LEVEL-001" => {
            if let Some(range) = log_level_byte_range(line) {
                return Some(range);
            }
        }
        "E-NET-INVALID-URL" => {
            if let Some(range) = net_url_literal_byte_range(line) {
                return Some(range);
            }
        }
        _ => {}
    }

    diagnostic_backtick_byte_range(line, diagnostic)
        .or_else(|| first_identifier_byte_range(line))
        .or_else(|| first_token_byte_range(line))
}

fn diagnostic_backtick_byte_range(line: &str, diagnostic: &Diagnostic) -> Option<(usize, usize)> {
    if let Some(range) = backtick_payload_byte_range(line, &diagnostic.message) {
        return Some(range);
    }
    diagnostic
        .help
        .as_ref()
        .and_then(|help| backtick_payload_byte_range(line, help))
}

fn format_interpolation_diagnostic_byte_range(
    line: &str,
    diagnostic: &Diagnostic,
) -> Option<(usize, usize)> {
    match diagnostic.code.as_str() {
        "E-PRINT-FMT-003" | "E-WRITE-FMT-003" => last_backtick_payload(&diagnostic.message)
            .and_then(|payload| {
                format_interpolation_payload_byte_range(
                    line,
                    payload,
                    FormatInterpolationPayload::Unit,
                )
            }),
        "E-PRINT-FMT-004" | "E-WRITE-FMT-004" => first_backtick_payload(&diagnostic.message)
            .and_then(|payload| {
                format_interpolation_payload_byte_range(
                    line,
                    payload,
                    FormatInterpolationPayload::Expression,
                )
            }),
        "E-PRINT-FMT-002" | "E-WRITE-FMT-002" => empty_format_interpolation_byte_range(line),
        "E-PRINT-FMT-001" | "E-WRITE-FMT-001" => unterminated_format_interpolation_byte_range(line),
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum FormatInterpolationPayload {
    Expression,
    Unit,
}

fn format_interpolation_payload_byte_range(
    line: &str,
    payload: &str,
    payload_kind: FormatInterpolationPayload,
) -> Option<(usize, usize)> {
    for (literal_start, literal_end) in string_literal_byte_ranges(line) {
        let content_start = literal_start + '"'.len_utf8();
        let content_end = literal_end.saturating_sub('"'.len_utf8());
        let content = line.get(content_start..content_end)?;
        let mut cursor = 0usize;
        while let Some(open_offset) = content[cursor..].find('{') {
            let open = cursor + open_offset;
            let field_start = open + '{'.len_utf8();
            let Some(close_offset) = content[field_start..].find('}') else {
                break;
            };
            let close = field_start + close_offset;
            let field = &content[field_start..close];
            let field_line_offset = content_start + field_start;
            let range = match payload_kind {
                FormatInterpolationPayload::Expression => {
                    format_expression_range_in_field(field, field_line_offset, payload)
                }
                FormatInterpolationPayload::Unit => {
                    format_unit_range_in_field(field, field_line_offset, payload)
                }
            };
            if let Some(range) = range {
                return Some(range);
            }
            cursor = close + '}'.len_utf8();
        }
    }
    None
}

fn format_expression_range_in_field(
    field: &str,
    field_line_offset: usize,
    payload: &str,
) -> Option<(usize, usize)> {
    let expression_end = field.find(':').unwrap_or(field.len());
    let expression = &field[..expression_end];
    let (start, end, text) = trimmed_range(expression, field_line_offset)?;
    (text == payload).then_some((start, end))
}

fn format_unit_range_in_field(
    field: &str,
    field_line_offset: usize,
    payload: &str,
) -> Option<(usize, usize)> {
    let colon = field.find(':')?;
    let spec_start = colon + ':'.len_utf8();
    let spec = &field[spec_start..];
    let mut cursor = leading_whitespace_len(spec);
    let after_leading = &spec[cursor..];
    if let Some(after_dot) = after_leading.strip_prefix('.') {
        cursor += '.'.len_utf8();
        cursor += after_dot
            .chars()
            .take_while(|character| character.is_ascii_digit())
            .map(char::len_utf8)
            .sum::<usize>();
    }
    let unit = &spec[cursor..];
    let (start, end, text) = trimmed_range(unit, field_line_offset + spec_start + cursor)?;
    (text == payload).then_some((start, end))
}

fn empty_format_interpolation_byte_range(line: &str) -> Option<(usize, usize)> {
    for (literal_start, literal_end) in string_literal_byte_ranges(line) {
        let content_start = literal_start + '"'.len_utf8();
        let content_end = literal_end.saturating_sub('"'.len_utf8());
        let content = line.get(content_start..content_end)?;
        let mut cursor = 0usize;
        while let Some(open_offset) = content[cursor..].find('{') {
            let open = cursor + open_offset;
            let field_start = open + '{'.len_utf8();
            let Some(close_offset) = content[field_start..].find('}') else {
                break;
            };
            let close = field_start + close_offset;
            if content[field_start..close].trim().is_empty() {
                let start = content_start + open;
                return Some((start, content_start + close + '}'.len_utf8()));
            }
            cursor = close + '}'.len_utf8();
        }
    }
    None
}

fn unterminated_format_interpolation_byte_range(line: &str) -> Option<(usize, usize)> {
    for (literal_start, literal_end) in string_literal_byte_ranges(line) {
        let content_start = literal_start + '"'.len_utf8();
        let content_end = literal_end.saturating_sub('"'.len_utf8());
        let content = line.get(content_start..content_end)?;
        let mut cursor = 0usize;
        while let Some(open_offset) = content[cursor..].find('{') {
            let open = cursor + open_offset;
            let field_start = open + '{'.len_utf8();
            let Some(close_offset) = content[field_start..].find('}') else {
                let start = content_start + open;
                return Some((start, start + '{'.len_utf8()));
            };
            cursor = field_start + close_offset + '}'.len_utf8();
        }
    }
    None
}

fn string_literal_byte_ranges(line: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut cursor = 0usize;
    while cursor < line.len() {
        let Some(relative_quote) = line[cursor..].find('"') else {
            break;
        };
        let quote = cursor + relative_quote;
        let Some((start, end)) = string_literal_byte_range_at(line, quote) else {
            break;
        };
        ranges.push((start, end));
        cursor = end;
    }
    ranges
}

fn trimmed_range(value: &str, line_offset: usize) -> Option<(usize, usize, &str)> {
    let leading = leading_whitespace_len(value);
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    let start = line_offset + leading;
    Some((start, start + trimmed.len(), trimmed))
}

fn leading_whitespace_len(value: &str) -> usize {
    value
        .chars()
        .take_while(|character| character.is_whitespace())
        .map(char::len_utf8)
        .sum()
}

fn first_backtick_payload(text: &str) -> Option<&str> {
    let open = text.find('`')?;
    let payload_start = open + '`'.len_utf8();
    let after_open = &text[payload_start..];
    let close = after_open.find('`')?;
    Some(&after_open[..close])
}

fn last_backtick_payload(text: &str) -> Option<&str> {
    let mut rest = text;
    let mut last = None;
    loop {
        let Some(open) = rest.find('`') else {
            return last;
        };
        let payload_start = open + '`'.len_utf8();
        let after_open = &rest[payload_start..];
        let Some(close) = after_open.find('`') else {
            return last;
        };
        last = Some(&after_open[..close]);
        rest = &after_open[close + '`'.len_utf8()..];
    }
}

fn backtick_payload_byte_range(line: &str, text: &str) -> Option<(usize, usize)> {
    let mut rest = text;
    loop {
        let open = rest.find('`')?;
        let payload_start = open + '`'.len_utf8();
        let after_open = &rest[payload_start..];
        let close = after_open.find('`')?;
        let payload = &after_open[..close];
        if let Some(range) = find_byte_range(line, payload) {
            return Some(range);
        }
        rest = &after_open[close + '`'.len_utf8()..];
    }
}

fn json_read_field_access_diagnostic_byte_range(
    line: &str,
    diagnostic: &Diagnostic,
) -> Option<(usize, usize)> {
    let mut rest = diagnostic.message.as_str();
    loop {
        let open = rest.find('`')?;
        let payload_start = open + '`'.len_utf8();
        let after_open = &rest[payload_start..];
        let close = after_open.find('`')?;
        let payload = &after_open[..close];
        if let Some((binding, field)) = payload.split_once('.') {
            let binding = binding.trim();
            let field = field.trim();
            if is_identifier(binding) && is_identifier(field) {
                let access = format!("{binding}.{field}");
                if let Some(range) = find_member_access_byte_range(line, &access) {
                    return Some(range);
                }
            }
        }
        rest = &after_open[close + '`'.len_utf8()..];
    }
}

fn find_member_access_byte_range(line: &str, access: &str) -> Option<(usize, usize)> {
    let code_end = comment_start(line).unwrap_or(line.len());
    let code = &line[..code_end];
    let mut search_start = 0usize;
    while search_start < code.len() {
        let Some(relative_start) = code[search_start..].find(access) else {
            break;
        };
        let start = search_start + relative_start;
        let end = start + access.len();
        if is_identifier_boundary(code, start, end) {
            return Some((start, end));
        }
        search_start = end;
    }
    None
}

fn member_field_byte_range(line: &str, field: &str) -> Option<(usize, usize)> {
    let code_end = comment_start(line).unwrap_or(line.len());
    let code = &line[..code_end];
    let needle = format!(".{field}");
    let mut search_start = 0usize;
    while search_start < code.len() {
        let Some(relative_start) = code[search_start..].find(&needle) else {
            break;
        };
        let dot_start = search_start + relative_start;
        let field_start = dot_start + '.'.len_utf8();
        let field_end = field_start + field.len();
        let bytes = code.as_bytes();
        if dot_start > 0
            && is_ident_byte(bytes[dot_start - 1])
            && (field_end >= bytes.len() || !is_ident_byte(bytes[field_end]))
        {
            return Some((field_start, field_end));
        }
        search_start = field_end;
    }
    None
}

fn net_url_literal_byte_range(line: &str) -> Option<(usize, usize)> {
    let code_end = comment_start(line).unwrap_or(line.len());
    let code = &line[..code_end];
    call_string_argument_byte_range(code, "url").or_else(|| first_string_literal_byte_range(code))
}

fn call_string_argument_byte_range(line: &str, function_name: &str) -> Option<(usize, usize)> {
    let mut search_start = 0usize;
    while search_start < line.len() {
        let Some(relative_start) = line[search_start..].find(function_name) else {
            break;
        };
        let start = search_start + relative_start;
        let after_name = start + function_name.len();
        if is_identifier_boundary(line, start, after_name) {
            let mut cursor = after_name;
            while cursor < line.len() && line.as_bytes()[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            if line.as_bytes().get(cursor) == Some(&b'(') {
                cursor += 1;
                while cursor < line.len() && line.as_bytes()[cursor].is_ascii_whitespace() {
                    cursor += 1;
                }
                if let Some(range) = string_literal_byte_range_at(line, cursor) {
                    return Some(range);
                }
            }
        }
        search_start = after_name;
    }
    None
}

fn first_string_literal_byte_range(line: &str) -> Option<(usize, usize)> {
    let quote = line.find('"')?;
    string_literal_byte_range_at(line, quote)
}

fn string_literal_byte_range_at(line: &str, quote_start: usize) -> Option<(usize, usize)> {
    if line.as_bytes().get(quote_start) != Some(&b'"') {
        return None;
    }
    let mut escaped = false;
    for (relative_index, character) in line[quote_start + 1..].char_indices() {
        let index = quote_start + 1 + relative_index;
        if escaped {
            escaped = false;
            continue;
        }
        match character {
            '\\' => escaped = true,
            '"' => return Some((quote_start, index + '"'.len_utf8())),
            _ => {}
        }
    }
    None
}

fn binary_add_sub_operator_range(line: &str) -> Option<(usize, usize)> {
    let search_start = line
        .find('=')
        .map(|index| index + '='.len_utf8())
        .unwrap_or(0);
    for (relative_index, character) in line[search_start..].char_indices() {
        if character != '+' && character != '-' {
            continue;
        }
        let index = search_start + relative_index;
        let previous = line[..index]
            .chars()
            .rev()
            .find(|candidate| !candidate.is_whitespace());
        let next = line[index + character.len_utf8()..]
            .chars()
            .find(|candidate| !candidate.is_whitespace());
        let Some(previous) = previous else {
            continue;
        };
        let Some(next) = next else {
            continue;
        };
        if matches!(
            previous,
            '=' | '(' | '[' | '{' | ',' | '+' | '-' | '*' | '/' | ':'
        ) {
            continue;
        }
        if matches!(next, ')' | ']' | '}' | ',' | '+' | '-' | '*' | '/') {
            continue;
        }
        return Some((index, index + character.len_utf8()));
    }
    None
}

fn sum_function_name_byte_range(line: &str) -> Option<(usize, usize)> {
    let code_end = comment_start(line).unwrap_or(line.len());
    let code = &line[..code_end];
    let mut search_start = 0usize;
    while search_start < code.len() {
        let Some(relative_start) = code[search_start..].find("sum") else {
            break;
        };
        let start = search_start + relative_start;
        let after_name = start + "sum".len();
        if is_identifier_boundary(code, start, after_name) {
            let whitespace = code[after_name..]
                .chars()
                .take_while(|character| character.is_whitespace())
                .map(char::len_utf8)
                .sum::<usize>();
            if code.as_bytes().get(after_name + whitespace) == Some(&b'(') {
                return Some((start, after_name));
            }
        }
        search_start = after_name;
    }
    None
}

fn diagnostic_option_names(code: &str) -> Option<&'static [&'static str]> {
    match code {
        "E-NET-RETRY-POLICY" | "E-PROCESS-RETRY-POLICY" => Some(&["retry"]),
        "E-NET-TIMEOUT" | "E-PROCESS-TIMEOUT" => Some(&["timeout"]),
        "E-NET-BODY-SIZE-LIMIT" => Some(&["body_size_limit", "response_body_limit"]),
        "E-NET-BODY-METHOD" | "E-NET-BODY-POLICY" => Some(&["body"]),
        "E-PROCESS-ALLOW-FAILURE" => Some(&["allow_failure"]),
        "E-PROCESS-CWD-001" => Some(&["cwd"]),
        "E-PROCESS-ENV-001" => Some(&["env"]),
        "E-SAMPLING-COUNT-INVALID" => Some(&["count"]),
        "E-SAMPLING-SEED-INVALID" => Some(&["seed"]),
        "E-TIMESERIES-FILL-METHOD" => Some(&["method"]),
        "E-TIMESERIES-FILL-STEP" | "E-TIMESERIES-FILL-STEP-CONFLICT" => {
            Some(&["expected_step", "step"])
        }
        "E-TIMESERIES-FILL-MAX-GAP" => Some(&["max_gap"]),
        "E-ML-ARGS-001" => Some(&[
            "target",
            "y",
            "features",
            "x",
            "test",
            "test_fraction",
            "hidden",
            "layers",
            "epochs",
        ]),
        "E-ML-ARGS-002" => Some(&[
            "test",
            "test_fraction",
            "seed",
            "hidden",
            "layers",
            "epochs",
        ]),
        "E-ML-ARGS-003" => Some(&["algorithm"]),
        "E-CACHE-KEY-NONDETERMINISTIC" => Some(&["cache_key"]),
        "E-CACHE-DIR" => Some(&["cache_dir"]),
        "E-CACHE-TTL" => Some(&["cache_ttl"]),
        "E-SIM-TIMESTEP-INVALID" | "E-SOLVE-TIMESTEP-INVALID" => Some(&["timestep"]),
        "E-SIM-DURATION-INVALID" | "E-SOLVE-DURATION-INVALID" => Some(&["duration"]),
        "E-SIM-TOLERANCE-INVALID" | "E-SOLVE-TOLERANCE-INVALID" => Some(&["tolerance"]),
        "E-SIM-SOLVER-UNSUPPORTED" | "E-SOLVE-SOLVER-UNSUPPORTED" => Some(&["solver"]),
        "E-SOLVE-RELAXATION-INVALID" => Some(&["relaxation"]),
        "E-SOLVE-FD-STEP-INVALID" => Some(&["finite_difference_step"]),
        "E-SOLVE-DAMPING-INVALID" => Some(&["damping"]),
        "E-SOLVE-CONSISTENCY-TOLERANCE-INVALID" => Some(&["consistency_tolerance"]),
        "E-SOLVE-MAX-ITER-INVALID" => Some(&["max_iter"]),
        "E-SOLVE-LINE-SEARCH-STEPS-INVALID" => Some(&["line_search_steps"]),
        "E-SOLVE-INITIAL-INVALID" => Some(&["initial", "initial_derivative", "initial_algebraic"]),
        "E-SOLVE-VARIABLE-SCALE-INVALID" => Some(&["variable_scale", "variable_scales"]),
        "E-SOLVE-MASS-MATRIX-INVALID" => Some(&["mass_matrix"]),
        "E-SOLVE-JACOBIAN-UNSUPPORTED" => Some(&["jacobian"]),
        "E-SOLVE-ALGEBRAIC-INITIALIZATION-UNSUPPORTED" => Some(&["algebraic_initialization"]),
        _ => None,
    }
}

fn option_key_byte_range(line: &str, option_name: &str) -> Option<(usize, usize)> {
    let indent_len = line_indent_len(line);
    let rest = &line[indent_len..];
    let after_name = rest.strip_prefix(option_name)?;
    if !after_name
        .chars()
        .next()
        .is_some_and(|character| character.is_whitespace() || character == '=')
    {
        return None;
    }
    let equals_offset = after_name.find('=')?;
    if !after_name[..equals_offset].trim().is_empty() {
        return None;
    }
    Some((indent_len, indent_len + option_name.len()))
}

fn option_value_byte_range(line: &str, option_names: &[&str]) -> Option<(usize, usize)> {
    let indent_len = line_indent_len(line);
    let rest = &line[indent_len..];
    for option_name in option_names {
        let Some(after_name) = rest.strip_prefix(option_name) else {
            continue;
        };
        if !after_name
            .chars()
            .next()
            .is_some_and(|character| character.is_whitespace() || character == '=')
        {
            continue;
        }
        let equals_offset = after_name.find('=')?;
        if !after_name[..equals_offset].trim().is_empty() {
            continue;
        }
        let raw_value_start = indent_len + option_name.len() + equals_offset + 1;
        let value_start = raw_value_start
            + line[raw_value_start..]
                .chars()
                .take_while(|character| character.is_whitespace())
                .map(char::len_utf8)
                .sum::<usize>();
        let comment_start = line[value_start..]
            .find('#')
            .map(|offset| value_start + offset)
            .unwrap_or(line.len());
        let value_end = value_start + line[value_start..comment_start].trim_end().len();
        if value_end > value_start {
            return Some((value_start, value_end));
        }
    }
    None
}

fn log_level_byte_range(line: &str) -> Option<(usize, usize)> {
    let start = line_indent_len(line);
    let rest = &line[start..];
    let after_log = rest.strip_prefix("log")?;
    if !after_log.chars().next().is_some_and(char::is_whitespace) {
        return None;
    }
    let after_log_start = start + "log".len();
    let level_start = after_log_start
        + line[after_log_start..]
            .chars()
            .take_while(|character| character.is_whitespace())
            .map(char::len_utf8)
            .sum::<usize>();
    let first = line[level_start..].chars().next()?;
    if first == '"' || first == '#' {
        return Some((start, after_log_start));
    }
    let level_end = level_start
        + line[level_start..]
            .chars()
            .take_while(|character| !character.is_whitespace() && *character != '#')
            .map(char::len_utf8)
            .sum::<usize>();
    (level_end > level_start).then_some((level_start, level_end))
}

fn line_indent_len(line: &str) -> usize {
    line.char_indices()
        .find_map(|(index, character)| (!character.is_whitespace()).then_some(index))
        .unwrap_or(line.len())
}

fn find_byte_range(line: &str, needle: &str) -> Option<(usize, usize)> {
    if needle.is_empty() {
        return None;
    }
    line.find(needle).map(|start| (start, start + needle.len()))
}

fn first_identifier_byte_range(line: &str) -> Option<(usize, usize)> {
    let mut start = None;
    for (index, character) in line.char_indices() {
        let byte = character as u32;
        let is_ascii = byte <= u8::MAX as u32;
        let is_identifier_start = is_ascii && is_ident_start(byte as u8);
        let is_identifier_byte = is_ascii && is_ident_byte(byte as u8);
        match (start, is_identifier_start, is_identifier_byte) {
            (None, true, _) => start = Some(index),
            (Some(start_index), _, false) => return Some((start_index, index)),
            _ => {}
        }
    }
    start.map(|start| (start, line.len()))
}

fn first_token_byte_range(line: &str) -> Option<(usize, usize)> {
    let (start, _) = line
        .char_indices()
        .find(|(_, character)| !character.is_whitespace())?;
    let end = line[start..]
        .char_indices()
        .skip(1)
        .find(|(_, character)| character.is_whitespace())
        .map(|(index, _)| start + index)
        .unwrap_or(line.len());
    Some((start, end))
}

fn byte_range_to_utf16(line: &str, start_byte: usize, end_byte: usize) -> (usize, usize) {
    let start_character = utf16_len(&line[..start_byte]);
    let mut end_character = utf16_len(&line[..end_byte]);
    if end_character <= start_character {
        end_character = start_character + 1;
    }
    (start_character, end_character)
}

pub fn snapshot_json(snapshot: &LspSnapshot) -> Value {
    json!({
        "format": LSP_SNAPSHOT_FORMAT,
        "diagnostics": snapshot.diagnostics.iter().map(diagnostic_json).collect::<Vec<_>>(),
        "validations": snapshot.validations.iter().map(ReviewValidationRecord::to_json_value).collect::<Vec<_>>(),
        "completions": snapshot.completions.iter().map(completion_json).collect::<Vec<_>>(),
        "hovers": snapshot.hovers.iter().map(hover_json).collect::<Vec<_>>(),
        "inlay_hints": snapshot.inlay_hints.iter().map(inlay_hint_lsp_json).collect::<Vec<_>>(),
        "semantic_tokens": semantic_tokens_json(&snapshot.semantic_tokens),
        "document_symbols": snapshot.document_symbols.iter().map(document_symbol_json).collect::<Vec<_>>(),
        "folding_ranges": snapshot.folding_ranges.iter().map(folding_range_json).collect::<Vec<_>>(),
    })
}

pub fn editor_metadata_json() -> Value {
    let completions = editor_completion_items();
    let completion_values = completions
        .iter()
        .map(editor_completion_json)
        .collect::<Vec<_>>();
    json!({
        "format": LSP_EDITOR_METADATA_FORMAT,
        "semantic_token_legend": semantic_legend_json(&semantic_legend()),
        "syntax_catalog": editor_syntax_catalog_json(),
        "completion_items_count": completions.len(),
        "completion_items": completion_values,
    })
}

pub fn editor_syntax_catalog_json() -> Value {
    let constants = editor_constant_keywords();
    let builtin_signatures = builtin_function_signatures();
    let workflow_builtins = WORKFLOW_BUILTIN_KEYWORDS
        .iter()
        .copied()
        .chain(DIMENSIONLESS_MATH_FUNCTIONS.iter().copied())
        .collect::<Vec<_>>();
    let workflow_builtin_groups = EDITOR_WORKFLOW_BUILTIN_GROUPS
        .iter()
        .copied()
        .collect::<BTreeMap<_, _>>();
    json!({
        "keywords": COMPLETION_KEYWORDS,
        "constants": constants,
        "workflow_status_literals": WORKFLOW_STATUS_LITERAL_KEYWORDS,
        "operator_words": EDITOR_OPERATOR_WORD_KEYWORDS,
        "legacy_unit_aliases": EDITOR_LEGACY_UNIT_ALIASES,
        "keyword_groups": {
            "import": EDITOR_IMPORT_KEYWORDS,
            "deprecated": EDITOR_DEPRECATED_KEYWORDS,
            "declaration": EDITOR_DECLARATION_KEYWORDS,
            "function": EDITOR_FUNCTION_KEYWORDS,
            "test": EDITOR_TEST_KEYWORDS,
            "block": EDITOR_BLOCK_KEYWORDS,
            "modifier": EDITOR_MODIFIER_KEYWORDS,
            "report": EDITOR_REPORT_KEYWORDS,
            "validation": EDITOR_VALIDATION_KEYWORDS,
            "side_effect": EDITOR_SIDE_EFFECT_KEYWORDS,
            "external_boundary": EDITOR_EXTERNAL_BOUNDARY_KEYWORDS,
            "solver": EDITOR_SOLVER_KEYWORDS,
            "workflow": EDITOR_WORKFLOW_KEYWORDS,
        },
        "workflow_builtins": workflow_builtins,
        "percentile_statistic_pattern": PERCENTILE_STATISTIC_PATTERN,
        "workflow_builtin_groups": workflow_builtin_groups,
        "hyphenated_workflow_builtins": HYPHENATED_WORKFLOW_BUILTIN_KEYWORDS,
        "legacy_workflow_builtin_aliases": EDITOR_LEGACY_WORKFLOW_BUILTIN_ALIASES,
        "legacy_workflow_option_aliases": EDITOR_LEGACY_WORKFLOW_OPTION_ALIASES,
        "builtin_function_signatures_count": builtin_signatures.len(),
        "builtin_function_signatures": builtin_signatures
            .iter()
            .map(builtin_function_signature_metadata_json)
            .collect::<Vec<_>>(),
        "uncertainty_argument_aliases": UNCERTAINTY_ARGUMENT_ALIASES
            .iter()
            .map(|item| json!({
                "alias": item.alias,
                "canonical": item.canonical,
                "calls": item.calls,
            }))
            .collect::<Vec<_>>(),
        "workflow_options": WORKFLOW_OPTION_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "http_response_fields": HTTP_RESPONSE_FIELD_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "coverage_result_fields": COVERAGE_RESULT_FIELD_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "time_alignment_result_fields": TIME_ALIGNMENT_RESULT_FIELD_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "table_fields": TABLE_FIELD_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "sample_table_fields": SAMPLE_TABLE_FIELD_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "db_connection_fields": DB_CONNECTION_FIELD_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "case_table_fields": CASE_TABLE_FIELD_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "case_output_table_fields": CASE_OUTPUT_TABLE_FIELD_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "case_run_result_table_fields": CASE_RUN_RESULT_TABLE_FIELD_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "case_result_collection_table_fields": CASE_RESULT_COLLECTION_TABLE_FIELD_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "model_fields": MODEL_FIELD_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "prediction_table_fields": PREDICTION_TABLE_FIELD_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
            }))
            .collect::<Vec<_>>(),
        "public_types": PUBLIC_TYPE_COMPLETIONS
            .iter()
            .map(|(label, detail)| json!({
                "label": label,
                "detail": detail,
                "base": public_type_completion_base(label),
            }))
            .collect::<Vec<_>>(),
        "quantities": all_quantity_completions()
            .iter()
            .map(|quantity| json!({
                "label": quantity.quantity_kind,
                "canonical_unit": quantity.canonical_unit,
                "dimension": quantity.dimension,
                "detail": quantity.description,
            }))
            .collect::<Vec<_>>(),
        "units": all_unit_infos()
            .iter()
            .map(|unit| json!({
                "label": unit.symbol,
                "canonical_unit": unit.canonical_unit,
                "quantity_hint": unit.quantity_hint,
                "dimension": unit.dimension,
            }))
            .collect::<Vec<_>>(),
    })
}

fn builtin_function_signature_metadata_json(signature: &BuiltinFunctionSignature) -> Value {
    json!({
        "owner": signature.owner,
        "status": signature.status,
        "status_label": signature.status_label,
        "documentation": signature.documentation,
        "name": signature.name,
        "label": signature.label,
        "parameters": signature
            .parameters
            .iter()
            .map(|parameter| json!({
                "name": parameter.name,
                "label": parameter.label,
                "type": parameter.type_name,
                "optional": parameter.optional,
            }))
            .collect::<Vec<_>>(),
        "return_type": signature.return_type,
        "return_display_unit": signature.return_display_unit,
    })
}

fn editor_constant_keywords() -> Vec<&'static str> {
    let mut constants = LANGUAGE_CONSTANT_KEYWORDS.to_vec();
    constants.extend(EDITOR_CONSTANT_EXTRA_KEYWORDS.iter().copied());
    constants
}

pub fn editor_completion_items() -> Vec<LspCompletion> {
    let report = check_source(
        Path::new("editor-metadata.eng"),
        "",
        &CheckOptions::default(),
    );
    completion_items(&report)
}

pub fn semantic_legend_json(legend: &LspSemanticLegend) -> Value {
    json!({
        "token_types": legend.token_types,
        "token_modifiers": legend.token_modifiers,
    })
}

pub fn semantic_legend() -> LspSemanticLegend {
    LspSemanticLegend {
        token_types: SEMANTIC_TOKEN_TYPES
            .iter()
            .map(|token_type| (*token_type).to_owned())
            .collect(),
        token_modifiers: SEMANTIC_TOKEN_MODIFIERS
            .iter()
            .map(|modifier| (*modifier).to_owned())
            .collect(),
    }
}

pub fn semantic_tokens_json(tokens: &LspSemanticTokens) -> Value {
    json!({
        "legend": semantic_legend_json(&tokens.legend),
        "tokens": tokens.tokens.iter().map(semantic_token_json).collect::<Vec<_>>(),
    })
}

pub fn semantic_token_json(token: &LspSemanticToken) -> Value {
    json!({
        "line": token.line,
        "start": token.start,
        "length": token.length,
        "type": token.token_type,
        "modifiers": token.modifiers,
    })
}

pub fn semantic_tokens_lsp_json(tokens: &LspSemanticTokens) -> Value {
    json!({ "data": semantic_tokens_lsp_data(tokens) })
}

pub fn semantic_tokens_lsp_data(tokens: &LspSemanticTokens) -> Vec<usize> {
    let mut data = Vec::new();
    let mut previous_line = 0usize;
    let mut previous_start = 0usize;

    for token in &tokens.tokens {
        let Some(token_type_index) = semantic_token_type_index(&token.token_type) else {
            continue;
        };
        let delta_line = token.line.saturating_sub(previous_line);
        let delta_start = if delta_line == 0 {
            token.start.saturating_sub(previous_start)
        } else {
            token.start
        };
        data.push(delta_line);
        data.push(delta_start);
        data.push(token.length);
        data.push(token_type_index);
        data.push(semantic_token_modifier_bits(&token.modifiers));
        previous_line = token.line;
        previous_start = token.start;
    }

    data
}

pub fn document_symbols_lsp_json(symbols: &[LspDocumentSymbol]) -> Value {
    json!(symbols.iter().map(document_symbol_json).collect::<Vec<_>>())
}

pub fn document_symbol_json(symbol: &LspDocumentSymbol) -> Value {
    json!({
        "name": symbol.name,
        "detail": symbol.detail,
        "kind": symbol.kind,
        "range": {
            "start": { "line": symbol.line, "character": symbol.character },
            "end": { "line": symbol.end_line, "character": symbol.end_character }
        },
        "selectionRange": {
            "start": { "line": symbol.selection_line, "character": symbol.selection_character },
            "end": {
                "line": symbol.selection_end_line,
                "character": symbol.selection_end_character
            }
        },
        "children": symbol.children.iter().map(document_symbol_json).collect::<Vec<_>>(),
    })
}

pub fn folding_ranges_lsp_json(ranges: &[LspFoldingRange]) -> Value {
    json!(ranges.iter().map(folding_range_json).collect::<Vec<_>>())
}

pub fn folding_range_json(range: &LspFoldingRange) -> Value {
    match &range.kind {
        Some(kind) => json!({
            "startLine": range.start_line,
            "endLine": range.end_line,
            "kind": kind,
        }),
        None => json!({
            "startLine": range.start_line,
            "endLine": range.end_line,
        }),
    }
}

fn semantic_token_type_index(token_type: &str) -> Option<usize> {
    SEMANTIC_TOKEN_TYPES
        .iter()
        .position(|candidate| *candidate == token_type)
}

fn semantic_token_modifier_bits(modifiers: &[String]) -> usize {
    debug_assert!(SEMANTIC_TOKEN_MODIFIERS.len() <= MAX_LSP_SEMANTIC_TOKEN_MODIFIERS);
    let mut bits = 0usize;
    for modifier in modifiers {
        if let Some(index) = SEMANTIC_TOKEN_MODIFIERS
            .iter()
            .position(|candidate| *candidate == modifier)
        {
            bits |= 1usize << index;
        }
    }
    bits
}

fn semantic_tokens(report: &CheckReport, source: &str) -> LspSemanticTokens {
    let mut builder = SemanticTokenBuilder::new(source);
    builder.add_lexical_tokens();
    let program = &report.semantic_program;

    for import in &program.imports {
        let modifiers = stdlib_import_semantic_modifiers(&import.target);
        builder.push_atomic_named_span(import.span, &import.target, "namespace", &modifiers);
    }

    for constant in &program.consts {
        if !constant.span.is_root_source() {
            continue;
        }
        builder.push_named_span(
            constant.span,
            &constant.name,
            "variable",
            &["declaration", "readonly"],
        );
        builder.push_type_identifiers_within_span(
            constant.type_span,
            &constant.type_name,
            &semantic_modifiers_for_quantity(&constant.quantity_kind),
        );
        if let (Some(unit), Some(unit_span)) = (&constant.unit, constant.unit_span) {
            builder.push_atomic_named_span(unit_span, unit, "type", &["unit"]);
        }
    }

    for binding in &program.typed_bindings {
        if !binding.span.is_root_source()
            || is_structural_non_variable_declaration(program, binding.line, &binding.name)
        {
            continue;
        }
        let mut modifiers = semantic_modifiers_for_quantity(&binding.semantic_type.quantity_kind);
        modifiers.push("declaration");
        builder.push_named_span(binding.span, &binding.name, "variable", &modifiers);
    }

    for hover in &program.hover_hints {
        if !hover.span.is_root_source()
            || is_structural_non_variable_declaration(program, hover.line, &hover.name)
        {
            continue;
        }
        let mut modifiers = semantic_modifiers_for_quantity(&hover.quantity_kind);
        if hover.detail.starts_with("importable const") {
            modifiers.push("readonly");
            modifiers.push("defaultLibrary");
        }
        builder.push_named_span(hover.span, &hover.name, "variable", &modifiers);
    }

    for function in &program.functions {
        if !function.span.is_root_source() {
            continue;
        }
        builder.push_named_span(
            function.span,
            &function.name,
            "function",
            &["declaration", "definition"],
        );
        for parameter in &function.parameters {
            builder.push_named_span(
                parameter.span,
                &parameter.name,
                "parameter",
                &["declaration"],
            );
            builder.push_type_identifiers_within_span(
                parameter.type_span,
                &parameter.quantity_kind,
                &semantic_modifiers_for_quantity(&parameter.quantity_kind),
            );
            if let (Some(unit), Some(unit_span)) = (&parameter.unit, parameter.unit_span) {
                builder.push_atomic_named_span(unit_span, unit, "type", &["unit"]);
            }
        }
        builder.push_type_identifiers_within_span(
            function.return_type_span,
            &function.return_quantity_kind,
            &semantic_modifiers_for_quantity(&function.return_quantity_kind),
        );
        if let (Some(unit), Some(unit_span)) = (&function.return_unit, function.return_unit_span) {
            builder.push_atomic_named_span(unit_span, unit, "type", &["unit"]);
        }
        for local in &function.locals {
            builder.push_named_span(
                local.span,
                &local.name,
                "variable",
                &["declaration", "local"],
            );
        }
    }
    add_function_scoped_symbol_semantic_tokens(&program.functions, &mut builder);

    for schema in &program.schemas {
        if !schema.span.is_root_source() {
            continue;
        }
        builder.push_named_span(schema.span, &schema.name, "class", &["declaration"]);
        for column in &schema.columns {
            builder.push_named_span(column.span, &column.name, "property", &["declaration"]);
            builder.push_type_identifiers_within_span(
                column.type_span,
                &column.type_name,
                &["quantity"],
            );
            if let (Some(unit), Some(unit_span)) = (&column.unit, column.unit_span) {
                builder.push_atomic_named_span(unit_span, unit, "type", &["unit"]);
            }
        }
        for constraint in &schema.constraints {
            builder.push_keywords_on_line(
                constraint.line,
                &["between", "monotonic", "is", "none", "and", "or"],
                &["validation"],
            );
            let Some(plan) = constraint.execution_plan.as_ref() else {
                continue;
            };
            builder.push_atomic_named_span(
                plan.target_span(),
                plan.target(),
                "property",
                &["validation"],
            );
            for value in [plan.lower_bound(), plan.upper_bound(), plan.threshold()]
                .into_iter()
                .flatten()
            {
                if let (Some(unit), Some(unit_span)) = (&value.unit, value.unit_span) {
                    builder.push_atomic_named_span(
                        unit_span,
                        unit,
                        "type",
                        &["unit", "validation"],
                    );
                }
            }
            if let eng_compiler::SchemaConstraintPlan::Bound { operator_span, .. } = plan {
                builder.push_atomic_named_span(
                    *operator_span,
                    plan.operator()
                        .map(|operator| operator.as_str())
                        .unwrap_or(""),
                    "operator",
                    &["validation"],
                );
            }
        }
        for policy in &schema.missing_policies {
            builder.push_atomic_named_span(
                policy.column_span,
                &policy.column,
                "property",
                &["validation"],
            );
            let Some(plan) = policy.execution_plan.as_ref() else {
                continue;
            };
            builder.push_atomic_named_span(
                plan.method_span(),
                plan.kind(),
                "keyword",
                &["validation"],
            );
            if let Some(max_gap) = plan.max_gap() {
                builder.push_atomic_named_span(
                    max_gap.key_span,
                    "max_gap",
                    "property",
                    &["validation"],
                );
                builder.push_atomic_named_span(
                    max_gap.unit_span,
                    &max_gap.unit,
                    "type",
                    &["unit", "validation"],
                );
            }
        }
    }

    for stats in &program.stats_infos {
        builder.push_keywords_on_line(stats.line, &["summarize", "by"], &["report"]);
        builder.push_identifier_path_on_line(stats.line, &stats.source, &["report", "timeseries"]);
        for statistic in &stats.statistics {
            for name in summary_statistic_names(statistic) {
                builder.push_on_line(
                    stats.line,
                    name,
                    "function",
                    &["defaultLibrary", "report", "timeseries"],
                );
            }
        }
    }

    for integration in &program.integrations {
        builder.push_keywords_on_line(integration.line, &["over"], &["solver"]);
        builder.push_first_preferred_identifier_path_on_line(
            integration.line,
            &integration.source,
            None,
            &["solver"],
        );
        builder.push_first_preferred_identifier_path_on_line(
            integration.line,
            &integration.over_axis,
            Some("type"),
            &["axis"],
        );
    }

    for promotion in &program.csv_promotions {
        if let Some(span) = promotion.binding_span {
            builder.push_preferred_named_span(
                span,
                &promotion.binding,
                "variable",
                &["declaration"],
            );
        } else {
            builder.push_on_line(
                promotion.line,
                &promotion.binding,
                "variable",
                &["declaration"],
            );
        }
        if let Some(span) = promotion.schema_span {
            builder.push_preferred_named_span(
                span,
                &promotion.schema_name,
                "class",
                &["defaultLibrary"],
            );
        } else {
            builder.push_on_line(
                promotion.line,
                &promotion.schema_name,
                "class",
                &["defaultLibrary"],
            );
        }
        if let (Some(promote_span), Some(format_span), Some(as_span)) = (
            promotion.promote_span,
            promotion.format_span,
            promotion.as_span,
        ) {
            builder.push_preferred_named_span(
                promote_span,
                "promote",
                "keyword",
                &["workflowStep"],
            );
            let format_keyword = if promotion.source_format == "json_records" {
                "json"
            } else {
                promotion.source_format.as_str()
            };
            builder.push_preferred_named_span(
                format_span,
                format_keyword,
                "keyword",
                &["workflowStep"],
            );
            if let Some(records_span) = promotion.records_span {
                builder.push_preferred_named_span(
                    records_span,
                    "records",
                    "keyword",
                    &["workflowStep"],
                );
            }
            builder.push_preferred_named_span(as_span, "as", "keyword", &["workflowStep"]);
        } else {
            builder.push_keywords_on_line(
                promotion.line,
                promotion_source_format_keywords(&promotion.source_format),
                &["workflowStep"],
            );
        }
        add_promotion_source_semantic_tokens(
            &mut builder,
            promotion.line,
            &promotion.source_literal,
            promotion.source_span,
        );
    }

    for promotion in &program.config_promotions {
        if let Some(span) = promotion.binding_span {
            builder.push_preferred_named_span(
                span,
                &promotion.binding,
                "variable",
                &["declaration"],
            );
        } else {
            builder.push_on_line(
                promotion.line,
                &promotion.binding,
                "variable",
                &["declaration"],
            );
        }
        if let Some(span) = promotion.schema_span {
            builder.push_preferred_named_span(
                span,
                &promotion.schema_name,
                "class",
                &["defaultLibrary"],
            );
        } else {
            builder.push_on_line(
                promotion.line,
                &promotion.schema_name,
                "class",
                &["defaultLibrary"],
            );
        }
        if let (Some(promote_span), Some(format_span), Some(as_span)) = (
            promotion.promote_span,
            promotion.format_span,
            promotion.as_span,
        ) {
            builder.push_preferred_named_span(
                promote_span,
                "promote",
                "keyword",
                &["workflowStep"],
            );
            builder.push_preferred_named_span(
                format_span,
                &promotion.format,
                "keyword",
                &["workflowStep"],
            );
            builder.push_preferred_named_span(as_span, "as", "keyword", &["workflowStep"]);
        } else {
            builder.push_keywords_on_line(
                promotion.line,
                config_promotion_format_keywords(&promotion.format),
                &["workflowStep"],
            );
        }
        add_promotion_source_semantic_tokens(
            &mut builder,
            promotion.line,
            &promotion.source_literal,
            promotion.source_span,
        );
    }

    for sample in &program.sample_generations {
        builder.push_named_span(
            sample.binding_span,
            &sample.binding,
            "variable",
            &["declaration", "workflowStep"],
        );
        builder.push_member_fields(
            &sample.binding,
            SAMPLE_TABLE_FIELD_COMPLETIONS,
            &["workflowStep"],
        );
        for distribution in &sample.distributions {
            let modifiers = semantic_modifiers_for_quantity(&distribution.quantity_kind);
            builder.push_named_span(
                distribution.key_span,
                &distribution.name,
                "property",
                &modifiers,
            );
        }
    }

    for run in &program.case_runs {
        builder.push_on_line(
            run.line,
            &run.binding,
            "variable",
            &["declaration", "workflowStep"],
        );
        for output in &run.outputs {
            builder.push_on_line(output.line, &output.name, "property", &["workflowStep"]);
            for column in &output.source_columns {
                if all_unit_infos().iter().any(|unit| unit.symbol == column) {
                    continue;
                }
                builder.push_on_line(output.line, column, "property", &["workflowStep"]);
            }
        }
    }

    for binding in &program.typed_bindings {
        if !binding.span.is_root_source() {
            continue;
        }
        if binding.semantic_type.quantity_kind.starts_with("Table[")
            || binding
                .semantic_type
                .quantity_kind
                .starts_with("TableTransform[")
        {
            builder.push_member_fields(&binding.name, TABLE_FIELD_COMPLETIONS, &["workflowStep"]);
        }
        match binding.semantic_type.quantity_kind.as_str() {
            "CoverageResult" => builder.push_member_fields(
                &binding.name,
                COVERAGE_RESULT_FIELD_COMPLETIONS,
                &["validation", "workflowStep", "timeseries"],
            ),
            "TimeSeriesAlignmentResult" => builder.push_member_fields(
                &binding.name,
                TIME_ALIGNMENT_RESULT_FIELD_COMPLETIONS,
                &["workflowStep", "timeseries"],
            ),
            "Table[Case]" => builder.push_member_fields(
                &binding.name,
                CASE_TABLE_FIELD_COMPLETIONS,
                &["workflowStep"],
            ),
            "Table[CaseOutput]" => builder.push_member_fields(
                &binding.name,
                CASE_OUTPUT_TABLE_FIELD_COMPLETIONS,
                &["workflowStep"],
            ),
            "Table[CaseRunResult]" => builder.push_member_fields(
                &binding.name,
                CASE_RUN_RESULT_TABLE_FIELD_COMPLETIONS,
                &["workflowStep"],
            ),
            "Table[CaseResultCollection]" => builder.push_member_fields(
                &binding.name,
                CASE_RESULT_COLLECTION_TABLE_FIELD_COMPLETIONS,
                &["workflowStep"],
            ),
            "Table[Prediction]" => builder.push_member_fields(
                &binding.name,
                PREDICTION_TABLE_FIELD_COMPLETIONS,
                &["model", "workflowStep"],
            ),
            value if value.starts_with("Model[") => builder.push_member_fields(
                &binding.name,
                MODEL_FIELD_COMPLETIONS,
                &["model", "workflowStep"],
            ),
            "DbConnection" => builder.push_member_fields(
                &binding.name,
                DB_CONNECTION_FIELD_COMPLETIONS,
                &["db", "workflowStep"],
            ),
            _ => {}
        }
    }

    for transform in &program.table_transforms {
        builder.push_on_line(
            transform.line,
            &transform.binding,
            "variable",
            &["declaration", "workflowStep"],
        );
        match transform.operation.as_str() {
            "select" | "derive" => {
                builder.push_keywords_on_line(
                    transform.line,
                    &["column", "columns"],
                    &["workflowStep"],
                );
            }
            "sort" => {
                builder.push_keywords_on_line(transform.line, &["by"], &["workflowStep"]);
            }
            "join" => {
                builder.push_keywords_on_line(transform.line, &["with"], &["workflowStep"]);
            }
            _ => {}
        }
        builder.push_on_line(
            transform.line,
            &transform.source_table,
            "variable",
            &["workflowStep"],
        );
        if let Some(secondary_table) = &transform.secondary_table {
            builder.push_on_line(
                transform.line,
                secondary_table,
                "variable",
                &["workflowStep"],
            );
        }
        for column in &transform.selected_columns {
            builder.push_on_line(column.line, &column.name, "property", &["workflowStep"]);
        }
        for key in &transform.sort_keys {
            builder.push_on_line(key.line, &key.column, "property", &["workflowStep"]);
        }
        for column in &transform.derived_columns {
            builder.push_on_line(
                column.line,
                &column.name,
                "property",
                &["declaration", "workflowStep"],
            );
            for source_column in &column.source_columns {
                if !is_known_unit_symbol(source_column) {
                    builder.push_on_line(column.line, source_column, "property", &["workflowStep"]);
                }
            }
        }
        for predicate in &transform.predicates {
            if let Some(column) = &predicate.column {
                builder.push_on_line(predicate.line, column, "property", &["workflowStep"]);
            }
        }
        for join in &transform.join_keys {
            builder.push_on_line(join.line, &join.left_column, "property", &["workflowStep"]);
            builder.push_on_line(join.line, &join.right_column, "property", &["workflowStep"]);
        }
    }

    for request in &program.net_requests {
        builder.push_on_line(
            request.line,
            &request.binding,
            "variable",
            &["declaration", "external"],
        );
        builder.push_member_fields(
            &request.binding,
            HTTP_RESPONSE_FIELD_COMPLETIONS,
            &["external"],
        );
        add_http_request_semantic_tokens(&mut builder, request.line, &request.method);
    }

    for download in &program.net_downloads {
        add_download_semantic_tokens(&mut builder, download.line);
    }

    for axis in &program.axis_infos {
        builder.push_on_line(axis.line, &axis.axis, "type", &["axis"]);
    }

    for uncertainty in &program.uncertainty_infos {
        builder.push_named_span(
            uncertainty.binding_span,
            &uncertainty.binding,
            "variable",
            &["declaration", "uncertain"],
        );
        if matches!(
            uncertainty.distribution.as_deref(),
            Some("ensemble" | "propagated")
        ) {
            if let (Some(source), Some(source_span)) =
                (&uncertainty.source, uncertainty.source_span)
            {
                builder.push_preferred_identifier_path_span(
                    source_span,
                    source,
                    None,
                    &["uncertain"],
                );
            }
        }
        for argument in &uncertainty.named_arguments {
            let modifiers: &[&str] =
                if uncertainty_argument_alias(&uncertainty.expression, &argument.name).is_some() {
                    &["uncertain", "deprecated"]
                } else {
                    &["uncertain"]
                };
            builder.push_named_span(argument.key_span, &argument.name, "property", modifiers);
            let name = argument.name.to_ascii_lowercase();
            let unquoted_value = argument.value.trim().trim_matches('"');
            if matches!(name.as_str(), "kind" | "distribution" | "method")
                && is_simple_identifier_segment(unquoted_value)
            {
                builder.push_within_span(
                    argument.value_span,
                    unquoted_value,
                    "keyword",
                    &["uncertain"],
                );
            } else if is_simple_identifier_path(&argument.value) {
                builder.push_preferred_identifier_path_span(
                    argument.value_span,
                    &argument.value,
                    None,
                    &["uncertain"],
                );
            }
        }
    }

    for ml in &program.ml_infos {
        builder.push_named_span(
            ml.binding_span,
            &ml.binding,
            "variable",
            &["declaration", "model"],
        );
        builder.push_keywords_on_line(
            ml.line,
            &["from", "on", "using"],
            &["model", "workflowStep"],
        );
        if let Some(source) = &ml.source {
            push_ml_operand_semantic_token(&mut builder, program, ml.line, source, ml.source_span);
        }
        if let Some(input) = &ml.prediction_input {
            push_ml_operand_semantic_token(
                &mut builder,
                program,
                ml.line,
                input,
                ml.prediction_input_span,
            );
        }
        for argument in &ml.arguments {
            let name = argument.name.to_ascii_lowercase();
            if !matches!(
                name.as_str(),
                "target"
                    | "y"
                    | "features"
                    | "x"
                    | "algorithm"
                    | "test"
                    | "test_fraction"
                    | "seed"
                    | "hidden"
                    | "layers"
                    | "epochs"
                    | "split"
            ) {
                continue;
            }
            builder.push_named_span(argument.key_span, &argument.name, "property", &["model"]);
            match name.as_str() {
                "target" | "y" => {
                    builder.push_preferred_identifier_path_span(
                        argument.value_span,
                        &argument.value,
                        Some("property"),
                        &["model"],
                    );
                }
                "features" | "x" => {
                    for feature in &ml.feature_items {
                        builder.push_preferred_identifier_path_span(
                            feature.span,
                            &feature.name,
                            Some("property"),
                            &["model"],
                        );
                    }
                }
                "algorithm" if is_simple_identifier_segment(&argument.value) => {
                    builder.push_within_span(
                        argument.value_span,
                        &argument.value,
                        "keyword",
                        &["model"],
                    );
                }
                _ => {}
            }
        }
    }

    for cache in &program.cache_records {
        let modifiers = if cache.owner_kind == "model" {
            ["cache", "model"].as_slice()
        } else {
            ["cache"].as_slice()
        };
        builder.push_on_line(cache.line, &cache.owner_name, "variable", modifiers);
    }

    for system in &program.systems {
        if !system.span.is_root_source() {
            continue;
        }
        builder.push_named_span(
            system.span,
            &system.name,
            "class",
            &["declaration", "solver"],
        );
        for variable in &system.variables {
            if program.state_space_type_blocks.iter().any(|block| {
                block
                    .members
                    .iter()
                    .any(|member| member.line == variable.line && member.name == variable.name)
            }) {
                continue;
            }
            match variable.role.as_str() {
                "state" => builder.push_named_span(
                    variable.span,
                    &variable.name,
                    "variable",
                    &["declaration", "state"],
                ),
                "input" => builder.push_named_span(
                    variable.span,
                    &variable.name,
                    "variable",
                    &["declaration", "input"],
                ),
                "parameter" => builder.push_named_span(
                    variable.span,
                    &variable.name,
                    "parameter",
                    &["declaration", "readonly"],
                ),
                "output" => builder.push_named_span(
                    variable.span,
                    &variable.name,
                    "variable",
                    &["declaration", "output"],
                ),
                _ => builder.push_named_span(
                    variable.span,
                    &variable.name,
                    "variable",
                    &["declaration"],
                ),
            }
            builder.push_type_identifiers_within_span(
                variable.type_span,
                &variable.type_name,
                &semantic_modifiers_for_quantity(&variable.quantity_kind),
            );
            if let (Some(unit), Some(unit_span)) = (&variable.unit, variable.unit_span) {
                builder.push_atomic_named_span(unit_span, unit, "type", &["unit"]);
            }
        }
    }

    for block in &program.state_space_type_blocks {
        if !block.span.is_root_source() {
            continue;
        }
        builder.push_named_span(
            block.span,
            &block.name,
            "class",
            state_space_declaration_modifiers(&block.role),
        );
        for member in &block.members {
            builder.push_named_span(
                member.span,
                &member.name,
                "property",
                state_space_declaration_modifiers(&block.role),
            );
            builder.push_type_identifiers_within_span(
                member.type_span,
                &member.type_name,
                &["quantity"],
            );
            if let (Some(unit), Some(unit_span)) = (&member.unit, member.unit_span) {
                builder.push_atomic_named_span(unit_span, unit, "type", &["unit"]);
            }
        }
    }

    for vector in &program.state_space_vectors {
        if !vector.span.is_root_source() {
            continue;
        }
        let modifiers = match vector.role.as_str() {
            "states" => ["declaration", "state"].as_slice(),
            "inputs" => ["declaration", "input"].as_slice(),
            "outputs" => ["declaration", "output"].as_slice(),
            _ => ["declaration"].as_slice(),
        };
        builder.push_named_span(vector.span, &vector.name, "variable", modifiers);
        if let (Some(declared_type), Some(type_span)) = (&vector.declared_type, vector.type_span) {
            builder.push_all_type_identifiers_within_span(type_span, declared_type, &["solver"]);
        }
    }

    for operator in &program.linear_operators {
        if !operator.type_span.is_root_source() {
            continue;
        }
        builder.push_all_type_identifiers_within_span(
            operator.type_span,
            &operator.declared_type,
            &["solver"],
        );
    }

    for domain in &program.domains {
        if !domain.span.is_root_source() {
            continue;
        }
        builder.push_named_span(domain.span, &domain.name, "interface", &["declaration"]);
        for parameter in &domain.type_parameters {
            builder.push_named_span(parameter.kind_span, &parameter.kind, "type", &["model"]);
            if parameter.name_span != parameter.kind_span {
                builder.push_named_span(
                    parameter.name_span,
                    &parameter.name,
                    "parameter",
                    &["declaration", "model"],
                );
            }
        }
        if let Some(package) = &domain.package {
            builder.push_on_line(
                domain.line,
                package,
                "namespace",
                &["defaultLibrary", "internal"],
            );
        }
        for variable in &domain.variables {
            builder.push_named_span(variable.span, &variable.name, "property", &["declaration"]);
            builder.push_type_identifiers_within_span(
                variable.type_span,
                &variable.quantity_kind,
                &["quantity"],
            );
            if let Some(unit_span) = variable.unit_span {
                builder.push_atomic_named_span(
                    unit_span,
                    &variable.display_unit,
                    "type",
                    &["unit"],
                );
            }
        }
    }

    for component in &program.component_templates {
        if !component.span.is_root_source() {
            continue;
        }
        builder.push_named_span(component.span, &component.name, "class", &["declaration"]);
        for port in &component.ports {
            builder.push_named_span(port.span, &port.name, "property", &["declaration"]);
            builder.push_within_span(
                port.domain_span,
                &port.domain_name,
                "interface",
                &["defaultLibrary"],
            );
        }
        for parameter in &component.parameters {
            builder.push_named_span(
                parameter.span,
                &parameter.name,
                "parameter",
                &["declaration", "readonly"],
            );
            builder.push_type_identifiers_within_span(
                parameter.type_span,
                &parameter.quantity_kind,
                &["quantity"],
            );
            if let Some(unit_span) = parameter.unit_span {
                builder.push_atomic_named_span(
                    unit_span,
                    &parameter.display_unit,
                    "type",
                    &["unit"],
                );
            }
        }
        for input in &component.inputs {
            builder.push_named_span(
                input.span,
                &input.name,
                "parameter",
                &["declaration", "input"],
            );
            builder.push_type_identifiers_within_span(
                input.type_span,
                &input.quantity_kind,
                &["quantity"],
            );
            if let Some(unit_span) = input.unit_span {
                builder.push_atomic_named_span(unit_span, &input.display_unit, "type", &["unit"]);
            }
        }
        for local in &component.local_expressions {
            if let Some(span) = local.span {
                builder.push_named_span(span, &local.name, "variable", &["declaration", "local"]);
            }
        }
    }
    for component in &program.component_instances {
        if !component.span.is_root_source() {
            continue;
        }
        builder.push_named_span(component.span, &component.name, "class", &["declaration"]);
    }

    for connection in &program.connections {
        if !connection.left_span.is_root_source() || !connection.right_span.is_root_source() {
            continue;
        }
        for (span, endpoint) in [
            (connection.left_span, connection.left.as_str()),
            (connection.right_span, connection.right.as_str()),
        ] {
            let Some((component, port)) = endpoint.split_once('.') else {
                continue;
            };
            let component = component.trim();
            let port = port.trim();
            if let Some(component_span) = source_span_for_subslice(span, endpoint, component) {
                builder.push_named_span(
                    component_span,
                    component,
                    "variable",
                    &["solver", "model"],
                );
            }
            if let Some(port_span) = source_span_for_subslice(span, endpoint, port) {
                builder.push_named_span(port_span, port, "property", &["solver", "model"]);
            }
        }
    }

    for class_info in &program.classes {
        if !class_info.span.is_root_source() {
            continue;
        }
        builder.push_named_span(class_info.span, &class_info.name, "class", &["declaration"]);
        for field in &class_info.fields {
            builder.push_named_span(field.span, &field.name, "property", &["declaration"]);
            builder.push_type_identifiers_within_span(
                field.type_span,
                &field.type_name,
                &["quantity"],
            );
            if let Some(unit_span) = field.unit_span {
                builder.push_atomic_named_span(unit_span, &field.display_unit, "type", &["unit"]);
            }
        }
        for validation in &class_info.validations {
            builder.push_keywords_on_line(validation.line, &["validate"], &["validation"]);
            for (operand, operand_span, unit_span) in [
                (
                    validation.left.as_str(),
                    validation.left_span,
                    validation.left_unit_span,
                ),
                (
                    validation.right.as_str(),
                    validation.right_span,
                    validation.right_unit_span,
                ),
            ] {
                if class_info
                    .fields
                    .iter()
                    .any(|field| field.name == operand.trim())
                {
                    builder.push_atomic_named_span(
                        operand_span,
                        operand.trim(),
                        "property",
                        &["readonly", "validation"],
                    );
                }
                if let (Some(unit_span), Some((_value, Some(unit)))) =
                    (unit_span, eng_compiler::parse_numeric_literal(operand))
                {
                    builder.push_atomic_named_span(
                        unit_span,
                        &unit,
                        "type",
                        &["unit", "validation"],
                    );
                }
            }
            builder.push_atomic_named_span(
                validation.operator_span,
                &validation.operator,
                "operator",
                &["validation"],
            );
        }
        for method in &class_info.methods {
            builder.push_named_span(method.span, &method.name, "method", &["declaration"]);
            builder.push_type_identifiers_within_span(
                method.return_type_span,
                &method.return_type,
                &["quantity"],
            );
            if let Some(unit_span) = method.return_unit_span {
                builder.push_atomic_named_span(
                    unit_span,
                    &method.return_display_unit,
                    "type",
                    &["unit"],
                );
            }
        }
    }

    for object in &program.class_objects {
        builder.push_named_span(object.span, &object.name, "variable", &["declaration"]);
        if let Some(class_name_span) = object.class_name_span {
            builder.push_named_span(
                class_name_span,
                &object.class_name,
                "class",
                &["defaultLibrary"],
            );
        }
        if object.construction == "copy_with" {
            if let (Some(source_object), Some(source_object_span)) =
                (&object.source_object, object.source_object_span)
            {
                builder.push_named_span(source_object_span, source_object, "variable", &["model"]);
            }
            builder.push_keywords_on_line(object.line, &["with"], &["model"]);
        }
        for field in object
            .fields
            .iter()
            .filter(|field| field.status != "copied")
        {
            builder.push_named_span(field.span, &field.name, "property", &["declaration"]);
        }
    }

    for args_block in &program.args_blocks {
        builder.push_keywords_on_line(args_block.line, &["args"], &["declaration"]);
        for field in &args_block.fields {
            builder.push_named_span(field.span, &field.name, "parameter", &["declaration"]);
            builder.push_type_identifiers_within_span(field.type_span, &field.type_name, &[]);
            if let Some(unit_span) = field.unit_span {
                builder.push_atomic_named_span(unit_span, &field.display_unit, "type", &["unit"]);
            }
        }
    }

    for value in &program.arg_values {
        builder.push_on_line(value.line, &value.name, "parameter", &["readonly"]);
    }

    for print in &program.prints {
        let keyword = if print.level == "print" {
            "print"
        } else {
            "log"
        };
        builder.push_named_span(print.keyword_span, keyword, "keyword", &["sideEffect"]);
        if let Some(level_span) = print.level_span {
            builder.push_named_span(level_span, &print.level, "enumMember", &["sideEffect"]);
        }
        for field in &print.fields {
            if let Some(expression_span) = field.expression_span {
                builder.push_preferred_identifier_path_span(
                    expression_span,
                    &field.expression,
                    None,
                    &["sideEffect"],
                );
            }
            if let (Some(unit), Some(unit_span)) =
                (&field.requested_unit, field.requested_unit_span)
            {
                builder.push_atomic_named_span(unit_span, unit, "type", &["unit"]);
            }
        }
    }

    for export in &program.csv_exports {
        builder.push_named_span(export.export_span, "export", "keyword", &["sideEffect"]);
        if export.source != "summary" {
            builder.push_named_span(export.source_span, &export.source, "variable", &["report"]);
        }
        builder.push_named_span(export.to_span, "to", "keyword", &["sideEffect"]);
        builder.push_named_span(
            export.format_span,
            &export.format,
            "keyword",
            &["sideEffect"],
        );
        builder.push_identifiers_within_span(
            export.path_span,
            &["file", "dir", "join"],
            "function",
            &["sideEffect"],
        );
        for field in &export.fields {
            if !builder.push_preferred_identifier_path_span(
                field.expression_span,
                &field.expression,
                Some("property"),
                &["report"],
            ) {
                builder.push_within_span(
                    field.expression_span,
                    &field.expression,
                    "property",
                    &["report"],
                );
            }
            builder.push_named_span(field.as_span, "as", "keyword", &["report"]);
            if let Some(with_span) = field.with_span {
                builder.push_named_span(with_span, "with", "keyword", &["report"]);
            }
            if let (Some(unit), Some(unit_span)) =
                (&field.requested_unit, field.requested_unit_span)
            {
                builder.push_atomic_named_span(unit_span, unit, "type", &["unit", "report"]);
            }
        }
    }

    for write in &program.writes {
        let mut modifiers = vec!["sideEffect"];
        if write.quantity_kind == "DbWrite" {
            modifiers.push("db");
        } else if write.format == "standard_text" {
            modifiers.push("workflowStep");
        }
        let mut source_modifiers = program
            .typed_bindings
            .iter()
            .find(|binding| binding.name == write.expression.trim())
            .map(|binding| semantic_modifiers_for_quantity(&binding.semantic_type.quantity_kind))
            .unwrap_or_default();
        for modifier in &modifiers {
            if !source_modifiers.contains(modifier) {
                source_modifiers.push(modifier);
            }
        }
        if !is_string_literal_expression(&write.expression) {
            if is_simple_identifier_segment(write.expression.trim()) {
                builder.push_preferred_named_span(
                    write.expression_span,
                    write.expression.trim(),
                    "variable",
                    &source_modifiers,
                );
            } else {
                builder.push_on_line(write.line, &write.expression, "variable", &source_modifiers);
            }
        }
        builder.push_named_span(write.write_span, "write", "keyword", &modifiers);
        if write.quantity_kind == "DbWrite" {
            if let Some(to_span) = write.to_span {
                builder.push_named_span(to_span, "to", "keyword", &modifiers);
            }
            if let Some(target) = &write.db_target {
                builder.push_preferred_identifier_path_span(
                    target.connection_span,
                    &target.connection,
                    None,
                    &modifiers,
                );
                builder.push_named_span(target.table_method_span, "table", "method", &modifiers);
            }
        } else if let Some(format_span) = write.format_span {
            builder.push_named_span(format_span, &write.format, "keyword", &modifiers);
        }
        add_write_target_semantic_tokens(&mut builder, write);
    }

    for declaration in &report.inferred_declarations {
        if add_open_sqlite_semantic_tokens(
            &mut builder,
            declaration.line,
            &declaration.name,
            &declaration.expression,
        ) {
            continue;
        }
        if add_read_only_io_semantic_tokens(
            &mut builder,
            declaration.line,
            &declaration.name,
            &declaration.expression,
        ) {
            continue;
        }
    }

    for read in &program.db_reads {
        let modifiers = &["db", "external"];
        builder.push_named_span(
            read.binding_span,
            &read.binding,
            "variable",
            &["declaration", "db", "external"],
        );
        builder.push_named_span(read.read_span, "read", "keyword", modifiers);
        builder.push_named_span(read.sqlite_span, "sqlite", "keyword", modifiers);
        builder.push_preferred_identifier_path_span(
            read.target.connection_span,
            &read.target.connection,
            None,
            modifiers,
        );
        builder.push_named_span(read.target.table_method_span, "table", "method", modifiers);
        builder.push_named_span(read.as_span, "as", "keyword", modifiers);
        builder.push_named_span(read.schema_span, &read.schema_name, "class", &[]);
    }

    for operation in &program.file_operations {
        add_file_operation_semantic_tokens(&mut builder, operation);
    }

    for process in &program.process_runs {
        builder.push_named_span(
            process.binding_span,
            &process.binding,
            "variable",
            &["declaration", "external"],
        );
        builder.push_named_span(
            process.run_span,
            "run",
            "keyword",
            &["sideEffect", "external"],
        );
        builder.push_named_span(
            process.command_keyword_span,
            "command",
            "keyword",
            &["sideEffect", "external"],
        );
    }

    for test in &program.tests {
        builder.push_keywords_on_line(test.line, &["test"], &["validation"]);
        for assert in &test.assertions {
            builder.push_keywords_on_line(assert.line, &["assert"], &["validation"]);
        }
        for golden in &test.goldens {
            builder.push_keywords_on_line(golden.line, &["golden"], &["validation"]);
        }
    }

    for command in &program.command_styles {
        add_command_style_semantic_tokens(&mut builder, command);
    }

    for suite in &program.expectation_suites {
        builder.push_named_span(suite.span, "expect", "keyword", &["validation"]);
        builder.push_atomic_named_span(
            suite.target_span,
            &suite.target,
            "variable",
            &["readonly", "validation"],
        );
        for expectation in &suite.expectations {
            builder.push_keywords_on_line(
                expectation.line,
                &[
                    "is",
                    "continuous",
                    "with",
                    "step",
                    "monotonic",
                    "between",
                    "and",
                ],
                &["validation"],
            );
            let Some(plan) = expectation.execution_plan.as_ref() else {
                continue;
            };
            builder.push_atomic_named_span(
                plan.target_span(),
                plan.target(),
                "property",
                &["validation"],
            );
            for value in [
                plan.step(),
                plan.lower_bound(),
                plan.upper_bound(),
                plan.threshold(),
            ]
            .into_iter()
            .flatten()
            {
                if let (Some(unit), Some(unit_span)) = (&value.unit, value.unit_span) {
                    builder.push_atomic_named_span(
                        unit_span,
                        unit,
                        "type",
                        &["unit", "validation"],
                    );
                }
            }
            if let (Some(operator), Some(operator_span)) = (plan.operator(), plan.operator_span()) {
                builder.push_atomic_named_span(
                    operator_span,
                    operator.as_str(),
                    "operator",
                    &["validation"],
                );
            }
        }
    }

    for block in &program.where_blocks {
        builder.push_named_span(block.span, "where", "keyword", &["local"]);
        for binding in &block.bindings {
            let modifiers = semantic_modifiers_for_quantity(&binding.quantity_kind);
            let mut modifiers = modifiers;
            modifiers.push("local");
            builder.push_named_span(binding.span, &binding.name, "variable", &modifiers);
        }
    }

    for block in &program.with_blocks {
        let mut modifiers = with_block_semantic_modifiers(program, block).to_vec();
        if !modifiers.contains(&"workflowStep") {
            modifiers.push("workflowStep");
        }
        builder.push_named_span(block.span, "with", "keyword", &modifiers);
        for option in &block.options {
            let modifiers = with_option_semantic_modifiers(program, block, &option.key);
            add_with_option_key_semantic_token(&mut builder, option, modifiers);
            add_with_option_value_semantic_token(&mut builder, program, block, option);
        }
    }

    add_review_risk_semantic_tokens(report, &mut builder);
    add_compiler_resolved_symbol_reference_tokens(report, &mut builder);

    builder.finish()
}

fn push_ml_operand_semantic_token(
    builder: &mut SemanticTokenBuilder<'_>,
    program: &SemanticProgram,
    line: usize,
    operand: &str,
    span: Option<SourceSpan>,
) {
    let operand = operand.trim();
    let mut modifiers = program
        .typed_bindings
        .iter()
        .find(|binding| binding.name == operand)
        .map(|binding| semantic_modifiers_for_quantity(&binding.semantic_type.quantity_kind))
        .unwrap_or_default();
    if !modifiers.contains(&"model") {
        modifiers.push("model");
    }
    if is_simple_identifier_path(operand) {
        if span.is_some_and(|span| {
            builder.push_preferred_identifier_path_span(span, operand, None, &modifiers)
        }) {
            return;
        }
        builder.push_preferred_identifier_path_on_line(line, operand, None, &modifiers);
    } else {
        builder.push_on_line(line, operand, "variable", &modifiers);
    }
}

fn with_block_semantic_modifiers(
    program: &SemanticProgram,
    block: &WithBlockInfo,
) -> &'static [&'static str] {
    if is_model_with_block(program, block.owner_line) {
        return &["model", "workflowStep"];
    }
    if is_coverage_with_block(program, block.owner_line) {
        return &["validation", "workflowStep"];
    }
    if is_time_alignment_with_block(program, block.owner_line) {
        return &["timeseries", "workflowStep"];
    }
    if is_sample_with_block(program, block.owner_line) {
        return &["workflowStep"];
    }
    if is_template_workflow_with_block(program, block.owner_line) {
        return &["sideEffect", "workflowStep"];
    }
    if let Some(modifiers) = write_with_block_semantic_modifiers(program, block.owner_line) {
        return modifiers;
    }
    if is_net_with_block(program, block.owner_line) {
        return &["external", "workflowStep"];
    }
    if is_process_with_block(program, block.owner_line) {
        return &["sideEffect", "external", "workflowStep"];
    }
    if is_report_with_block(program, block.owner_line) {
        return &["report", "workflowStep"];
    }
    if is_solver_with_block(program, block.owner_line) {
        return &["solver", "workflowStep"];
    }
    if is_workflow_step_with_block(program, block.owner_line) {
        return &["workflowStep"];
    }

    with_block_option_semantic_modifiers(program, block)
}

fn with_block_option_semantic_modifiers(
    program: &SemanticProgram,
    block: &WithBlockInfo,
) -> &'static [&'static str] {
    let mut has_cache = false;
    let mut has_uncertain = false;
    for option in &block.options {
        let modifiers = with_option_semantic_modifiers(program, block, &option.key);
        if modifiers.contains(&"db") {
            return &["db"];
        }
        if modifiers.contains(&"external") {
            return &["external", "workflowStep"];
        }
        if modifiers.contains(&"sideEffect") {
            return &["sideEffect"];
        }
        if modifiers.contains(&"solver") {
            return &["solver", "workflowStep"];
        }
        if modifiers.contains(&"report") {
            return &["report", "workflowStep"];
        }
        if modifiers.contains(&"validation") {
            return &["validation"];
        }
        if modifiers.contains(&"workflowStep") {
            return &["workflowStep"];
        }
        if modifiers.contains(&"model") {
            return &["model"];
        }
        if modifiers.contains(&"cache") {
            has_cache = true;
        }
        if modifiers.contains(&"uncertain") {
            has_uncertain = true;
        }
    }
    if has_cache {
        return &["cache"];
    }
    if has_uncertain {
        return &["uncertain"];
    }
    &[]
}

fn with_option_semantic_modifiers(
    program: &SemanticProgram,
    block: &WithBlockInfo,
    key: &str,
) -> &'static [&'static str] {
    if key == "display_unit" || key.starts_with("unit ") {
        return &["report", "workflowStep"];
    }
    if is_time_alignment_with_block(program, block.owner_line)
        && matches!(key, "method" | "tolerance" | "step" | "target_step")
    {
        return &["timeseries", "workflowStep"];
    }
    if is_process_with_block(program, block.owner_line) {
        match key {
            "args" | "cwd" | "env" | "expected_outputs" | "tool_version" | "timeout" | "retry"
            | "allow_failure" => return &["sideEffect", "external", "workflowStep"],
            "cache" | "cache_key" | "cache_dir" | "cache_ttl" => {
                return &["cache", "sideEffect", "external", "workflowStep"]
            }
            _ => {}
        }
    }
    if is_net_with_block(program, block.owner_line) {
        match key {
            "cache" | "cache_key" | "cache_dir" | "cache_ttl" => {
                return &["cache", "external", "workflowStep"]
            }
            _ => {}
        }
    }
    match key {
        "cache" | "cache_key" | "cache_dir" | "cache_ttl" => &["cache"],
        "key" | "transaction" => &["db"],
        "expected_step" | "step" | "year" | "start" | "end" | "max_gap" | "missing" | "status"
            if is_coverage_with_block(program, block.owner_line) =>
        {
            &["validation", "workflowStep"]
        }
        "status" if is_workflow_status_option_block(program, block) => &["workflowStep"],
        "on_none" | "on_many" | "expected_step" | "max_gap" | "status" => &["validation"],
        "sensor_std" | "confidence_band" if is_report_with_block(program, block.owner_line) => {
            &["uncertain", "workflowStep"]
        }
        "sensor_std" | "confidence_band" => &["uncertain"],
        "bias" | "gain" | "kind" | "lower" | "mu" | "n" | "offset" | "relative_error"
        | "samples" | "scale" | "sigma" | "uncertainty" | "upper" => &["uncertain"],
        "solver"
        | "timestep"
        | "duration"
        | "tolerance"
        | "finite_difference_step"
        | "damping"
        | "initial"
        | "initial_derivative"
        | "initial_algebraic"
        | "algebraic_initialization"
        | "inputs"
        | "jacobian"
        | "mass_matrix"
        | "max_iter"
        | "line_search_steps"
        | "relaxation"
        | "residual_scale"
        | "residual_scales"
        | "consistency_tolerance"
        | "variable_scale"
        | "variable_scales" => &["solver", "workflowStep"],
        "mode" if is_db_write_with_block(program, block.owner_line) => &["db"],
        "result" | "manifest" if is_case_run_with_block(program, block.owner_line) => {
            &["sideEffect", "workflowStep"]
        }
        "overwrite" if is_case_run_with_block(program, block.owner_line) => {
            &["sideEffect", "workflowStep"]
        }
        "results" | "on_error" | "scheduler" | "workers"
            if is_case_run_with_block(program, block.owner_line) =>
        {
            &["workflowStep"]
        }
        "output" if is_template_workflow_with_block(program, block.owner_line) => {
            &["sideEffect", "workflowStep"]
        }
        "overwrite" | "mode" | "confirm" | "recursive" | "output" => &["sideEffect"],
        "args"
        | "query"
        | "headers"
        | "body"
        | "offline_response"
        | "fixture"
        | "expected_sha256"
        | "expected_outputs"
        | "tool_version"
        | "status_code"
        | "body_size_limit"
        | "response_body_limit"
        | "retry"
        | "timeout"
        | "allow_failure"
        | "cwd"
        | "env" => &["external", "workflowStep"],
        "algorithm" | "features" | "x" | "hidden" | "layers" | "target" | "y" | "test"
        | "test_fraction" | "epochs" | "split" | "seed"
            if is_model_with_block(program, block.owner_line) =>
        {
            &["model", "workflowStep"]
        }
        "count" | "seed" | "start" | "end" | "method"
            if is_sample_with_block(program, block.owner_line) =>
        {
            &["workflowStep"]
        }
        "step" | "case_id" | "output_root" | "resume" | "template" | "values" | "artifact_kind"
        | "year" | "return_column" => &["workflowStep"],
        "title" => &["report", "workflowStep"],
        _ if is_db_write_with_block(program, block.owner_line) => &["db"],
        _ if is_net_with_block(program, block.owner_line) => &["external", "workflowStep"],
        _ => &[],
    }
}

fn add_with_option_key_semantic_token(
    builder: &mut SemanticTokenBuilder<'_>,
    option: &WithOptionInfo,
    modifiers: &[&str],
) {
    let Some(axis) = option.key.strip_prefix("unit ") else {
        builder.push_named_span(option.key_span, &option.key, "property", modifiers);
        return;
    };
    builder.push_within_span(option.key_span, "unit", "keyword", modifiers);
    builder.push_within_span(option.key_span, axis.trim(), "property", modifiers);
}

fn add_with_option_value_semantic_token(
    builder: &mut SemanticTokenBuilder<'_>,
    program: &SemanticProgram,
    block: &WithBlockInfo,
    option: &WithOptionInfo,
) {
    add_with_option_path_helper_semantic_tokens(builder, program, block, option);
    if matches!(option.key.as_str(), "features" | "x")
        && is_model_with_block(program, block.owner_line)
    {
        for value in option_list_value_identifiers(&option.value) {
            builder.push_within_span(
                option.value_span,
                value,
                "property",
                &["model", "workflowStep"],
            );
        }
        return;
    }
    let Some(value) = leading_option_value_identifier(&option.value) else {
        return;
    };
    if let Some((token_type, modifiers)) =
        with_option_value_semantic_class(program, block, &option.key, value)
    {
        builder.push_within_span(option.value_span, value, token_type, modifiers);
    }
}

fn add_with_option_path_helper_semantic_tokens(
    builder: &mut SemanticTokenBuilder<'_>,
    program: &SemanticProgram,
    block: &WithBlockInfo,
    option: &WithOptionInfo,
) {
    let Some(modifiers) = with_option_path_helper_semantic_modifiers(program, block, &option.key)
    else {
        return;
    };
    builder.push_identifiers_within_span(
        option.value_span,
        &["file", "dir", "join"],
        "function",
        modifiers,
    );
}

fn with_option_path_helper_semantic_modifiers(
    program: &SemanticProgram,
    block: &WithBlockInfo,
    key: &str,
) -> Option<&'static [&'static str]> {
    match key {
        "cache_dir" if is_process_with_block(program, block.owner_line) => {
            Some(&["cache", "sideEffect", "external", "workflowStep"])
        }
        "cache_dir" if is_net_with_block(program, block.owner_line) => {
            Some(&["cache", "external", "workflowStep"])
        }
        "cache_dir" => Some(&["cache"]),
        "expected_outputs" => Some(&["sideEffect", "external", "workflowStep"]),
        "offline_response" | "fixture" if is_net_with_block(program, block.owner_line) => {
            Some(&["external", "workflowStep"])
        }
        "cwd" if is_net_with_block(program, block.owner_line) => {
            Some(&["external", "workflowStep"])
        }
        "output_root" => Some(&["sideEffect", "workflowStep"]),
        "template" if is_template_workflow_with_block(program, block.owner_line) => {
            Some(&["workflowStep"])
        }
        "output" if is_template_workflow_with_block(program, block.owner_line) => {
            Some(&["sideEffect", "workflowStep"])
        }
        "output" => Some(&["sideEffect"]),
        _ => None,
    }
}

fn leading_option_value_identifier(value: &str) -> Option<&str> {
    let value = value.trim_start();
    let bytes = value.as_bytes();
    let first = *bytes.first()?;
    if !is_ident_start(first) {
        return None;
    }
    let mut end = 1usize;
    while end < bytes.len() && is_ident_byte(bytes[end]) {
        end += 1;
    }
    Some(&value[..end])
}

fn option_list_value_identifiers(value: &str) -> Vec<&str> {
    value
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(str::trim)
        .filter(|value| {
            value.bytes().next().is_some_and(is_ident_start) && value.bytes().all(is_ident_byte)
        })
        .collect()
}

fn with_option_value_semantic_class(
    program: &SemanticProgram,
    block: &WithBlockInfo,
    key: &str,
    value: &str,
) -> Option<(&'static str, &'static [&'static str])> {
    match key {
        "transaction" if matches!(value, "commit" | "rollback") => Some(("keyword", &["db"])),
        "mode"
            if is_db_write_with_block(program, block.owner_line)
                && matches!(value, "append" | "insert" | "upsert" | "replace") =>
        {
            Some(("keyword", &["db"]))
        }
        "mode" if matches!(value, "append" | "insert" | "upsert" | "replace") => {
            Some(("keyword", &["sideEffect"]))
        }
        "cache" if matches!(value, "true" | "false") => Some((
            "keyword",
            with_option_semantic_modifiers(program, block, key),
        )),
        "overwrite" | "confirm" | "recursive" | "allow_failure"
            if matches!(value, "true" | "false") =>
        {
            Some((
                "keyword",
                with_option_semantic_modifiers(program, block, key),
            ))
        }
        "resume" if matches!(value, "true" | "false") => Some(("keyword", &["workflowStep"])),
        "on_error"
            if is_case_run_with_block(program, block.owner_line)
                && matches!(value, "fail" | "continue") =>
        {
            Some(("keyword", &["workflowStep"]))
        }
        "status"
            if is_workflow_status_option_block(program, block)
                && is_workflow_status_literal(value) =>
        {
            Some(("keyword", &["workflowStep"]))
        }
        "on_none" | "on_many" | "missing" | "status" if is_status_or_policy_literal(value) => {
            Some(("keyword", &["validation"]))
        }
        "uncertainty" if matches!(value, "linear" | "interval" | "monte_carlo" | "ensemble") => {
            Some(("keyword", &["uncertain"]))
        }
        "method"
            if is_time_alignment_with_block(program, block.owner_line)
                && matches!(value, "exact" | "nearest" | "linear") =>
        {
            Some(("keyword", &["timeseries", "workflowStep"]))
        }
        "solver" | "method" | "algebraic_initialization" | "jacobian" | "mass_matrix"
            if matches!(
                value,
                "fixed_step"
                    | "rk4"
                    | "adaptive_heun"
                    | "fixed_point"
                    | "newton"
                    | "implicit_euler_dae"
                    | "dynamic_component_explicit_euler"
                    | "dynamic_component_semi_implicit_euler"
                    | "dynamic_component_adaptive_heun"
                    | "trapezoidal"
                    | "source_linear_terms"
                    | "finite_difference"
                    | "none"
            ) =>
        {
            Some(("keyword", &["solver", "workflowStep"]))
        }
        "algorithm" | "split"
            if is_model_with_block(program, block.owner_line)
                && matches!(value, "linear" | "regression" | "mlp") =>
        {
            Some(("keyword", &["model", "workflowStep"]))
        }
        "target" | "y" if is_model_with_block(program, block.owner_line) => {
            Some(("property", &["model", "workflowStep"]))
        }
        "template" if is_template_workflow_with_block(program, block.owner_line) => {
            if matches!(value, "file" | "dir" | "join") {
                Some(("function", &["defaultLibrary", "workflowStep"]))
            } else {
                Some(("variable", &["workflowStep"]))
            }
        }
        "output" if is_template_workflow_with_block(program, block.owner_line) => {
            if matches!(value, "file" | "dir" | "join") {
                Some((
                    "function",
                    &["defaultLibrary", "sideEffect", "workflowStep"],
                ))
            } else {
                Some(("variable", &["sideEffect", "workflowStep"]))
            }
        }
        "step" if matches!(value, "run_case") => {
            Some(("function", &["defaultLibrary", "workflowStep"]))
        }
        "scheduler"
            if is_case_run_with_block(program, block.owner_line)
                && matches!(value, "sequential" | "parallel") =>
        {
            Some(("keyword", &["workflowStep"]))
        }
        "method" if is_sample_with_block(program, block.owner_line) => {
            Some(("keyword", &["workflowStep"]))
        }
        _ => None,
    }
}

fn is_db_write_with_block(program: &SemanticProgram, owner_line: Option<usize>) -> bool {
    let Some(owner_line) = owner_line else {
        return false;
    };
    program
        .writes
        .iter()
        .any(|write| write.line == owner_line && write.quantity_kind == "DbWrite")
}

fn is_case_run_with_block(program: &SemanticProgram, owner_line: Option<usize>) -> bool {
    let Some(owner_line) = owner_line else {
        return false;
    };
    program.case_runs.iter().any(|run| run.line == owner_line)
}

fn is_model_with_block(program: &SemanticProgram, owner_line: Option<usize>) -> bool {
    let Some(owner_line) = owner_line else {
        return false;
    };
    program
        .ml_infos
        .iter()
        .any(|model| model.line == owner_line)
}

fn is_sample_with_block(program: &SemanticProgram, owner_line: Option<usize>) -> bool {
    let Some(owner_line) = owner_line else {
        return false;
    };
    program
        .sample_generations
        .iter()
        .any(|sample| sample.line == owner_line)
}

fn is_template_workflow_with_block(program: &SemanticProgram, owner_line: Option<usize>) -> bool {
    let Some(owner_line) = owner_line else {
        return false;
    };
    program.command_styles.iter().any(|command| {
        command.line == owner_line
            && (command.verb == "apply"
                || (command.verb == "render" && command.target.trim().starts_with("template ")))
    })
}

fn is_coverage_with_block(program: &SemanticProgram, owner_line: Option<usize>) -> bool {
    let Some(owner_line) = owner_line else {
        return false;
    };
    program.command_styles.iter().any(|command| {
        command.line == owner_line
            && command.verb == "check"
            && command.target.trim().starts_with("coverage ")
    })
}

fn is_time_alignment_with_block(program: &SemanticProgram, owner_line: Option<usize>) -> bool {
    let Some(owner_line) = owner_line else {
        return false;
    };
    program.command_styles.iter().any(|command| {
        command.line == owner_line && matches!(command.verb.as_str(), "align" | "resample")
    })
}

fn write_with_block_semantic_modifiers(
    program: &SemanticProgram,
    owner_line: Option<usize>,
) -> Option<&'static [&'static str]> {
    let owner_line = owner_line?;
    let write = program
        .writes
        .iter()
        .find(|write| write.line == owner_line)?;
    if write.quantity_kind == "DbWrite" {
        Some(&["db"])
    } else if write.format == "standard_text" {
        Some(&["sideEffect", "workflowStep"])
    } else {
        Some(&["sideEffect"])
    }
}

fn is_process_with_block(program: &SemanticProgram, owner_line: Option<usize>) -> bool {
    let Some(owner_line) = owner_line else {
        return false;
    };
    program
        .process_runs
        .iter()
        .any(|process| process.line == owner_line)
}

fn is_report_with_block(program: &SemanticProgram, owner_line: Option<usize>) -> bool {
    let Some(owner_line) = owner_line else {
        return false;
    };
    program
        .csv_exports
        .iter()
        .any(|export| export.line == owner_line)
        || program.command_styles.iter().any(|command| {
            command.line == owner_line
                && matches!(
                    command.verb.as_str(),
                    "plot"
                        | "show"
                        | "report"
                        | "summarize"
                        | "summary"
                        | "mean"
                        | "max"
                        | "min"
                        | "duration"
                )
        })
}

fn is_solver_with_block(program: &SemanticProgram, owner_line: Option<usize>) -> bool {
    let Some(owner_line) = owner_line else {
        return false;
    };
    program.command_styles.iter().any(|command| {
        command.line == owner_line
            && matches!(command.verb.as_str(), "simulate" | "solve" | "integrate")
    })
}

fn is_workflow_step_with_block(program: &SemanticProgram, owner_line: Option<usize>) -> bool {
    let Some(owner_line) = owner_line else {
        return false;
    };
    program.command_styles.iter().any(|command| {
        command.line == owner_line
            && matches!(
                command.verb.as_str(),
                "apply"
                    | "materialize"
                    | "collect"
                    | "filter"
                    | "select"
                    | "sort"
                    | "derive"
                    | "fill"
                    | "align"
                    | "resample"
            )
    })
}

fn is_workflow_status_option_block(program: &SemanticProgram, block: &WithBlockInfo) -> bool {
    if is_workflow_step_with_block(program, block.owner_line) {
        return true;
    }
    block
        .options
        .iter()
        .any(|option| is_workflow_step_option_key(&option.key))
}

fn is_workflow_step_option_key(key: &str) -> bool {
    matches!(
        key,
        "step"
            | "case_id"
            | "output_root"
            | "resume"
            | "template"
            | "values"
            | "artifact_kind"
            | "year"
            | "return_column"
    )
}

fn add_function_scoped_symbol_semantic_tokens(
    functions: &[FunctionInfo],
    builder: &mut SemanticTokenBuilder<'_>,
) {
    for function in functions {
        if !function.span.is_root_source() {
            continue;
        }
        let Some(start_line) = function.line.checked_sub(1) else {
            continue;
        };
        if builder.lines.get(start_line).is_none() {
            continue;
        }
        let end_line = block_end_line(&builder.lines, start_line).unwrap_or(start_line);
        let parameters = function
            .parameters
            .iter()
            .map(|parameter| parameter.name.as_str())
            .collect::<Vec<_>>();
        let locals = function
            .locals
            .iter()
            .map(|local| local.name.as_str())
            .collect::<Vec<_>>();
        for line in start_line..=end_line {
            builder.push_unclassified_identifiers_on_line(line, &parameters, "parameter", &[]);
            builder.push_unclassified_identifiers_on_line(line, &locals, "variable", &["local"]);
        }
    }
}

fn add_compiler_resolved_symbol_reference_tokens(
    report: &CheckReport,
    builder: &mut SemanticTokenBuilder<'_>,
) {
    let program = &report.semantic_program;
    let mut symbols = BTreeMap::<String, KnownSemanticSymbol>::new();

    for binding in &program.typed_bindings {
        if is_structural_non_variable_declaration(program, binding.line, &binding.name) {
            continue;
        }
        symbols
            .entry(binding.name.clone())
            .or_insert_with(|| KnownSemanticSymbol {
                token_type: "variable",
                modifiers: semantic_modifiers_for_quantity(&binding.semantic_type.quantity_kind),
            });
    }
    for constant in &program.consts {
        symbols.insert(
            constant.name.clone(),
            KnownSemanticSymbol {
                token_type: "variable",
                modifiers: vec!["readonly"],
            },
        );
    }
    for function in &program.functions {
        symbols.insert(
            function.name.clone(),
            KnownSemanticSymbol {
                token_type: "function",
                modifiers: Vec::new(),
            },
        );
    }
    for schema in &program.schemas {
        symbols.insert(schema.name.clone(), KnownSemanticSymbol::user_type("class"));
    }
    for system in &program.systems {
        symbols.insert(
            system.name.clone(),
            KnownSemanticSymbol {
                token_type: "class",
                modifiers: vec!["solver"],
            },
        );
    }
    for block in &program.state_space_type_blocks {
        symbols.insert(block.name.clone(), KnownSemanticSymbol::user_type("class"));
    }
    for component in program.component_symbols() {
        symbols.insert(
            component.name.clone(),
            KnownSemanticSymbol::user_type("class"),
        );
    }
    for class_info in &program.classes {
        symbols.insert(
            class_info.name.clone(),
            KnownSemanticSymbol::user_type("class"),
        );
    }
    for domain in &program.domains {
        symbols.insert(
            domain.name.clone(),
            KnownSemanticSymbol::user_type("interface"),
        );
    }

    builder.push_known_symbol_references(&symbols);
    for declaration in &report.inferred_declarations {
        let expression = declaration.expression.trim();
        if !is_simple_identifier_segment(expression) {
            continue;
        }
        let Some(symbol) = symbols.get(expression) else {
            continue;
        };
        builder.push_preferred_named_span(
            declaration.expression_span,
            expression,
            symbol.token_type,
            &symbol.modifiers,
        );
    }
}

fn is_net_with_block(program: &SemanticProgram, owner_line: Option<usize>) -> bool {
    let Some(owner_line) = owner_line else {
        return false;
    };
    program
        .net_requests
        .iter()
        .any(|request| request.line == owner_line)
        || program
            .net_downloads
            .iter()
            .any(|download| download.line == owner_line)
}

fn add_review_risk_semantic_tokens(report: &CheckReport, builder: &mut SemanticTokenBuilder<'_>) {
    let program = &report.semantic_program;

    for diagnostic in report.diagnostics.iter().filter(|diagnostic| {
        diagnostic.severity == Severity::Warning && diagnostic_belongs_to_root_source(diagnostic)
    }) {
        if line_has_structural_declaration(program, diagnostic.line) {
            continue;
        }
        let classification = classify_diagnostic_review_risk(&diagnostic.code, "warning");
        if let Some(modifier) = review_risk_modifier(classification.level) {
            if !builder.add_modifier_to_first_symbol_on_line(diagnostic.line, modifier) {
                builder.push_first_identifier_on_line(diagnostic.line, "variable", &[modifier]);
            }
        }
    }

    for schema in &program.schemas {
        if !schema.span.is_root_source() {
            continue;
        }
        for policy in &schema.missing_policies {
            if let Some(modifier) =
                review_risk_modifier(classify_review_risk("data_quality", "info").level)
            {
                builder.push_named_span(
                    policy.column_span,
                    &policy.column,
                    "property",
                    &[modifier],
                );
            }
        }
    }

    for process in &program.process_runs {
        let category = if with_option_present(program, process.line, "expected_outputs") {
            "external_boundary"
        } else {
            "reproducibility"
        };
        if let Some(modifier) = review_risk_modifier(classify_review_risk(category, "info").level) {
            builder.push_named_span(
                process.binding_span,
                &process.binding,
                "variable",
                &[modifier],
            );
            builder.push_named_span(process.run_span, "run", "keyword", &[modifier]);
            builder.push_named_span(
                process.command_keyword_span,
                "command",
                "keyword",
                &[modifier],
            );
        }
    }

    for export in &program.csv_exports {
        if let Some(modifier) =
            review_risk_modifier(classify_review_risk("side_effect", "info").level)
        {
            if export.source != "summary" {
                builder.push_named_span(
                    export.source_span,
                    &export.source,
                    "variable",
                    &[modifier],
                );
            }
            builder.push_named_span(export.export_span, "export", "keyword", &[modifier]);
            builder.push_named_span(export.format_span, "csv", "keyword", &[modifier]);
        }
    }

    for write in &program.writes {
        if let Some(modifier) =
            review_risk_modifier(classify_review_risk("side_effect", "info").level)
        {
            builder.push_named_span(write.write_span, "write", "keyword", &[modifier]);
        }
    }

    for operation in &program.file_operations {
        if let Some(modifier) =
            review_risk_modifier(classify_review_risk("side_effect", "info").level)
        {
            builder.push_named_span(
                operation.operation_span,
                &operation.operation,
                "keyword",
                &[modifier],
            );
        }
    }

    for request in &program.net_requests {
        if let Some(modifier) = review_risk_modifier("medium") {
            builder.push_on_line(request.line, &request.binding, "variable", &[modifier]);
            builder.push_keywords_on_line(
                request.line,
                &["http", http_request_method_keyword(&request.method)],
                &[modifier],
            );
        }
    }

    for download in &program.net_downloads {
        if let Some(modifier) =
            review_risk_modifier(classify_review_risk("external_boundary", "info").level)
        {
            builder.push_keywords_on_line(download.line, &["download"], &[modifier]);
        }
    }

    for dependency in &program.environment_dependencies {
        if let Some(modifier) =
            review_risk_modifier(classify_review_risk("reproducibility", "info").level)
        {
            if !builder.add_modifier_to_first_symbol_on_line(dependency.line, modifier) {
                builder.push_first_identifier_on_line(dependency.line, "variable", &[modifier]);
            }
        }
    }

    for uncertainty in &program.uncertainty_infos {
        if let Some(modifier) =
            review_risk_modifier(classify_review_risk("uncertainty", "info").level)
        {
            builder.push_named_span(
                uncertainty.binding_span,
                &uncertainty.binding,
                "variable",
                &[modifier],
            );
        }
    }

    for system in &program.systems {
        if let Some(modifier) =
            review_risk_modifier(classify_review_risk("solver_or_numeric", "info").level)
        {
            builder.push_named_span(system.span, &system.name, "class", &[modifier]);
        }
    }

    for assembly in &program.component_assemblies {
        if let Some(modifier) =
            review_risk_modifier(classify_review_risk("solver_or_numeric", "info").level)
        {
            builder.push_named_span(assembly.span, &assembly.name, "class", &[modifier]);
        }
    }
}

fn review_risk_modifier(level: &str) -> Option<&'static str> {
    match level {
        "high" => Some("riskHigh"),
        "medium" => Some("riskMedium"),
        _ => None,
    }
}

fn with_option_present(program: &SemanticProgram, owner_line: usize, key: &str) -> bool {
    program.with_blocks.iter().any(|block| {
        block.owner_line == Some(owner_line)
            && block
                .options
                .iter()
                .any(|option| option.key == key && !option.value.trim().is_empty())
    })
}

const SYMBOL_KIND_MODULE: u8 = 2;
const SYMBOL_KIND_CLASS: u8 = 5;
const SYMBOL_KIND_METHOD: u8 = 6;
const SYMBOL_KIND_PROPERTY: u8 = 7;
const SYMBOL_KIND_INTERFACE: u8 = 11;
const SYMBOL_KIND_FUNCTION: u8 = 12;
const SYMBOL_KIND_VARIABLE: u8 = 13;
const SYMBOL_KIND_CONSTANT: u8 = 14;
const SYMBOL_KIND_OBJECT: u8 = 19;
const SYMBOL_KIND_KEY: u8 = 20;
const SYMBOL_KIND_STRUCT: u8 = 23;
const SYMBOL_KIND_OPERATOR: u8 = 25;
const SYMBOL_KIND_TYPE_PARAMETER: u8 = 26;

fn document_symbols(report: &CheckReport, source: &str) -> Vec<LspDocumentSymbol> {
    let lines = source_lines(source);
    let program = &report.semantic_program;
    let mut symbols = Vec::new();
    let mut seen = BTreeSet::<(usize, String)>::new();

    for import in &program.imports {
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            import.target.clone(),
            format!("import {}", import.kind),
            SYMBOL_KIND_MODULE,
            import.span,
            Vec::new(),
        );
    }

    for constant in &program.consts {
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            constant.name.clone(),
            format!(
                "const {} [{}]",
                constant.quantity_kind, constant.display_unit
            ),
            SYMBOL_KIND_CONSTANT,
            constant.span,
            Vec::new(),
        );
    }

    for function in &program.functions {
        let mut children = function
            .parameters
            .iter()
            .map(|parameter| {
                make_document_symbol_at_span(
                    &lines,
                    parameter.name.clone(),
                    format!(
                        "parameter {} [{}]",
                        parameter.quantity_kind, parameter.display_unit
                    ),
                    SYMBOL_KIND_TYPE_PARAMETER,
                    parameter.span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        children.extend(function.locals.iter().map(|local| {
            make_document_symbol_at_span(
                &lines,
                local.name.clone(),
                inferred_type_annotation(&local.quantity_kind, &local.display_unit).map_or_else(
                    || "local".to_owned(),
                    |annotation| format!("local {annotation}"),
                ),
                SYMBOL_KIND_VARIABLE,
                local.span,
                Vec::new(),
            )
        }));
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            function.name.clone(),
            format!(
                "fn -> {} [{}]",
                function.return_quantity_kind, function.return_display_unit
            ),
            SYMBOL_KIND_FUNCTION,
            function.span,
            children,
        );
    }

    for schema in &program.schemas {
        let children = schema
            .columns
            .iter()
            .map(|column| {
                make_document_symbol_at_span(
                    &lines,
                    column.name.clone(),
                    match &column.unit {
                        Some(unit) => format!("{} [{}]", column.type_name, unit),
                        None => column.type_name.clone(),
                    },
                    SYMBOL_KIND_PROPERTY,
                    column.span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            schema.name.clone(),
            "schema".to_owned(),
            SYMBOL_KIND_STRUCT,
            schema.span,
            children,
        );
    }

    for block in &program.state_space_type_blocks {
        let role = state_space_role_label(&block.role);
        let children = block
            .members
            .iter()
            .map(|member| {
                make_document_symbol_at_span(
                    &lines,
                    member.name.clone(),
                    match &member.unit {
                        Some(unit) => format!("{role} {} [{unit}]", member.type_name),
                        None => format!("{role} {}", member.type_name),
                    },
                    SYMBOL_KIND_PROPERTY,
                    member.span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            block.name.clone(),
            format!("{role} vector type"),
            SYMBOL_KIND_STRUCT,
            block.span,
            children,
        );
    }

    for promotion in &program.csv_promotions {
        let detail = if promotion.source_format == "json_records" {
            format!("json_records as {}", promotion.schema_name)
        } else {
            format!("csv as {}", promotion.schema_name)
        };
        let Some(span) = promotion.binding_span else {
            continue;
        };
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            promotion.binding.clone(),
            detail,
            SYMBOL_KIND_VARIABLE,
            span,
            Vec::new(),
        );
    }

    for promotion in &program.config_promotions {
        let detail = format!("config as {}", promotion.schema_name);
        let Some(span) = promotion.binding_span else {
            continue;
        };
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            promotion.binding.clone(),
            detail,
            SYMBOL_KIND_VARIABLE,
            span,
            Vec::new(),
        );
    }

    for sample in &program.sample_generations {
        let children = sample
            .distributions
            .iter()
            .map(|distribution| {
                make_document_symbol_at_span(
                    &lines,
                    distribution.name.clone(),
                    format!(
                        "{} distribution {} [{}]",
                        distribution.kind, distribution.quantity_kind, distribution.display_unit
                    ),
                    SYMBOL_KIND_PROPERTY,
                    distribution.key_span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            sample.binding.clone(),
            format!("sample {}", sample.method),
            SYMBOL_KIND_VARIABLE,
            sample.binding_span,
            children,
        );
    }

    for transform in &program.table_transforms {
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            transform.binding.clone(),
            "table transform".to_owned(),
            SYMBOL_KIND_VARIABLE,
            transform.binding_span,
            Vec::new(),
        );
    }

    for request in &program.net_requests {
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            request.binding.clone(),
            format!("http {}", http_request_method_keyword(&request.method)),
            SYMBOL_KIND_VARIABLE,
            request.binding_span,
            Vec::new(),
        );
    }

    for system in &program.systems {
        let mut children = system
            .variables
            .iter()
            .map(|variable| {
                make_document_symbol_at_span(
                    &lines,
                    variable.name.clone(),
                    format!(
                        "{} {} [{}]",
                        variable.role, variable.quantity_kind, variable.display_unit
                    ),
                    SYMBOL_KIND_VARIABLE,
                    variable.span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        children.extend(system.equations.iter().map(|equation| {
            make_document_symbol_at_span(
                &lines,
                equation.left.clone(),
                format!("equation {}", equation.relation),
                SYMBOL_KIND_OPERATOR,
                equation.left_span,
                Vec::new(),
            )
        }));
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            system.name.clone(),
            "system".to_owned(),
            SYMBOL_KIND_CLASS,
            system.span,
            children,
        );
    }

    for domain in &program.domains {
        let mut children = domain
            .type_parameters
            .iter()
            .filter(|parameter| parameter.name_span != parameter.kind_span)
            .map(|parameter| {
                make_document_symbol_at_span(
                    &lines,
                    parameter.name.clone(),
                    format!("{} type parameter", parameter.kind),
                    SYMBOL_KIND_TYPE_PARAMETER,
                    parameter.name_span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        children.extend(domain.variables.iter().map(|variable| {
            make_document_symbol_at_span(
                &lines,
                variable.name.clone(),
                format!(
                    "{} {} [{}]",
                    variable.role, variable.quantity_kind, variable.display_unit
                ),
                SYMBOL_KIND_PROPERTY,
                variable.span,
                Vec::new(),
            )
        }));
        children.extend(domain.conservations.iter().map(|conservation| {
            make_document_symbol_at_span(
                &lines,
                "conservation".to_owned(),
                conservation.status.clone(),
                SYMBOL_KIND_OPERATOR,
                conservation.span,
                Vec::new(),
            )
        }));
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            domain.name.clone(),
            "domain".to_owned(),
            SYMBOL_KIND_INTERFACE,
            domain.span,
            children,
        );
    }

    for component in &program.component_templates {
        let mut children = component
            .ports
            .iter()
            .map(|port| {
                make_document_symbol_at_span(
                    &lines,
                    port.name.clone(),
                    format!("port {}", port.domain),
                    SYMBOL_KIND_PROPERTY,
                    port.span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        children.extend(component.parameters.iter().map(|parameter| {
            make_document_symbol_at_span(
                &lines,
                parameter.name.clone(),
                format!(
                    "parameter {} [{}]",
                    parameter.quantity_kind, parameter.display_unit
                ),
                SYMBOL_KIND_TYPE_PARAMETER,
                parameter.span,
                Vec::new(),
            )
        }));
        children.extend(component.inputs.iter().map(|input| {
            make_document_symbol_at_span(
                &lines,
                input.name.clone(),
                format!("input {} [{}]", input.quantity_kind, input.display_unit),
                SYMBOL_KIND_TYPE_PARAMETER,
                input.span,
                Vec::new(),
            )
        }));
        children.extend(component.local_expressions.iter().map(|local| {
            make_document_symbol_at_span(
                &lines,
                local.name.clone(),
                format!("local {} [{}]", local.quantity_kind, local.display_unit),
                SYMBOL_KIND_VARIABLE,
                local.span.unwrap_or(local.expression_span),
                Vec::new(),
            )
        }));
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            component.name.clone(),
            "component template".to_owned(),
            SYMBOL_KIND_CLASS,
            component.span,
            children,
        );
    }
    for component in &program.component_instances {
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            component.name.clone(),
            component
                .template_name
                .as_deref()
                .map(|template| format!("component instance of {template}"))
                .unwrap_or_else(|| "component instance".to_owned()),
            SYMBOL_KIND_OBJECT,
            component.span,
            Vec::new(),
        );
    }

    for connection in &program.connections {
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            format!("{} -> {}", connection.left, connection.right),
            format!("connect {}", connection.status),
            SYMBOL_KIND_OPERATOR,
            connection.left_span,
            Vec::new(),
        );
    }

    for assembly in &program.component_assemblies {
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            assembly.name.clone(),
            format!("assembly {}", assembly.status),
            SYMBOL_KIND_OBJECT,
            assembly.span,
            Vec::new(),
        );
    }

    for class_info in &program.classes {
        let mut children = class_info
            .fields
            .iter()
            .map(|field| {
                make_document_symbol_at_span(
                    &lines,
                    field.name.clone(),
                    format!("{} [{}]", field.quantity_kind, field.display_unit),
                    SYMBOL_KIND_PROPERTY,
                    field.span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        children.extend(class_info.validations.iter().map(|validation| {
            make_document_symbol_at_span(
                &lines,
                "validate".to_owned(),
                validation.status.clone(),
                SYMBOL_KIND_OPERATOR,
                validation.expression_span,
                Vec::new(),
            )
        }));
        children.extend(class_info.methods.iter().map(|method| {
            make_document_symbol_at_span(
                &lines,
                method.name.clone(),
                format!(
                    "method -> {} [{}]",
                    method.return_quantity_kind, method.return_display_unit
                ),
                SYMBOL_KIND_METHOD,
                method.span,
                Vec::new(),
            )
        }));
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            class_info.name.clone(),
            "class".to_owned(),
            SYMBOL_KIND_CLASS,
            class_info.span,
            children,
        );
    }

    for object in &program.class_objects {
        let children = object
            .fields
            .iter()
            .filter(|field| field.status != "copied")
            .map(|field| {
                make_document_symbol_at_span(
                    &lines,
                    field.name.clone(),
                    format!("{} [{}]", field.quantity_kind, field.display_unit),
                    SYMBOL_KIND_PROPERTY,
                    field.span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            object.name.clone(),
            format!("{} object", object.class_name),
            SYMBOL_KIND_OBJECT,
            object.span,
            children,
        );
    }

    for args_block in &program.args_blocks {
        let children = args_block
            .fields
            .iter()
            .map(|field| {
                make_document_symbol_at_span(
                    &lines,
                    field.name.clone(),
                    if field.display_unit.is_empty() {
                        field.type_name.clone()
                    } else {
                        format!("{} [{}]", field.type_name, field.display_unit)
                    },
                    SYMBOL_KIND_TYPE_PARAMETER,
                    field.span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            args_block.name.clone(),
            "args".to_owned(),
            SYMBOL_KIND_STRUCT,
            args_block.span,
            children,
        );
    }

    for export in &program.csv_exports {
        let children = export
            .fields
            .iter()
            .map(|field| {
                make_document_symbol_at_span(
                    &lines,
                    field.name.clone(),
                    format!("{} [{}]", field.quantity_kind, field.display_unit),
                    SYMBOL_KIND_PROPERTY,
                    field.expression_span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            export.source.clone(),
            format!("export {}", export.format),
            SYMBOL_KIND_OBJECT,
            export.source_span,
            children,
        );
    }

    for process in &program.process_runs {
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            process.binding.clone(),
            "run command".to_owned(),
            SYMBOL_KIND_VARIABLE,
            process.binding_span,
            Vec::new(),
        );
    }

    for test in &program.tests {
        let mut children = test
            .assertions
            .iter()
            .map(|assert| {
                let span = assert
                    .operator_span
                    .or(assert.left_span)
                    .or(assert.right_span)
                    .unwrap_or(assert.span);
                make_document_symbol_at_span(
                    &lines,
                    "assert".to_owned(),
                    format!("{} {} {}", assert.left, assert.operator, assert.right),
                    SYMBOL_KIND_OPERATOR,
                    span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        children.extend(test.goldens.iter().map(|golden| {
            make_document_symbol_at_span(
                &lines,
                golden.artifact.clone(),
                "golden".to_owned(),
                SYMBOL_KIND_KEY,
                golden.span,
                Vec::new(),
            )
        }));
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            test.name.clone(),
            "test".to_owned(),
            SYMBOL_KIND_FUNCTION,
            test.span,
            children,
        );
    }

    for command in &program.command_styles {
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            format!("{} {}", command.verb, command.target),
            command.status.clone(),
            SYMBOL_KIND_FUNCTION,
            command.target_span.unwrap_or(command.expression_span),
            Vec::new(),
        );
    }

    for suite in &program.expectation_suites {
        let children = suite
            .expectations
            .iter()
            .map(|expectation| {
                make_document_symbol_at_span(
                    &lines,
                    expectation.subject.clone(),
                    expectation.kind.clone(),
                    SYMBOL_KIND_KEY,
                    expectation.span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            suite.binding.clone(),
            format!("expect {}", suite.target),
            SYMBOL_KIND_OBJECT,
            suite.span,
            children,
        );
    }

    for block in &program.where_blocks {
        let children = block
            .bindings
            .iter()
            .map(|binding| {
                make_document_symbol_at_span(
                    &lines,
                    binding.name.clone(),
                    format!("{} [{}]", binding.quantity_kind, binding.display_unit),
                    SYMBOL_KIND_VARIABLE,
                    binding.span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            format!("where {}", block.line),
            "where".to_owned(),
            SYMBOL_KIND_OBJECT,
            block.span,
            children,
        );
    }

    for block in &program.with_blocks {
        let children = block
            .options
            .iter()
            .map(|option| {
                make_document_symbol_at_span(
                    &lines,
                    option.key.clone(),
                    option.status.clone(),
                    SYMBOL_KIND_KEY,
                    option.key_span,
                    Vec::new(),
                )
            })
            .collect::<Vec<_>>();
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            format!("with {}", block.line),
            "with".to_owned(),
            SYMBOL_KIND_OBJECT,
            block.span,
            children,
        );
    }

    mark_document_symbols_seen(&symbols, &mut seen);
    for binding in &program.typed_bindings {
        push_document_symbol_at_span(
            &mut symbols,
            &mut seen,
            &lines,
            binding.name.clone(),
            format!(
                "{} [{}]",
                binding.semantic_type.quantity_kind, binding.semantic_type.display_unit
            ),
            SYMBOL_KIND_VARIABLE,
            binding.span,
            Vec::new(),
        );
    }

    sort_document_symbols(&mut symbols);
    symbols
}

fn folding_ranges(source: &str) -> Vec<LspFoldingRange> {
    let lines = source_lines(source);
    let mut stack = Vec::<usize>::new();
    let mut ranges = Vec::<LspFoldingRange>::new();

    for (line_index, line) in lines.iter().enumerate() {
        for event in brace_events(line) {
            match event {
                '{' => stack.push(line_index),
                '}' => {
                    if let Some(start_line) = stack.pop() {
                        if line_index > start_line {
                            ranges.push(LspFoldingRange {
                                start_line,
                                end_line: line_index,
                                kind: Some("region".to_owned()),
                            });
                        }
                    }
                }
                _ => {}
            }
        }
    }

    ranges.sort_by_key(|range| (range.start_line, range.end_line));
    ranges.dedup_by(|right, left| {
        right.start_line == left.start_line
            && right.end_line == left.end_line
            && right.kind == left.kind
    });
    ranges
}

#[allow(clippy::too_many_arguments)]
fn push_document_symbol_at_span(
    symbols: &mut Vec<LspDocumentSymbol>,
    seen: &mut BTreeSet<(usize, String)>,
    lines: &[&str],
    name: String,
    detail: String,
    kind: u8,
    span: SourceSpan,
    children: Vec<LspDocumentSymbol>,
) {
    if !span.is_root_source() || span.line == 0 || !seen.insert((span.line, name.clone())) {
        return;
    }
    let symbol = make_document_symbol_at_span(lines, name, detail, kind, span, children);
    symbols.push(symbol);
}

fn make_document_symbol_at_span(
    lines: &[&str],
    name: String,
    detail: String,
    kind: u8,
    span: SourceSpan,
    children: Vec<LspDocumentSymbol>,
) -> LspDocumentSymbol {
    let mut symbol = make_document_symbol(lines, name.clone(), detail, kind, span.line, children);
    let line = line_index_from_one_based(lines, span.line);
    let Some(byte_start) = span.column.checked_sub(1) else {
        return symbol;
    };
    let Some(byte_length) = span.end.checked_sub(span.start) else {
        return symbol;
    };
    let Some(byte_end) = byte_start.checked_add(byte_length) else {
        return symbol;
    };
    if lines
        .get(line)
        .and_then(|source_line| source_line.get(byte_start..byte_end))
        .is_some()
    {
        symbol.selection_line = line;
        symbol.selection_character = utf16_len(&lines[line][..byte_start]);
        symbol.selection_end_line = line;
        symbol.selection_end_character = utf16_len(&lines[line][..byte_end]);
    }
    symbol
}

fn mark_document_symbols_seen(symbols: &[LspDocumentSymbol], seen: &mut BTreeSet<(usize, String)>) {
    for symbol in symbols {
        seen.insert((symbol.line + 1, symbol.name.clone()));
        mark_document_symbols_seen(&symbol.children, seen);
    }
}

fn make_document_symbol(
    lines: &[&str],
    name: String,
    detail: String,
    kind: u8,
    line_one_based: usize,
    mut children: Vec<LspDocumentSymbol>,
) -> LspDocumentSymbol {
    sort_document_symbols(&mut children);
    let line = line_index_from_one_based(lines, line_one_based);
    let character = first_non_whitespace_utf16(lines[line]);
    let mut end_line = block_end_line(lines, line).unwrap_or(line);
    for child in &children {
        if child.end_line > end_line {
            end_line = child.end_line;
        }
    }
    let end_character = line_end_character(lines, end_line);

    LspDocumentSymbol {
        name,
        detail,
        kind,
        line,
        character,
        end_line,
        end_character,
        selection_line: line,
        selection_character: character,
        selection_end_line: line,
        selection_end_character: character,
        children,
    }
}

fn sort_document_symbols(symbols: &mut [LspDocumentSymbol]) {
    symbols.sort_by(|left, right| {
        (left.line, left.character, &left.name).cmp(&(right.line, right.character, &right.name))
    });
    for symbol in symbols {
        sort_document_symbols(&mut symbol.children);
    }
}

fn source_lines(source: &str) -> Vec<&str> {
    let mut lines = source.lines().collect::<Vec<_>>();
    if lines.is_empty() {
        lines.push("");
    }
    lines
}

fn line_index_from_one_based(lines: &[&str], line: usize) -> usize {
    line.saturating_sub(1).min(lines.len().saturating_sub(1))
}

fn line_end_character(lines: &[&str], line: usize) -> usize {
    lines.get(line).map(|line| utf16_len(line)).unwrap_or(0)
}

fn first_non_whitespace_utf16(line: &str) -> usize {
    line.char_indices()
        .find(|(_, character)| !character.is_whitespace())
        .map(|(byte_index, _)| utf16_len(&line[..byte_index]))
        .unwrap_or(0)
}

fn block_end_line(lines: &[&str], start_line: usize) -> Option<usize> {
    if !brace_events(lines.get(start_line)?).contains(&'{') {
        return None;
    }
    let mut depth = 0usize;
    let mut opened = false;
    for (line_index, line) in lines.iter().enumerate().skip(start_line) {
        for event in brace_events(line) {
            match event {
                '{' => {
                    opened = true;
                    depth += 1;
                }
                '}' if opened => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some(line_index);
                    }
                }
                _ => {}
            }
        }
    }
    opened.then(|| lines.len().saturating_sub(1))
}

fn brace_events(line: &str) -> Vec<char> {
    let limit = comment_start(line).unwrap_or(line.len());
    let bytes = line.as_bytes();
    let mut events = Vec::new();
    let mut in_string = false;
    let mut index = 0usize;
    while index < limit {
        if bytes[index] == b'\\' && in_string {
            index += 2;
            continue;
        }
        if bytes[index] == b'"' {
            in_string = !in_string;
            index += 1;
            continue;
        }
        if !in_string {
            match bytes[index] {
                b'{' => events.push('{'),
                b'}' => events.push('}'),
                _ => {}
            }
        }
        index += 1;
    }
    events
}

fn semantic_modifiers_for_quantity(quantity_kind: &str) -> Vec<&'static str> {
    let mut modifiers = Vec::new();
    if quantity_kind.contains("TimeSeries") {
        modifiers.push("timeseries");
    }
    if quantity_kind.contains("Uncertain") || quantity_kind.contains("Interval") {
        modifiers.push("uncertain");
    }
    if is_model_quantity_kind(quantity_kind) {
        modifiers.push("model");
    }
    if quantity_kind.contains("Db") {
        modifiers.push("db");
    }
    if quantity_kind.contains("LinearOperator") {
        modifiers.push("solver");
    }
    if quantity_kind.contains("Table[Case") || quantity_kind.contains("CaseOutput") {
        modifiers.push("workflowStep");
    }
    modifiers
}

fn state_space_declaration_modifiers(role: &str) -> &'static [&'static str] {
    match role {
        "states" => &["declaration", "state", "solver"],
        "inputs" => &["declaration", "input", "solver"],
        "outputs" => &["declaration", "output", "solver"],
        _ => &["declaration", "solver"],
    }
}

fn state_space_role_label(role: &str) -> &'static str {
    match role {
        "states" => "state",
        "inputs" => "input",
        "outputs" => "output",
        _ => "state-space",
    }
}

fn state_space_vector_type_name(role: &str) -> &'static str {
    match role {
        "states" => "StateVector",
        "inputs" => "InputVector",
        "outputs" => "OutputVector",
        _ => "Vector",
    }
}

fn comment_semantic_modifiers(line: &str, comment_start: usize) -> &'static [&'static str] {
    if line[comment_start..].starts_with("///") {
        &["documentation"]
    } else {
        &[]
    }
}

fn stdlib_import_semantic_modifiers(target: &str) -> Vec<&'static str> {
    let mut modifiers = vec!["declaration", "imported"];
    if !target.starts_with("eng.") {
        return modifiers;
    }
    let Ok(registry) = bundled_module_registry() else {
        return modifiers;
    };
    let Some(module) = registry.modules.iter().find(|module| module.name == target) else {
        return modifiers;
    };
    modifiers.push("defaultLibrary");
    match module.status.as_str() {
        "planned" => modifiers.push("planned"),
        "internal" | "internal_planned" => modifiers.push("internal"),
        _ => {}
    }
    modifiers
}

fn is_model_quantity_kind(quantity_kind: &str) -> bool {
    quantity_kind.contains("Model")
        || quantity_kind.contains("Prediction")
        || quantity_kind.contains("TrainTestSplit")
        || quantity_kind.contains("LeakageLint")
}

fn is_structural_non_variable_declaration(
    program: &SemanticProgram,
    line: usize,
    name: &str,
) -> bool {
    program.schemas.iter().any(|schema| {
        schema.span.is_root_source()
            && schema
                .columns
                .iter()
                .any(|column| column.line == line && column.name == name)
    }) || program.state_space_type_blocks.iter().any(|block| {
        block.span.is_root_source()
            && block
                .members
                .iter()
                .any(|member| member.line == line && member.name == name)
    }) || program.systems.iter().any(|system| {
        system.span.is_root_source()
            && system.variables.iter().any(|variable| {
                variable.line == line && variable.name == name && variable.role == "parameter"
            })
    }) || program.domains.iter().any(|domain| {
        domain.span.is_root_source()
            && domain
                .variables
                .iter()
                .any(|variable| variable.line == line && variable.name == name)
    }) || program.component_symbols().any(|component| {
        component.span.is_root_source()
            && (component
                .ports
                .iter()
                .any(|port| port.line == line && port.name == name)
                || component
                    .parameters
                    .iter()
                    .any(|parameter| parameter.line == line && parameter.name == name)
                || component
                    .inputs
                    .iter()
                    .any(|input| input.line == line && input.name == name))
    }) || program.classes.iter().any(|class_info| {
        class_info.span.is_root_source()
            && class_info
                .fields
                .iter()
                .any(|field| field.line == line && field.name == name)
    }) || program.class_objects.iter().any(|object| {
        object.span.is_root_source()
            && object
                .fields
                .iter()
                .any(|field| field.line == line && field.name == name)
    }) || program.args_blocks.iter().any(|args_block| {
        args_block.span.is_root_source()
            && args_block
                .fields
                .iter()
                .any(|field| field.line == line && field.name == name)
    })
}

fn line_has_structural_declaration(program: &SemanticProgram, line: usize) -> bool {
    program.schemas.iter().any(|schema| {
        schema.span.is_root_source()
            && (schema.line == line
                || schema.columns.iter().any(|column| column.line == line)
                || schema
                    .constraints
                    .iter()
                    .any(|constraint| constraint.line == line)
                || schema
                    .missing_policies
                    .iter()
                    .any(|policy| policy.line == line))
    }) || program.state_space_type_blocks.iter().any(|block| {
        block.span.is_root_source()
            && (block.line == line || block.members.iter().any(|member| member.line == line))
    }) || program.systems.iter().any(|system| {
        system.span.is_root_source()
            && (system.line == line
                || system
                    .variables
                    .iter()
                    .any(|variable| variable.line == line))
    }) || program.domains.iter().any(|domain| {
        domain.span.is_root_source()
            && (domain.line == line
                || domain
                    .variables
                    .iter()
                    .any(|variable| variable.line == line)
                || domain
                    .conservations
                    .iter()
                    .any(|conservation| conservation.line == line))
    }) || program.component_symbols().any(|component| {
        component.span.is_root_source()
            && (component.line == line
                || component.ports.iter().any(|port| port.line == line)
                || component
                    .parameters
                    .iter()
                    .any(|parameter| parameter.line == line)
                || component.inputs.iter().any(|input| input.line == line)
                || component
                    .local_expressions
                    .iter()
                    .any(|local| local.line == line))
    }) || program.classes.iter().any(|class_info| {
        class_info.span.is_root_source()
            && (class_info.line == line
                || class_info.fields.iter().any(|field| field.line == line)
                || class_info
                    .validations
                    .iter()
                    .any(|validation| validation.line == line)
                || class_info.methods.iter().any(|method| method.line == line))
    }) || program.class_objects.iter().any(|object| {
        object.span.is_root_source()
            && (object.line == line
                || object.fields.iter().any(|field| field.line == line)
                || object
                    .validations
                    .iter()
                    .any(|validation| validation.line == line))
    }) || program.args_blocks.iter().any(|args_block| {
        args_block.span.is_root_source()
            && (args_block.line == line || args_block.fields.iter().any(|field| field.line == line))
    })
}

fn promotion_source_format_keywords(source_format: &str) -> &'static [&'static str] {
    match source_format {
        "json_records" => &["promote", "json", "records", "as"],
        "json" => &["promote", "json", "as"],
        "toml" => &["promote", "toml", "as"],
        _ => &["promote", "csv", "as"],
    }
}

fn config_promotion_format_keywords(format: &str) -> &'static [&'static str] {
    match format {
        "toml" => &["promote", "toml", "as"],
        _ => &["promote", "json", "as"],
    }
}

struct KnownSemanticSymbol {
    token_type: &'static str,
    modifiers: Vec<&'static str>,
}

impl KnownSemanticSymbol {
    fn user_type(token_type: &'static str) -> Self {
        Self {
            token_type,
            modifiers: Vec::new(),
        }
    }
}

struct WordTokenCatalogs<'a, 'value> {
    quantity_names: &'a BTreeSet<&'value str>,
    public_types: &'a BTreeSet<&'value str>,
    unit_ranges: &'a [(usize, usize)],
    units: &'a [&'value str],
    constant_keywords: &'a BTreeSet<&'value str>,
}

struct SemanticTokenBuilder<'a> {
    lines: Vec<&'a str>,
    tokens: Vec<LspSemanticToken>,
    token_keys: BTreeMap<(usize, usize, usize, String), usize>,
}

impl<'a> SemanticTokenBuilder<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            lines: source.lines().collect(),
            tokens: Vec::new(),
            token_keys: BTreeMap::new(),
        }
    }

    fn finish(mut self) -> LspSemanticTokens {
        self.split_string_tokens_around_nested_roles();
        self.tokens.sort();
        LspSemanticTokens {
            legend: semantic_legend(),
            tokens: self.tokens,
        }
    }

    fn split_string_tokens_around_nested_roles(&mut self) {
        let mut occupied_by_line = BTreeMap::<usize, Vec<(usize, usize)>>::new();
        for token in &self.tokens {
            if token.token_type == "string" || token.length == 0 {
                continue;
            }
            occupied_by_line
                .entry(token.line)
                .or_default()
                .push((token.start, token.start.saturating_add(token.length)));
        }
        for ranges in occupied_by_line.values_mut() {
            ranges.sort_unstable();
            let mut merged = Vec::<(usize, usize)>::with_capacity(ranges.len());
            for (start, end) in ranges.drain(..) {
                if let Some((_, previous_end)) = merged.last_mut() {
                    if start <= *previous_end {
                        *previous_end = (*previous_end).max(end);
                        continue;
                    }
                }
                merged.push((start, end));
            }
            *ranges = merged;
        }

        let mut normalized = Vec::with_capacity(self.tokens.len());
        for token in std::mem::take(&mut self.tokens) {
            if token.token_type != "string" {
                normalized.push(token);
                continue;
            }
            let token_end = token.start.saturating_add(token.length);
            let Some(occupied) = occupied_by_line.get(&token.line) else {
                normalized.push(token);
                continue;
            };
            let mut cursor = token.start;
            let mut overlapped = false;
            for &(occupied_start, occupied_end) in occupied {
                if occupied_end <= cursor {
                    continue;
                }
                if occupied_start >= token_end {
                    break;
                }
                overlapped = true;
                if occupied_start > cursor {
                    let mut segment = token.clone();
                    segment.start = cursor;
                    segment.length = occupied_start.min(token_end) - cursor;
                    normalized.push(segment);
                }
                cursor = cursor.max(occupied_end.min(token_end));
                if cursor >= token_end {
                    break;
                }
            }
            if !overlapped {
                normalized.push(token);
            } else if cursor < token_end {
                let mut segment = token;
                segment.start = cursor;
                segment.length = token_end - cursor;
                normalized.push(segment);
            }
        }
        self.tokens = normalized;
        self.rebuild_token_keys();
    }

    fn add_lexical_tokens(&mut self) {
        let quantity_names = all_quantity_completions()
            .iter()
            .map(|quantity| quantity.quantity_kind)
            .collect::<BTreeSet<_>>();
        let public_types = PUBLIC_TYPE_COMPLETIONS
            .iter()
            .map(|(type_name, _)| public_type_completion_base(type_name))
            .collect::<BTreeSet<_>>();
        let generic_type_bases = PUBLIC_TYPE_COMPLETIONS
            .iter()
            .filter_map(|(type_name, _)| public_generic_type_base(type_name))
            .collect::<BTreeSet<_>>();
        let constant_keywords = editor_constant_keywords()
            .into_iter()
            .collect::<BTreeSet<_>>();
        let units = {
            let mut units = all_unit_infos()
                .iter()
                .map(|unit| unit.symbol)
                .collect::<Vec<_>>();
            units.sort_by_key(|unit| std::cmp::Reverse(unit.len()));
            units
        };

        for line_index in 0..self.lines.len() {
            let line = self.lines[line_index];
            let comment_start_index = comment_start(line);
            if let Some(comment_start) = comment_start_index {
                self.push_byte_range(
                    line_index,
                    comment_start,
                    line.len().saturating_sub(comment_start),
                    "comment",
                    comment_semantic_modifiers(line, comment_start),
                );
            }
            self.scan_string_tokens(line_index, comment_start_index.unwrap_or(line.len()));
            self.scan_string_interpolation_tokens(
                line_index,
                comment_start_index.unwrap_or(line.len()),
                &units,
            );

            for (start, end) in code_ranges(line) {
                let unit_ranges = self.scan_unit_tokens(line_index, start, end, &units);
                self.scan_word_tokens(
                    line_index,
                    start,
                    end,
                    WordTokenCatalogs {
                        quantity_names: &quantity_names,
                        public_types: &public_types,
                        unit_ranges: &unit_ranges,
                        units: &units,
                        constant_keywords: &constant_keywords,
                    },
                );
                self.scan_workflow_status_condition_tokens(line_index, start, end);
                self.scan_legacy_declaration_names(line_index, start, end);
                let hyphenated_ranges = self.scan_hyphenated_workflow_builtin_tokens(
                    line_index,
                    start,
                    end,
                    &constant_keywords,
                );
                self.scan_generic_type_tokens(line_index, start, end, &generic_type_bases);
                let number_ranges = self.scan_number_tokens(line_index, start, end, &unit_ranges);
                let mut operator_excluded_ranges = unit_ranges;
                operator_excluded_ranges.extend(hyphenated_ranges);
                operator_excluded_ranges.extend(number_ranges);
                self.scan_symbol_operator_tokens(line_index, start, end, &operator_excluded_ranges);
            }
        }
    }

    fn scan_string_tokens(&mut self, line_index: usize, end: usize) {
        let line = self.lines[line_index];
        let bytes = line.as_bytes();
        let end = end.min(bytes.len());
        let mut index = 0usize;
        while index < end {
            if bytes[index] != b'"' {
                index += 1;
                continue;
            }
            let token_start = index;
            index += 1;
            while index < end {
                if bytes[index] == b'\\' {
                    index = (index + 2).min(end);
                    continue;
                }
                if bytes[index] == b'"' {
                    index += 1;
                    break;
                }
                index += 1;
            }
            self.push_byte_range(line_index, token_start, index - token_start, "string", &[]);
        }
    }

    fn scan_string_interpolation_tokens(&mut self, line_index: usize, end: usize, units: &[&str]) {
        let Some(line) = self.lines.get(line_index).copied() else {
            return;
        };
        for (literal_start, literal_end) in string_literal_byte_ranges(line) {
            if literal_start >= end {
                continue;
            }
            let literal_end = literal_end.min(end);
            if literal_end <= literal_start + '"'.len_utf8() {
                continue;
            }
            let content_start = literal_start + '"'.len_utf8();
            let content_end = literal_end.saturating_sub('"'.len_utf8());
            if content_start > content_end {
                continue;
            }
            let Some(content) = line.get(content_start..content_end) else {
                continue;
            };
            let mut cursor = 0usize;
            while let Some(open_offset) = content[cursor..].find('{') {
                let open = cursor + open_offset;
                let field_start = open + '{'.len_utf8();
                if content[field_start..].starts_with('{') {
                    cursor = field_start + '{'.len_utf8();
                    continue;
                }
                let Some(close_offset) = content[field_start..].find('}') else {
                    break;
                };
                let close = field_start + close_offset;
                let field = &content[field_start..close];
                self.scan_string_interpolation_field_tokens(
                    line_index,
                    field,
                    content_start + field_start,
                    units,
                );
                cursor = close + '}'.len_utf8();
            }
        }
    }

    fn scan_string_interpolation_field_tokens(
        &mut self,
        line_index: usize,
        field: &str,
        field_line_offset: usize,
        units: &[&str],
    ) {
        let expression_end = field.find(':').unwrap_or(field.len());
        self.scan_string_interpolation_expression_tokens(
            line_index,
            &field[..expression_end],
            field_line_offset,
        );
        let Some(colon) = field.find(':') else {
            return;
        };
        let spec_start = colon + ':'.len_utf8();
        let spec = &field[spec_start..];
        let mut cursor = leading_whitespace_len(spec);
        if spec[cursor..].starts_with('.') {
            cursor += '.'.len_utf8();
            let digit_start = cursor;
            cursor += spec[cursor..]
                .chars()
                .take_while(|character| character.is_ascii_digit())
                .map(char::len_utf8)
                .sum::<usize>();
            if cursor > digit_start {
                self.push_byte_range(
                    line_index,
                    field_line_offset + spec_start + digit_start,
                    cursor - digit_start,
                    "number",
                    &[],
                );
            }
        }
        self.scan_unit_tokens(
            line_index,
            field_line_offset + spec_start + cursor,
            field_line_offset + field.len(),
            units,
        );
    }

    fn scan_string_interpolation_expression_tokens(
        &mut self,
        line_index: usize,
        expression: &str,
        expression_line_offset: usize,
    ) {
        let bytes = expression.as_bytes();
        let mut index = 0usize;
        while index < bytes.len() {
            if !is_ident_start(bytes[index]) {
                index += 1;
                continue;
            }
            let mut segments = Vec::<(usize, usize)>::new();
            let mut segment_start = index;
            loop {
                let mut segment_end = segment_start + 1;
                while segment_end < bytes.len() && is_ident_byte(bytes[segment_end]) {
                    segment_end += 1;
                }
                segments.push((segment_start, segment_end));
                if segment_end + 1 < bytes.len()
                    && bytes[segment_end] == b'.'
                    && is_ident_start(bytes[segment_end + 1])
                {
                    segment_start = segment_end + 1;
                    continue;
                }
                index = segment_end;
                break;
            }
            for (segment_index, (start, end)) in segments.iter().copied().enumerate() {
                let token_type = if segment_index == 0 && &expression[start..end] == "args" {
                    "parameter"
                } else if segment_index == 0 {
                    "variable"
                } else {
                    "property"
                };
                self.push_byte_range(
                    line_index,
                    expression_line_offset + start,
                    end - start,
                    token_type,
                    &[],
                );
            }
        }
    }

    fn scan_word_tokens(
        &mut self,
        line_index: usize,
        start: usize,
        end: usize,
        catalogs: WordTokenCatalogs<'_, '_>,
    ) {
        let WordTokenCatalogs {
            quantity_names,
            public_types,
            unit_ranges,
            units,
            constant_keywords,
        } = catalogs;
        let line = self.lines[line_index];
        let bytes = line.as_bytes();
        let mut index = start;
        while index < end {
            if index < bytes.len() && is_ident_start(bytes[index]) {
                let token_start = index;
                index += 1;
                while index < end && index < bytes.len() && is_ident_byte(bytes[index]) {
                    index += 1;
                }
                let token = &line[token_start..index];
                if unit_ranges
                    .iter()
                    .any(|(left, right)| ranges_overlap(token_start, index, *left, *right))
                    || is_unit_denominator_token(line, token_start, token, units)
                {
                    continue;
                }
                if let Some(token_type) =
                    dotted_identifier_segment_token_type(line, token_start, index)
                {
                    let modifiers =
                        dotted_identifier_segment_modifiers_for_line(line, token_start, index);
                    self.push_byte_range(
                        line_index,
                        token_start,
                        index - token_start,
                        token_type,
                        modifiers,
                    );
                    continue;
                }
                if is_identifier_label_token(line, index) {
                    continue;
                }
                if is_object_copy_source_token(line, token_start, index) {
                    self.push_byte_range(
                        line_index,
                        token_start,
                        index - token_start,
                        "variable",
                        &["model"],
                    );
                    continue;
                }
                if WORKFLOW_BUILTIN_KEYWORDS.contains(&token)
                    || DIMENSIONLESS_MATH_FUNCTIONS.contains(&token)
                    || is_percentile_statistic(token)
                    || EDITOR_LEGACY_WORKFLOW_BUILTIN_ALIASES.contains(&token)
                {
                    let (token_type, modifiers) = workflow_builtin_semantic_class(
                        line,
                        token,
                        token_start,
                        index,
                        constant_keywords,
                    );
                    self.push_byte_range(
                        line_index,
                        token_start,
                        index - token_start,
                        token_type,
                        modifiers,
                    );
                } else if COMPLETION_KEYWORDS.contains(&token) {
                    if next_non_whitespace_after(line, index) == Some('(')
                        || is_model_value_operand(line, token, token_start, index)
                    {
                        continue;
                    }
                    self.push_byte_range(
                        line_index,
                        token_start,
                        index - token_start,
                        "keyword",
                        keyword_modifiers_for_line(line, token, token_start),
                    );
                } else if constant_keywords.contains(token) {
                    self.push_byte_range(
                        line_index,
                        token_start,
                        index - token_start,
                        "keyword",
                        language_constant_modifiers_for_line(line, token, token_start),
                    );
                } else if quantity_names.contains(token) {
                    self.push_byte_range(
                        line_index,
                        token_start,
                        index - token_start,
                        "type",
                        &["quantity"],
                    );
                } else if public_types.contains(token) {
                    if previous_identifier_before(line, token_start) == Some("as") {
                        continue;
                    }
                    self.push_byte_range(line_index, token_start, index - token_start, "type", &[]);
                }
                continue;
            }
            index += 1;
        }
    }

    fn scan_workflow_status_condition_tokens(
        &mut self,
        line_index: usize,
        start: usize,
        end: usize,
    ) {
        let line = self.lines[line_index];
        let bytes = line.as_bytes();
        let mut cursor = skip_ascii_whitespace(bytes, start, end);
        let status_end = cursor.saturating_add("status".len());
        if status_end > end
            || line.get(cursor..status_end) != Some("status")
            || !is_identifier_boundary(line, cursor, status_end)
        {
            return;
        }
        cursor = skip_ascii_whitespace(bytes, status_end, end);
        let operator_end = cursor.saturating_add(2);
        let Some(operator) = line.get(cursor..operator_end) else {
            return;
        };
        if !matches!(operator, "==" | "!=") {
            return;
        }
        cursor = skip_ascii_whitespace(bytes, operator_end, end);
        if cursor >= end || cursor >= bytes.len() || !is_ident_start(bytes[cursor]) {
            return;
        }
        let value_start = cursor;
        cursor += 1;
        while cursor < end && cursor < bytes.len() && is_ident_byte(bytes[cursor]) {
            cursor += 1;
        }
        let value = &line[value_start..cursor];
        if !is_workflow_status_literal(value) {
            return;
        }
        self.push_byte_range(
            line_index,
            status_end - "status".len(),
            "status".len(),
            "property",
            &["workflowStep"],
        );
        self.push_byte_range(
            line_index,
            value_start,
            cursor - value_start,
            "keyword",
            &["workflowStep"],
        );
    }

    fn scan_legacy_declaration_names(&mut self, line_index: usize, start: usize, end: usize) {
        let line = self.lines[line_index];
        let bytes = line.as_bytes();
        for keyword in ["script", "struct"] {
            let mut search_start = start;
            while search_start < end {
                let Some(relative_start) = line[search_start..end].find(keyword) else {
                    break;
                };
                let keyword_start = search_start + relative_start;
                let keyword_end = keyword_start + keyword.len();
                search_start = keyword_end;
                if !is_identifier_boundary(line, keyword_start, keyword_end) {
                    continue;
                }
                let name_start = skip_ascii_whitespace(bytes, keyword_end, end);
                if name_start >= end
                    || name_start >= bytes.len()
                    || !is_ident_start(bytes[name_start])
                {
                    continue;
                }
                let mut name_end = name_start + 1;
                while name_end < end && name_end < bytes.len() && is_ident_byte(bytes[name_end]) {
                    name_end += 1;
                }
                self.push_byte_range(
                    line_index,
                    name_start,
                    name_end - name_start,
                    "class",
                    &["declaration", "deprecated"],
                );
            }
        }
    }

    fn scan_generic_type_tokens(
        &mut self,
        line_index: usize,
        start: usize,
        end: usize,
        generic_type_bases: &BTreeSet<&str>,
    ) {
        let line = self.lines[line_index];
        let bytes = line.as_bytes();
        let mut index = start;
        while index < end {
            if index >= bytes.len() || !is_ident_start(bytes[index]) {
                index += 1;
                continue;
            }

            let base_start = index;
            index += 1;
            while index < end && index < bytes.len() && is_ident_byte(bytes[index]) {
                index += 1;
            }
            let base = &line[base_start..index];
            if !generic_type_bases.contains(base) {
                continue;
            }

            let mut cursor = skip_ascii_whitespace(bytes, index, end);
            if cursor >= end || cursor >= bytes.len() || bytes[cursor] != b'[' {
                continue;
            }
            cursor += 1;
            let mut bracket_depth = 1usize;
            while cursor < end && cursor < bytes.len() && bracket_depth > 0 {
                match bytes[cursor] {
                    b'[' => {
                        bracket_depth += 1;
                        cursor += 1;
                    }
                    b']' => {
                        bracket_depth -= 1;
                        cursor += 1;
                    }
                    byte if is_ident_start(byte) => {
                        let argument_start = cursor;
                        cursor += 1;
                        while cursor < end && cursor < bytes.len() && is_ident_byte(bytes[cursor]) {
                            cursor += 1;
                        }
                        self.push_byte_range(
                            line_index,
                            argument_start,
                            cursor - argument_start,
                            "type",
                            &[],
                        );
                    }
                    _ => {
                        cursor += 1;
                    }
                }
            }
        }
    }

    fn scan_hyphenated_workflow_builtin_tokens(
        &mut self,
        line_index: usize,
        start: usize,
        end: usize,
        constant_keywords: &BTreeSet<&str>,
    ) -> Vec<(usize, usize)> {
        let line = self.lines[line_index];
        let mut occupied = Vec::new();
        for token in HYPHENATED_WORKFLOW_BUILTIN_KEYWORDS {
            let mut search_start = start;
            while search_start < end {
                let Some(relative_start) = line[search_start..end].find(token) else {
                    break;
                };
                let token_start = search_start + relative_start;
                let token_end = token_start + token.len();
                if is_identifier_boundary(line, token_start, token_end) {
                    let (token_type, modifiers) = workflow_builtin_semantic_class(
                        line,
                        token,
                        token_start,
                        token_end,
                        constant_keywords,
                    );
                    self.push_byte_range(
                        line_index,
                        token_start,
                        token.len(),
                        token_type,
                        modifiers,
                    );
                    occupied.push((token_start, token_end));
                }
                search_start = token_end;
            }
        }
        occupied
    }

    fn scan_unit_tokens(
        &mut self,
        line_index: usize,
        start: usize,
        end: usize,
        units: &[&str],
    ) -> Vec<(usize, usize)> {
        let line = self.lines[line_index];
        let mut occupied = Vec::<(usize, usize)>::new();
        for unit in units {
            let mut search_start = start;
            while search_start < end {
                let Some(relative) = line[search_start..end].find(unit) else {
                    break;
                };
                let unit_start = search_start + relative;
                let unit_end = unit_start + unit.len();
                search_start = unit_end;
                if !is_unit_boundary(line, unit_start, unit_end) {
                    continue;
                }
                if *unit == "1"
                    && !is_dimensionless_unit_annotation(line, unit_start, unit_end)
                    && !is_dimensionless_literal_unit(line, unit_start)
                {
                    continue;
                }
                if is_identifier_label_token(line, unit_end) {
                    continue;
                }
                let after_unit = skip_ascii_whitespace(line.as_bytes(), unit_end, end);
                if after_unit < end
                    && line
                        .as_bytes()
                        .get(after_unit)
                        .is_some_and(|byte| *byte == b'(')
                {
                    continue;
                }
                if occupied
                    .iter()
                    .any(|(left, right)| ranges_overlap(unit_start, unit_end, *left, *right))
                {
                    continue;
                }
                occupied.push((unit_start, unit_end));
                self.push_byte_range(line_index, unit_start, unit.len(), "type", &["unit"]);
            }
        }
        occupied
    }

    fn scan_number_tokens(
        &mut self,
        line_index: usize,
        start: usize,
        end: usize,
        excluded_ranges: &[(usize, usize)],
    ) -> Vec<(usize, usize)> {
        let line = self.lines[line_index];
        let bytes = line.as_bytes();
        let mut index = start;
        let mut occupied = Vec::new();
        while index < end {
            if index < bytes.len() && bytes[index].is_ascii_digit() {
                let token_start = index;
                index += 1;
                while index < end && index < bytes.len() && bytes[index].is_ascii_digit() {
                    index += 1;
                }
                if index + 1 < end
                    && index + 1 < bytes.len()
                    && bytes[index] == b'.'
                    && bytes[index + 1].is_ascii_digit()
                {
                    index += 1;
                    while index < end && index < bytes.len() && bytes[index].is_ascii_digit() {
                        index += 1;
                    }
                }
                if index < end && index < bytes.len() && matches!(bytes[index], b'e' | b'E') {
                    let mut exponent_end = index + 1;
                    if exponent_end < end
                        && exponent_end < bytes.len()
                        && matches!(bytes[exponent_end], b'+' | b'-')
                    {
                        exponent_end += 1;
                    }
                    let exponent_digits = exponent_end;
                    while exponent_end < end
                        && exponent_end < bytes.len()
                        && bytes[exponent_end].is_ascii_digit()
                    {
                        exponent_end += 1;
                    }
                    if exponent_end > exponent_digits {
                        index = exponent_end;
                    }
                }
                if !is_number_token_boundary(line, token_start, index) {
                    continue;
                }
                if line.get(token_start..index) == Some("1")
                    && is_dimensionless_unit_annotation(line, token_start, index)
                {
                    self.push_byte_range(
                        line_index,
                        token_start,
                        index - token_start,
                        "type",
                        &["unit"],
                    );
                    occupied.push((token_start, index));
                    continue;
                }
                if !excluded_ranges
                    .iter()
                    .any(|(left, right)| ranges_overlap(token_start, index, *left, *right))
                {
                    self.push_byte_range(
                        line_index,
                        token_start,
                        index - token_start,
                        "number",
                        &[],
                    );
                    occupied.push((token_start, index));
                }
                continue;
            }
            index += 1;
        }
        occupied
    }

    fn scan_symbol_operator_tokens(
        &mut self,
        line_index: usize,
        start: usize,
        end: usize,
        excluded_ranges: &[(usize, usize)],
    ) {
        const SYMBOL_OPERATORS: &[&[u8]] = &[
            b"->", b"==", b"!=", b">=", b"<=", b"=", b"+", b"-", b"*", b"/", b">", b"<",
        ];

        let line = self.lines[line_index];
        let bytes = line.as_bytes();
        let mut index = start;
        let end = end.min(bytes.len());
        while index < end {
            let mut matched = false;
            for operator in SYMBOL_OPERATORS {
                let operator_end = index + operator.len();
                if operator_end > end || &bytes[index..operator_end] != *operator {
                    continue;
                }
                matched = true;
                if !excluded_ranges
                    .iter()
                    .any(|(left, right)| ranges_overlap(index, operator_end, *left, *right))
                {
                    self.push_byte_range(line_index, index, operator.len(), "operator", &[]);
                }
                index = operator_end;
                break;
            }
            if !matched {
                index += 1;
            }
        }
    }

    fn push_keywords_on_line(
        &mut self,
        line_one_based: usize,
        labels: &[&str],
        modifiers: &[&str],
    ) {
        for label in labels {
            self.push_on_line(line_one_based, label, "keyword", modifiers);
        }
    }

    fn push_on_line(
        &mut self,
        line_one_based: usize,
        label: &str,
        token_type: &str,
        modifiers: &[&str],
    ) {
        if label.trim().is_empty() {
            return;
        }
        let Some(line_index) = line_one_based.checked_sub(1) else {
            return;
        };
        let Some(line) = self.lines.get(line_index).copied() else {
            return;
        };
        let candidates = token_candidates(label);
        for candidate in candidates {
            if let Some(start) = find_token_in_line(line, &candidate) {
                self.push_byte_range(line_index, start, candidate.len(), token_type, modifiers);
                return;
            }
        }
    }

    fn push_within_span(
        &mut self,
        span: SourceSpan,
        label: &str,
        token_type: &str,
        modifiers: &[&str],
    ) {
        if !span.is_root_source() || label.trim().is_empty() {
            return;
        }
        let Some(line_index) = span.line.checked_sub(1) else {
            return;
        };
        let Some(byte_start) = span.column.checked_sub(1) else {
            return;
        };
        let Some(byte_length) = span.end.checked_sub(span.start) else {
            return;
        };
        let Some(byte_end) = byte_start.checked_add(byte_length) else {
            return;
        };
        let Some(source_range) = self
            .lines
            .get(line_index)
            .and_then(|line| line.get(byte_start..byte_end))
        else {
            return;
        };
        for candidate in token_candidates(label) {
            if let Some(relative_start) = find_token_in_line(source_range, &candidate) {
                self.push_byte_range(
                    line_index,
                    byte_start + relative_start,
                    candidate.len(),
                    token_type,
                    modifiers,
                );
                return;
            }
        }
    }

    fn push_type_identifiers_within_span(
        &mut self,
        span: SourceSpan,
        type_name: &str,
        modifiers: &[&str],
    ) {
        self.push_type_identifiers_within_span_impl(span, type_name, modifiers, false);
    }

    fn push_all_type_identifiers_within_span(
        &mut self,
        span: SourceSpan,
        type_name: &str,
        modifiers: &[&str],
    ) {
        self.push_type_identifiers_within_span_impl(span, type_name, modifiers, true);
    }

    fn push_type_identifiers_within_span_impl(
        &mut self,
        span: SourceSpan,
        type_name: &str,
        modifiers: &[&str],
        modify_all_identifiers: bool,
    ) {
        if !span.is_root_source() {
            return;
        }
        let identifier_labels = |value: &str| {
            value
                .split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
                .filter(|label| is_simple_identifier_segment(label) && *label != "of")
                .map(str::to_owned)
                .collect::<BTreeSet<_>>()
        };
        let labels = identifier_labels(type_name);
        if labels.is_empty() {
            return;
        }
        let trimmed_type = type_name.trim();
        let modifier_labels = if is_simple_identifier_segment(trimmed_type) {
            BTreeSet::from([trimmed_type.to_owned()])
        } else if let Some((_, quantity)) = trimmed_type.rsplit_once(" of ") {
            identifier_labels(quantity)
        } else {
            BTreeSet::new()
        };
        let Some(line_index) = span.line.checked_sub(1) else {
            return;
        };
        let Some(byte_start) = span.column.checked_sub(1) else {
            return;
        };
        let Some(byte_length) = span.end.checked_sub(span.start) else {
            return;
        };
        let Some(byte_end) = byte_start.checked_add(byte_length) else {
            return;
        };
        let Some(source_range) = self
            .lines
            .get(line_index)
            .and_then(|line| line.get(byte_start..byte_end))
        else {
            return;
        };
        let bytes = source_range.as_bytes();
        let mut index = 0usize;
        while index < bytes.len() {
            if !is_ident_start(bytes[index]) {
                index += 1;
                continue;
            }
            let token_start = index;
            index += 1;
            while index < bytes.len() && is_ident_byte(bytes[index]) {
                index += 1;
            }
            let token = &source_range[token_start..index];
            if labels.contains(token) {
                let token_modifiers = if modify_all_identifiers || modifier_labels.contains(token) {
                    modifiers
                } else {
                    &[]
                };
                self.push_byte_range(
                    line_index,
                    byte_start + token_start,
                    index - token_start,
                    "type",
                    token_modifiers,
                );
            }
        }
    }

    fn push_named_span(
        &mut self,
        span: SourceSpan,
        label: &str,
        token_type: &str,
        modifiers: &[&str],
    ) {
        if !span.is_root_source() {
            return;
        }
        let Some(line_index) = span.line.checked_sub(1) else {
            return;
        };
        let Some(byte_start) = span.column.checked_sub(1) else {
            return;
        };
        let Some(byte_length) = span.end.checked_sub(span.start) else {
            return;
        };
        let Some(byte_end) = byte_start.checked_add(byte_length) else {
            return;
        };
        let matches_label = self
            .lines
            .get(line_index)
            .and_then(|line| line.get(byte_start..byte_end))
            == Some(label);
        if matches_label {
            self.push_byte_range(line_index, byte_start, byte_length, token_type, modifiers);
        } else {
            self.push_on_line(span.line, label, token_type, modifiers);
        }
    }

    fn push_atomic_named_span(
        &mut self,
        span: SourceSpan,
        label: &str,
        token_type: &str,
        modifiers: &[&str],
    ) {
        if !span.is_root_source() {
            return;
        }
        let Some(line_index) = span.line.checked_sub(1) else {
            return;
        };
        let Some(byte_start) = span.column.checked_sub(1) else {
            return;
        };
        let Some(byte_length) = span.end.checked_sub(span.start) else {
            return;
        };
        let Some(byte_end) = byte_start.checked_add(byte_length) else {
            return;
        };
        if self
            .lines
            .get(line_index)
            .and_then(|line| line.get(byte_start..byte_end))
            != Some(label)
        {
            self.push_on_line(span.line, label, token_type, modifiers);
            return;
        }
        self.remove_tokens_within_byte_range(line_index, byte_start, byte_length);
        self.push_byte_range(line_index, byte_start, byte_length, token_type, modifiers);
    }

    fn push_preferred_named_span(
        &mut self,
        span: SourceSpan,
        label: &str,
        token_type: &str,
        modifiers: &[&str],
    ) {
        if !span.is_root_source() {
            return;
        }
        let Some(line_index) = span.line.checked_sub(1) else {
            return;
        };
        let Some(byte_start) = span.column.checked_sub(1) else {
            return;
        };
        let Some(byte_length) = span.end.checked_sub(span.start) else {
            return;
        };
        let Some(byte_end) = byte_start.checked_add(byte_length) else {
            return;
        };
        if self
            .lines
            .get(line_index)
            .and_then(|line| line.get(byte_start..byte_end))
            != Some(label)
        {
            return;
        }
        self.remove_tokens_at_byte_range(line_index, byte_start, byte_length);
        self.push_byte_range(line_index, byte_start, byte_length, token_type, modifiers);
    }

    fn remove_tokens_at_byte_range(&mut self, line: usize, byte_start: usize, byte_length: usize) {
        let Some(line_text) = self.lines.get(line).copied() else {
            return;
        };
        let Some(byte_end) = byte_start.checked_add(byte_length) else {
            return;
        };
        if byte_end > line_text.len() {
            return;
        }
        let start = utf16_len(&line_text[..byte_start]);
        let length = utf16_len(&line_text[byte_start..byte_end]);
        if !self
            .tokens
            .iter()
            .any(|token| token.line == line && token.start == start && token.length == length)
        {
            return;
        }
        self.tokens
            .retain(|token| token.line != line || token.start != start || token.length != length);
        self.rebuild_token_keys();
    }

    fn remove_tokens_within_byte_range(
        &mut self,
        line: usize,
        byte_start: usize,
        byte_length: usize,
    ) {
        let Some(line_text) = self.lines.get(line).copied() else {
            return;
        };
        let Some(byte_end) = byte_start.checked_add(byte_length) else {
            return;
        };
        if byte_end > line_text.len() {
            return;
        }
        let start = utf16_len(&line_text[..byte_start]);
        let end = start + utf16_len(&line_text[byte_start..byte_end]);
        self.tokens.retain(|token| {
            token.line != line
                || token.start < start
                || token.start.saturating_add(token.length) > end
        });
        self.rebuild_token_keys();
    }

    fn rebuild_token_keys(&mut self) {
        self.token_keys.clear();
        for (index, token) in self.tokens.iter().enumerate() {
            self.token_keys.insert(
                (
                    token.line,
                    token.start,
                    token.length,
                    token.token_type.clone(),
                ),
                index,
            );
        }
    }

    fn push_phrase_token_on_line(
        &mut self,
        line_one_based: usize,
        phrase: &str,
        label: &str,
        token_type: &str,
        modifiers: &[&str],
    ) {
        if phrase.trim().is_empty() || label.trim().is_empty() {
            return;
        }
        let Some(line_index) = line_one_based.checked_sub(1) else {
            return;
        };
        let Some(line) = self.lines.get(line_index).copied() else {
            return;
        };
        let Some(label_offset) = phrase.find(label) else {
            return;
        };
        let mut search_start = 0usize;
        while search_start <= line.len() {
            let Some(relative) = line[search_start..].find(phrase) else {
                break;
            };
            let phrase_start = search_start + relative;
            let phrase_end = phrase_start + phrase.len();
            search_start = phrase_end;
            if !is_identifier_boundary(line, phrase_start, phrase_end) {
                continue;
            }
            let token_start = phrase_start + label_offset;
            if !is_identifier_boundary(line, token_start, token_start + label.len()) {
                continue;
            }
            self.push_byte_range(line_index, token_start, label.len(), token_type, modifiers);
            return;
        }
    }

    fn push_identifier_path_on_line(
        &mut self,
        line_one_based: usize,
        path: &str,
        modifiers: &[&str],
    ) {
        let path = path.trim();
        if !is_simple_identifier_path(path) {
            return;
        }
        let Some(line_index) = line_one_based.checked_sub(1) else {
            return;
        };
        let Some(line) = self.lines.get(line_index).copied() else {
            return;
        };
        let mut search_start = 0usize;
        while search_start <= line.len() {
            let Some(relative) = line[search_start..].find(path) else {
                break;
            };
            let path_start = search_start + relative;
            let path_end = path_start + path.len();
            search_start = path_end;
            if !is_identifier_boundary(line, path_start, path_end) {
                continue;
            }
            self.push_identifier_path_segments(
                line_index, path_start, path, None, false, modifiers,
            );
        }
    }

    fn push_preferred_identifier_path_span(
        &mut self,
        span: SourceSpan,
        path: &str,
        terminal_token_type: Option<&str>,
        modifiers: &[&str],
    ) -> bool {
        // A compiler span from another file is authoritative. Treat it as
        // handled so callers never fall back to searching the active line.
        if !span.is_root_source() {
            return true;
        }
        let path = path.trim();
        if !is_simple_identifier_path(path) {
            return false;
        }
        let Some(line_index) = span.line.checked_sub(1) else {
            return false;
        };
        let Some(byte_start) = span.column.checked_sub(1) else {
            return false;
        };
        let Some(byte_length) = span.end.checked_sub(span.start) else {
            return false;
        };
        let Some(byte_end) = byte_start.checked_add(byte_length) else {
            return false;
        };
        if self
            .lines
            .get(line_index)
            .and_then(|line| line.get(byte_start..byte_end))
            != Some(path)
        {
            return false;
        }
        self.push_identifier_path_segments(
            line_index,
            byte_start,
            path,
            terminal_token_type,
            true,
            modifiers,
        );
        true
    }

    fn push_preferred_identifier_path_on_line(
        &mut self,
        line_one_based: usize,
        path: &str,
        terminal_token_type: Option<&str>,
        modifiers: &[&str],
    ) {
        self.push_preferred_identifier_path_on_line_with_policy(
            line_one_based,
            path,
            terminal_token_type,
            modifiers,
            false,
        );
    }

    fn push_first_preferred_identifier_path_on_line(
        &mut self,
        line_one_based: usize,
        path: &str,
        terminal_token_type: Option<&str>,
        modifiers: &[&str],
    ) {
        self.push_preferred_identifier_path_on_line_with_policy(
            line_one_based,
            path,
            terminal_token_type,
            modifiers,
            true,
        );
    }

    fn push_preferred_identifier_path_on_line_with_policy(
        &mut self,
        line_one_based: usize,
        path: &str,
        terminal_token_type: Option<&str>,
        modifiers: &[&str],
        first_only: bool,
    ) {
        let path = path.trim();
        if !is_simple_identifier_path(path) {
            return;
        }
        let Some(line_index) = line_one_based.checked_sub(1) else {
            return;
        };
        let Some(line) = self.lines.get(line_index).copied() else {
            return;
        };
        let mut search_start = 0usize;
        while search_start <= line.len() {
            let Some(relative) = line[search_start..].find(path) else {
                break;
            };
            let path_start = search_start + relative;
            let path_end = path_start + path.len();
            search_start = path_end;
            if !is_identifier_boundary(line, path_start, path_end) {
                continue;
            }
            self.push_identifier_path_segments(
                line_index,
                path_start,
                path,
                terminal_token_type,
                true,
                modifiers,
            );
            if first_only {
                return;
            }
        }
    }

    fn push_identifier_path_segments(
        &mut self,
        line_index: usize,
        path_start: usize,
        path: &str,
        terminal_token_type: Option<&str>,
        replace_existing: bool,
        modifiers: &[&str],
    ) {
        let segment_count = path.split('.').count();
        let mut segment_start = path_start;
        for (index, segment) in path.split('.').enumerate() {
            let default_token_type = if index == 0 && segment == "args" {
                "parameter"
            } else if index == 0 {
                "variable"
            } else {
                "property"
            };
            let token_type = if index + 1 == segment_count {
                terminal_token_type.unwrap_or(default_token_type)
            } else {
                default_token_type
            };
            if replace_existing {
                self.remove_tokens_at_byte_range(line_index, segment_start, segment.len());
            }
            self.push_byte_range(
                line_index,
                segment_start,
                segment.len(),
                token_type,
                modifiers,
            );
            segment_start += segment.len() + 1;
        }
    }

    fn push_identifiers_on_line(
        &mut self,
        line_index: usize,
        identifiers: &[&str],
        token_type: &str,
        modifiers: &[&str],
    ) {
        self.push_identifiers_on_line_with_policy(
            line_index,
            identifiers,
            token_type,
            modifiers,
            false,
        );
    }

    fn push_unclassified_identifiers_on_line(
        &mut self,
        line_index: usize,
        identifiers: &[&str],
        token_type: &str,
        modifiers: &[&str],
    ) {
        self.push_identifiers_on_line_with_policy(
            line_index,
            identifiers,
            token_type,
            modifiers,
            true,
        );
    }

    fn push_identifiers_on_line_with_policy(
        &mut self,
        line_index: usize,
        identifiers: &[&str],
        token_type: &str,
        modifiers: &[&str],
        skip_classified: bool,
    ) {
        if identifiers.is_empty() {
            return;
        }
        let Some(line_length) = self.lines.get(line_index).map(|line| line.len()) else {
            return;
        };
        self.push_identifiers_in_line_range(
            line_index,
            0,
            line_length,
            identifiers,
            token_type,
            modifiers,
            skip_classified,
        );
    }

    fn push_identifiers_within_span(
        &mut self,
        span: SourceSpan,
        identifiers: &[&str],
        token_type: &str,
        modifiers: &[&str],
    ) {
        if !span.is_root_source() {
            return;
        }
        let Some(line_index) = span.line.checked_sub(1) else {
            return;
        };
        let Some(byte_start) = span.column.checked_sub(1) else {
            return;
        };
        let Some(byte_length) = span.end.checked_sub(span.start) else {
            return;
        };
        let Some(byte_end) = byte_start.checked_add(byte_length) else {
            return;
        };
        self.push_identifiers_in_line_range(
            line_index,
            byte_start,
            byte_end,
            identifiers,
            token_type,
            modifiers,
            false,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn push_identifiers_in_line_range(
        &mut self,
        line_index: usize,
        byte_start: usize,
        byte_end: usize,
        identifiers: &[&str],
        token_type: &str,
        modifiers: &[&str],
        skip_classified: bool,
    ) {
        if identifiers.is_empty() {
            return;
        }
        let Some(line) = self.lines.get(line_index).copied() else {
            return;
        };
        if byte_start >= byte_end || byte_end > line.len() {
            return;
        }
        let bytes = line.as_bytes();
        for (range_start, range_end) in code_ranges(line) {
            let range_start = range_start.max(byte_start);
            let range_end = range_end.min(byte_end);
            let mut index = range_start;
            while index < range_end {
                if index < bytes.len() && is_ident_start(bytes[index]) {
                    let token_start = index;
                    index += 1;
                    while index < range_end && index < bytes.len() && is_ident_byte(bytes[index]) {
                        index += 1;
                    }
                    let token = &line[token_start..index];
                    if identifiers.contains(&token)
                        && !(skip_classified
                            && self.has_semantic_token_at_byte_range(
                                line_index,
                                token_start,
                                index - token_start,
                            ))
                    {
                        self.push_byte_range(
                            line_index,
                            token_start,
                            index - token_start,
                            token_type,
                            modifiers,
                        );
                    }
                    continue;
                }
                index += 1;
            }
        }
    }

    fn push_known_symbol_references(&mut self, symbols: &BTreeMap<String, KnownSemanticSymbol>) {
        if symbols.is_empty() {
            return;
        }
        for line_index in 0..self.lines.len() {
            let line = self.lines[line_index];
            let bytes = line.as_bytes();
            for (range_start, range_end) in code_ranges(line) {
                let mut index = range_start;
                while index < range_end {
                    if index >= bytes.len() || !is_ident_start(bytes[index]) {
                        index += 1;
                        continue;
                    }
                    let token_start = index;
                    index += 1;
                    while index < range_end && index < bytes.len() && is_ident_byte(bytes[index]) {
                        index += 1;
                    }
                    let token = &line[token_start..index];
                    let Some(symbol) = symbols.get(token) else {
                        continue;
                    };
                    if is_identifier_label_token(line, index)
                        || self.has_non_string_semantic_token_overlapping_byte_range(
                            line_index,
                            token_start,
                            index - token_start,
                        )
                    {
                        continue;
                    }
                    self.push_byte_range(
                        line_index,
                        token_start,
                        index - token_start,
                        symbol.token_type,
                        &symbol.modifiers,
                    );
                }
            }
        }
    }

    fn has_non_string_semantic_token_overlapping_byte_range(
        &self,
        line: usize,
        byte_start: usize,
        byte_length: usize,
    ) -> bool {
        let Some(line_text) = self.lines.get(line).copied() else {
            return false;
        };
        if byte_start + byte_length > line_text.len() {
            return false;
        }
        let start = utf16_len(&line_text[..byte_start]);
        let end = start + utf16_len(&line_text[byte_start..byte_start + byte_length]);
        self.tokens.iter().any(|token| {
            token.line == line
                && token.token_type != "string"
                && token.start < end
                && start < token.start.saturating_add(token.length)
        })
    }

    fn has_semantic_token_at_byte_range(
        &self,
        line: usize,
        byte_start: usize,
        byte_length: usize,
    ) -> bool {
        let Some(line_text) = self.lines.get(line).copied() else {
            return false;
        };
        if byte_start + byte_length > line_text.len() {
            return false;
        }
        let start = utf16_len(&line_text[..byte_start]);
        let length = utf16_len(&line_text[byte_start..byte_start + byte_length]);
        self.tokens
            .iter()
            .any(|token| token.line == line && token.start == start && token.length == length)
    }

    fn push_member_fields(
        &mut self,
        receiver: &str,
        fields: &[(&str, &str)],
        receiver_modifiers: &[&str],
    ) {
        if receiver.trim().is_empty() {
            return;
        }
        let needle = format!("{receiver}.");
        for line_index in 0..self.lines.len() {
            let line = self.lines[line_index];
            for (range_start, range_end) in code_ranges(line) {
                let mut search_start = range_start;
                while search_start < range_end {
                    let Some(relative) = line[search_start..range_end].find(&needle) else {
                        break;
                    };
                    let receiver_start = search_start + relative;
                    let receiver_end = receiver_start + receiver.len();
                    let field_start = receiver_end + 1;
                    search_start = field_start;
                    let bytes = line.as_bytes();
                    let nested_receiver = receiver_start
                        .checked_sub(1)
                        .and_then(|index| bytes.get(index).copied())
                        == Some(b'.');
                    if !member_receiver_boundary(line, receiver_start) {
                        continue;
                    }
                    if field_start >= range_end
                        || field_start >= bytes.len()
                        || !is_ident_start(bytes[field_start])
                    {
                        continue;
                    }
                    let mut field_end = field_start + 1;
                    while field_end < range_end
                        && field_end < bytes.len()
                        && is_ident_byte(bytes[field_end])
                    {
                        field_end += 1;
                    }
                    let field = &line[field_start..field_end];
                    if !fields.iter().any(|(candidate, _)| *candidate == field) {
                        continue;
                    }
                    if !nested_receiver {
                        self.push_byte_range(
                            line_index,
                            receiver_start,
                            receiver.len(),
                            "variable",
                            receiver_modifiers,
                        );
                    }
                    self.push_byte_range(
                        line_index,
                        field_start,
                        field_end - field_start,
                        "property",
                        receiver_modifiers,
                    );
                    search_start = field_end;
                }
            }
        }
    }

    fn push_first_identifier_on_line(
        &mut self,
        line_one_based: usize,
        token_type: &str,
        modifiers: &[&str],
    ) {
        let Some(line_index) = line_one_based.checked_sub(1) else {
            return;
        };
        let Some(line) = self.lines.get(line_index).copied() else {
            return;
        };
        let bytes = line.as_bytes();
        for (range_start, range_end) in code_ranges(line) {
            let mut index = range_start;
            while index < range_end {
                if index < bytes.len() && is_ident_start(bytes[index]) {
                    let token_start = index;
                    index += 1;
                    while index < range_end && index < bytes.len() && is_ident_byte(bytes[index]) {
                        index += 1;
                    }
                    let token = &line[token_start..index];
                    if !COMPLETION_KEYWORDS.contains(&token) {
                        self.push_byte_range(
                            line_index,
                            token_start,
                            index - token_start,
                            token_type,
                            modifiers,
                        );
                        return;
                    }
                    continue;
                }
                index += 1;
            }
        }
    }

    fn add_modifier_to_first_symbol_on_line(
        &mut self,
        line_one_based: usize,
        modifier: &str,
    ) -> bool {
        let Some(line_index) = line_one_based.checked_sub(1) else {
            return false;
        };
        if !SEMANTIC_TOKEN_MODIFIERS.contains(&modifier) {
            return false;
        }
        let Some(line) = self.lines.get(line_index).copied() else {
            return false;
        };
        let bytes = line.as_bytes();
        let mut identifier_range = None;
        'code: for (range_start, range_end) in code_ranges(line) {
            let mut index = range_start;
            while index < range_end {
                if index < bytes.len() && is_ident_start(bytes[index]) {
                    let token_start = index;
                    index += 1;
                    while index < range_end && index < bytes.len() && is_ident_byte(bytes[index]) {
                        index += 1;
                    }
                    let token = &line[token_start..index];
                    if !COMPLETION_KEYWORDS.contains(&token) {
                        identifier_range = Some((
                            utf16_len(&line[..token_start]),
                            utf16_len(&line[token_start..index]),
                        ));
                        break 'code;
                    }
                    continue;
                }
                index += 1;
            }
        }
        let Some((identifier_start, identifier_length)) = identifier_range else {
            return false;
        };
        let Some(index) = self
            .tokens
            .iter()
            .enumerate()
            .filter(|(_, token)| {
                token.line == line_index
                    && token.start == identifier_start
                    && token.length >= identifier_length
                    && matches!(
                        token.token_type.as_str(),
                        "namespace"
                            | "type"
                            | "class"
                            | "interface"
                            | "parameter"
                            | "variable"
                            | "property"
                            | "function"
                            | "method"
                    )
            })
            .min_by_key(|(_, token)| token.length)
            .map(|(index, _)| index)
        else {
            return false;
        };
        if !self.tokens[index]
            .modifiers
            .iter()
            .any(|existing| existing == modifier)
        {
            self.tokens[index].modifiers.push(modifier.to_owned());
        }
        true
    }

    fn push_byte_range(
        &mut self,
        line: usize,
        byte_start: usize,
        byte_length: usize,
        token_type: &str,
        modifiers: &[&str],
    ) {
        if byte_length == 0 || !SEMANTIC_TOKEN_TYPES.contains(&token_type) {
            return;
        }
        let Some(line_text) = self.lines.get(line).copied() else {
            return;
        };
        if byte_start >= line_text.len() || byte_start + byte_length > line_text.len() {
            return;
        }
        let start = utf16_len(&line_text[..byte_start]);
        let length = utf16_len(&line_text[byte_start..byte_start + byte_length]);
        let key = (line, start, length, token_type.to_owned());
        let modifiers = modifiers
            .iter()
            .copied()
            .filter(|modifier| SEMANTIC_TOKEN_MODIFIERS.contains(modifier))
            .collect::<Vec<_>>();
        if let Some(index) = self.token_keys.get(&key).copied() {
            for modifier in modifiers {
                if !self.tokens[index]
                    .modifiers
                    .iter()
                    .any(|existing| existing == modifier)
                {
                    self.tokens[index].modifiers.push(modifier.to_owned());
                }
            }
            return;
        }
        self.token_keys.insert(key, self.tokens.len());
        self.tokens.push(LspSemanticToken {
            line,
            start,
            length,
            token_type: token_type.to_owned(),
            modifiers: modifiers
                .into_iter()
                .map(|modifier| modifier.to_owned())
                .collect(),
        });
    }
}

fn keyword_modifiers_for_line(
    line: &str,
    keyword: &str,
    token_start: usize,
) -> &'static [&'static str] {
    if is_db_write_clause_keyword(line, keyword) {
        return &["sideEffect", "external", "db"];
    }
    if is_db_read_clause_keyword(line, keyword, token_start) {
        return match keyword {
            "read" => &["workflowStep", "external", "db"],
            "sqlite" => &["sideEffect", "external", "db"],
            "as" => &["db", "external"],
            _ => keyword_modifiers(keyword),
        };
    }
    if is_file_operation_to_clause(line, keyword) {
        return &["sideEffect", "external"];
    }
    if is_connect_to_clause_keyword(line, keyword, token_start) {
        return &["solver"];
    }
    if is_workflow_table_clause_keyword(line, keyword, token_start) {
        return &["workflowStep"];
    }
    if is_report_clause_keyword(line, keyword, token_start) {
        return &["report"];
    }
    if is_object_copy_with_keyword(line, keyword, token_start) {
        return &["model"];
    }
    if is_domain_conservation_shared_keyword(line, keyword, token_start) {
        return &["solver"];
    }
    if is_rmse_comparison_keyword(line, keyword, token_start) {
        return RMSE_COMPARISON_MODIFIERS;
    }
    if is_validation_condition_keyword(line, keyword, token_start) {
        return &["validation"];
    }
    if is_return_statement_keyword(line, keyword, token_start) {
        return &["local"];
    }
    keyword_modifiers(keyword)
}

fn keyword_modifiers(keyword: &str) -> &'static [&'static str] {
    match keyword {
        "open" | "sqlite" => &["sideEffect", "external", "db"],
        "commit" | "rollback" => &["db"],
        "run" | "command" | "http" | "get" | "post" | "put" | "patch" | "head" | "request"
        | "fetch" | "download" => &["sideEffect", "external"],
        "write" | "export" | "copy" | "move" | "delete" | "mkdir" | "print" | "log" => {
            &["sideEffect"]
        }
        "render" | "template" => &["sideEffect", "workflowStep"],
        "read" | "filter" | "select" | "derive" | "sort" | "require_one" | "column" | "columns"
        | "materialize" | "apply" | "collect" | "promote" | "records" | "results" | "cases"
        | "text" | "standard_text" | "csv" | "json" | "toml" => &["workflowStep"],
        "state" => &["declaration", "state"],
        "input" => &["declaration", "input"],
        "output" => &["declaration", "output"],
        "schema" | "class" | "system" | "domain" | "component" | "package" | "version" | "fn"
        | "method" | "const" | "parameter" | "port" | "across" | "through" | "index" => {
            &["declaration"]
        }
        "use" | "import" => &["declaration", "imported"],
        "from" | "on" | "using" => &["model"],
        "report" | "show" | "plot" | "line" | "bar" | "histogram" | "summarize" | "summary"
        | "distribution" | "parity" | "residuals" => &["report"],
        "validate" | "check" | "assert" | "golden" | "test" | "matches" | "within"
        | "constraints" | "missing" | "interpolate" | "monotonic" | "between" => &["validation"],
        "eq" | "simulate" | "solve" | "connect" | "conservation" | "equation" | "operator"
        | "states" | "inputs" | "outputs" => &["solver"],
        "of" => &["timeseries"],
        "script" | "struct" => &["deprecated"],
        _ => &[],
    }
}

fn is_workflow_status_literal(value: &str) -> bool {
    WORKFLOW_STATUS_LITERAL_KEYWORDS.contains(&value)
}

fn is_status_or_policy_literal(value: &str) -> bool {
    is_workflow_status_literal(value) || matches!(value, "error" | "keep" | "interpolate")
}

fn is_workflow_status_role_literal(value: &str) -> bool {
    is_workflow_status_literal(value)
}

fn language_constant_modifiers_for_line(
    line: &str,
    keyword: &str,
    token_start: usize,
) -> &'static [&'static str] {
    if is_log_level_literal(line, keyword, token_start) {
        &["sideEffect"]
    } else if let Some(modifiers) =
        contextual_language_constant_modifiers(line, keyword, token_start)
    {
        modifiers
    } else {
        language_constant_modifiers(keyword)
    }
}

fn contextual_language_constant_modifiers(
    line: &str,
    keyword: &str,
    token_start: usize,
) -> Option<&'static [&'static str]> {
    let (key, key_start) = assignment_key_before_value(line, token_start)?;
    match (keyword, key) {
        ("linear", "uncertainty") => Some(&["uncertain"]),
        ("linear", "method")
            if named_argument_call_owner_before(line, key_start) == Some("propagate") =>
        {
            Some(&["uncertain"])
        }
        ("linear", "algorithm")
            if matches!(
                named_argument_call_owner_before(line, key_start),
                Some("regression" | "train_regression")
            ) =>
        {
            Some(&["model"])
        }
        _ => None,
    }
}

fn assignment_key_before_value(line: &str, token_start: usize) -> Option<(&str, usize)> {
    let bytes = line.as_bytes();
    let mut cursor = token_start.min(bytes.len());
    while cursor > 0 && bytes[cursor - 1].is_ascii_whitespace() {
        cursor -= 1;
    }
    if cursor == 0 || bytes[cursor - 1] != b'=' {
        return None;
    }
    cursor -= 1;
    while cursor > 0 && bytes[cursor - 1].is_ascii_whitespace() {
        cursor -= 1;
    }
    let key_end = cursor;
    while cursor > 0 && is_ident_byte(bytes[cursor - 1]) {
        cursor -= 1;
    }
    if cursor == key_end || !is_ident_start(bytes[cursor]) {
        return None;
    }
    Some((&line[cursor..key_end], cursor))
}

fn named_argument_call_owner_before(line: &str, key_start: usize) -> Option<&str> {
    let open_paren = line[..key_start.min(line.len())].rfind('(')?;
    identifier_before_position(line, open_paren)
}

fn identifier_before_position(line: &str, position: usize) -> Option<&str> {
    let bytes = line.as_bytes();
    let mut cursor = position.min(bytes.len());
    while cursor > 0 && bytes[cursor - 1].is_ascii_whitespace() {
        cursor -= 1;
    }
    let end = cursor;
    while cursor > 0 && is_ident_byte(bytes[cursor - 1]) {
        cursor -= 1;
    }
    (cursor < end && is_ident_start(bytes[cursor])).then_some(&line[cursor..end])
}

fn is_log_level_literal(line: &str, keyword: &str, token_start: usize) -> bool {
    matches!(keyword, "debug" | "info" | "warn" | "error")
        && previous_identifier_before(line, token_start) == Some("log")
}

fn language_constant_modifiers(keyword: &str) -> &'static [&'static str] {
    match keyword {
        _ if is_workflow_status_role_literal(keyword) => &["workflowStep"],
        "cached" | "stale" | "hit" | "miss" => &["cache"],
        "asc" | "desc" => &["workflowStep"],
        "created" | "updated" | "metadata_ready" | "warnings_present" | "diagnostics_present" => {
            &["workflowStep"]
        }
        "fixed_step"
        | "rk4"
        | "adaptive_heun"
        | "fixed_point"
        | "newton"
        | "implicit_euler_dae"
        | "dynamic_component_explicit_euler"
        | "dynamic_component_semi_implicit_euler"
        | "dynamic_component_adaptive_heun"
        | "trapezoidal"
        | "source_linear_terms"
        | "finite_difference" => &["solver"],
        "interval" | "ensemble" | "monte_carlo" => &["uncertain"],
        "lhs" | "latin_hypercube" | "latin-hypercube" | "grid" | "random" | "uniform" => {
            &["workflowStep"]
        }
        _ => &[],
    }
}

fn http_request_method_keyword(method: &str) -> &'static str {
    match method.to_ascii_uppercase().as_str() {
        "POST" => "post",
        "PUT" => "put",
        "PATCH" => "patch",
        "HEAD" => "head",
        "REQUEST" => "request",
        "FETCH" => "fetch",
        _ => "get",
    }
}

fn workflow_builtin_modifiers(keyword: &str) -> &'static [&'static str] {
    if EDITOR_LEGACY_WORKFLOW_BUILTIN_ALIASES.contains(&keyword) {
        return &["defaultLibrary", "model", "deprecated"];
    }
    if keyword == "rmse" {
        return &["defaultLibrary", "report", "timeseries", "validation"];
    }
    if EDITOR_WORKFLOW_BUILTIN_GROUP_EXTERNAL.contains(&keyword) {
        return &["defaultLibrary", "external"];
    }
    if EDITOR_WORKFLOW_BUILTIN_GROUP_PATH.contains(&keyword) {
        return &["defaultLibrary", "path"];
    }
    if EDITOR_WORKFLOW_BUILTIN_GROUP_TEMPORAL.contains(&keyword) {
        return &["defaultLibrary", "temporal"];
    }
    if EDITOR_WORKFLOW_BUILTIN_GROUP_UNCERTAIN.contains(&keyword) {
        return &["defaultLibrary", "uncertain"];
    }
    if EDITOR_WORKFLOW_BUILTIN_GROUP_MODEL.contains(&keyword) {
        return &["defaultLibrary", "model"];
    }
    if EDITOR_WORKFLOW_BUILTIN_GROUP_TIMESERIES.contains(&keyword)
        || is_percentile_statistic(keyword)
    {
        return if matches!(keyword, "integrate" | "sum") {
            &["defaultLibrary", "solver", "timeseries"]
        } else {
            &["defaultLibrary", "report", "timeseries"]
        };
    }
    if EDITOR_WORKFLOW_BUILTIN_GROUP_SOLVER.contains(&keyword) {
        return &["defaultLibrary", "solver", "timeseries"];
    }
    if EDITOR_WORKFLOW_BUILTIN_GROUP_VALIDATION.contains(&keyword) {
        return &["defaultLibrary", "validation", "timeseries"];
    }
    if EDITOR_WORKFLOW_BUILTIN_GROUP_DEPRECATED.contains(&keyword) {
        return &["defaultLibrary", "deprecated"];
    }
    if EDITOR_WORKFLOW_BUILTIN_GROUP_WORKFLOW_STEP.contains(&keyword) {
        return &["defaultLibrary", "workflowStep"];
    }
    match keyword {
        "sample" | "grid" | "random" | "lhs" | "latin_hypercube" | "latin-hypercube" => {
            &["defaultLibrary", "workflowStep"]
        }
        "filter" | "select" | "derive" | "sort" | "require_one" => {
            &["defaultLibrary", "workflowStep"]
        }
        "materialize" | "collect" => &["defaultLibrary", "workflowStep"],
        "train" | "predict" => &["defaultLibrary", "model"],
        "fill" | "align" | "resample" => {
            &["defaultLibrary", "validation", "workflowStep", "timeseries"]
        }
        "check" | "coverage" => &["defaultLibrary", "validation", "timeseries"],
        _ => &["defaultLibrary"],
    }
}

fn workflow_builtin_semantic_class(
    line: &str,
    keyword: &str,
    token_start: usize,
    token_end: usize,
    constant_keywords: &BTreeSet<&str>,
) -> (&'static str, &'static [&'static str]) {
    let token_type = workflow_builtin_token_type_for_line(line, keyword, token_start);
    if is_distribution_kind_literal(line, keyword, token_start) {
        return ("keyword", &["uncertain"]);
    }
    if token_type == "function"
        && constant_keywords.contains(keyword)
        && next_non_whitespace_after(line, token_end) != Some('(')
    {
        ("keyword", language_constant_modifiers(keyword))
    } else {
        (
            token_type,
            workflow_builtin_modifiers_for_line(line, keyword, token_start),
        )
    }
}

fn is_distribution_kind_literal(line: &str, keyword: &str, token_start: usize) -> bool {
    if !matches!(keyword, "normal" | "uniform") {
        return false;
    }
    let bytes = line.as_bytes();
    let mut cursor = token_start.min(bytes.len());
    while cursor > 0 && bytes[cursor - 1].is_ascii_whitespace() {
        cursor -= 1;
    }
    if cursor == 0 || bytes[cursor - 1] != b'=' {
        return false;
    }
    cursor -= 1;
    while cursor > 0 && bytes[cursor - 1].is_ascii_whitespace() {
        cursor -= 1;
    }
    let key_end = cursor;
    while cursor > 0 && is_ident_byte(bytes[cursor - 1]) {
        cursor -= 1;
    }
    if cursor == key_end || !is_ident_start(bytes[cursor]) || &line[cursor..key_end] != "kind" {
        return false;
    }
    let Some(open_paren) = line[..cursor].rfind('(') else {
        return false;
    };
    let mut name_end = open_paren;
    while name_end > 0 && bytes[name_end - 1].is_ascii_whitespace() {
        name_end -= 1;
    }
    let mut name_start = name_end;
    while name_start > 0 && is_ident_byte(bytes[name_start - 1]) {
        name_start -= 1;
    }
    name_start < name_end
        && is_ident_start(bytes[name_start])
        && &line[name_start..name_end] == "distribution"
}

fn workflow_builtin_token_type_for_line(
    line: &str,
    keyword: &str,
    token_start: usize,
) -> &'static str {
    if next_non_whitespace_after(line, token_start + keyword.len()) == Some('(') {
        return "function";
    }
    if is_workflow_command_keyword(line, keyword, token_start)
        || is_editor_keyword_group_word(keyword)
    {
        "keyword"
    } else {
        "function"
    }
}

fn is_editor_keyword_group_word(keyword: &str) -> bool {
    EDITOR_IMPORT_KEYWORDS.contains(&keyword)
        || EDITOR_DEPRECATED_KEYWORDS.contains(&keyword)
        || EDITOR_DECLARATION_KEYWORDS.contains(&keyword)
        || EDITOR_FUNCTION_KEYWORDS.contains(&keyword)
        || EDITOR_TEST_KEYWORDS.contains(&keyword)
        || EDITOR_BLOCK_KEYWORDS.contains(&keyword)
        || EDITOR_MODIFIER_KEYWORDS.contains(&keyword)
        || EDITOR_REPORT_KEYWORDS.contains(&keyword)
        || EDITOR_VALIDATION_KEYWORDS.contains(&keyword)
        || EDITOR_SIDE_EFFECT_KEYWORDS.contains(&keyword)
        || EDITOR_EXTERNAL_BOUNDARY_KEYWORDS.contains(&keyword)
        || EDITOR_SOLVER_KEYWORDS.contains(&keyword)
        || EDITOR_WORKFLOW_KEYWORDS.contains(&keyword)
}

fn is_workflow_command_keyword(line: &str, keyword: &str, token_start: usize) -> bool {
    match keyword {
        "sample" | "filter" | "select" | "derive" | "sort" | "require_one" | "materialize"
        | "collect" | "fill" | "align" | "resample" => true,
        "apply" => is_apply_step_phrase(line, token_start),
        "join" => is_table_join_phrase(line, token_start),
        "train" => next_identifier_after(line, token_start + keyword.len()) == Some("regression"),
        "regression" => previous_identifier_before(line, token_start) == Some("train"),
        "predict" => is_predict_using_phrase(line, token_start),
        "check" => next_identifier_after(line, token_start + keyword.len()) == Some("coverage"),
        "coverage" => previous_identifier_before(line, token_start) == Some("check"),
        "grid" | "random" | "lhs" | "latin_hypercube" | "latin-hypercube" => {
            previous_identifier_before(line, token_start) == Some("sample")
        }
        "uniform" => previous_identifier_before(line, token_start) == Some("sample"),
        "integrate" | "mean" | "max" | "min" => is_over_command_phrase(line, token_start, keyword),
        _ => false,
    }
}

fn workflow_builtin_modifiers_for_line(
    line: &str,
    keyword: &str,
    token_start: usize,
) -> &'static [&'static str] {
    if matches!(keyword, "uniform" | "latin_hypercube" | "latin-hypercube")
        && previous_identifier_before(line, token_start)
            .is_some_and(|previous| previous == "sample")
    {
        return &["defaultLibrary", "workflowStep", "deprecated"];
    }
    if keyword == "predict"
        && next_non_whitespace_after(line, token_start + keyword.len()) == Some('(')
    {
        return &["defaultLibrary", "solver", "timeseries"];
    }
    if (keyword == "train"
        && next_identifier_after(line, token_start + keyword.len()) == Some("regression"))
        || (keyword == "regression"
            && previous_identifier_before(line, token_start) == Some("train"))
        || (keyword == "predict" && is_predict_using_phrase(line, token_start))
    {
        return &["defaultLibrary", "model", "workflowStep"];
    }
    if keyword == "distribution"
        && previous_identifier_before(line, token_start).is_some_and(|previous| previous == "plot")
    {
        return &["defaultLibrary", "report"];
    }
    if keyword == "distribution"
        && next_non_whitespace_after(line, token_start + keyword.len()) != Some('(')
    {
        return &["defaultLibrary", "report"];
    }
    if keyword == "join" && is_table_join_phrase(line, token_start) {
        return &["defaultLibrary", "workflowStep"];
    }
    workflow_builtin_modifiers(keyword)
}

fn add_file_operation_semantic_tokens(
    builder: &mut SemanticTokenBuilder<'_>,
    operation: &FileOperationInfo,
) {
    let modifiers = &["sideEffect", "external"];
    builder.push_named_span(
        operation.operation_span,
        &operation.operation,
        "keyword",
        modifiers,
    );
    if let Some(to_span) = operation.to_span {
        builder.push_named_span(to_span, "to", "keyword", modifiers);
    }
    builder.push_identifiers_within_span(
        operation.source_span,
        &["file", "dir", "join"],
        "function",
        modifiers,
    );
    if let Some(destination_span) = operation.destination_span {
        builder.push_identifiers_within_span(
            destination_span,
            &["file", "dir", "join"],
            "function",
            modifiers,
        );
    }
}

fn add_download_semantic_tokens(builder: &mut SemanticTokenBuilder<'_>, line: usize) {
    let modifiers = &["sideEffect", "external"];
    builder.push_keywords_on_line(line, &["download", "to"], modifiers);
    let Some(line_index) = line.checked_sub(1) else {
        return;
    };
    builder.push_identifiers_on_line(
        line_index,
        &["url", "file", "dir", "join"],
        "function",
        modifiers,
    );
}

fn add_http_request_semantic_tokens(
    builder: &mut SemanticTokenBuilder<'_>,
    line: usize,
    method: &str,
) {
    let modifiers = &["sideEffect", "external"];
    builder.push_keywords_on_line(
        line,
        &["http", http_request_method_keyword(method)],
        modifiers,
    );
    let Some(line_index) = line.checked_sub(1) else {
        return;
    };
    builder.push_identifiers_on_line(line_index, &["url"], "function", modifiers);
}

fn add_open_sqlite_semantic_tokens(
    builder: &mut SemanticTokenBuilder<'_>,
    line: usize,
    binding: &str,
    expression: &str,
) -> bool {
    let expression = expression.trim();
    if !expression.starts_with("open sqlite ") {
        return false;
    }
    let modifiers = &["sideEffect", "external", "db"];
    builder.push_on_line(
        line,
        binding,
        "variable",
        &["declaration", "external", "db"],
    );
    builder.push_keywords_on_line(line, &["open", "sqlite"], modifiers);
    let Some(line_index) = line.checked_sub(1) else {
        return true;
    };
    builder.push_identifiers_on_line(line_index, &["file", "dir", "join"], "function", modifiers);
    true
}

fn add_read_only_io_semantic_tokens(
    builder: &mut SemanticTokenBuilder<'_>,
    line: usize,
    binding: &str,
    expression: &str,
) -> bool {
    let Some((kind, source_expression)) = read_only_io_expression(expression) else {
        return false;
    };
    let modifiers = &["workflowStep", "external"];
    builder.push_on_line(
        line,
        binding,
        "variable",
        &["declaration", "workflowStep", "external"],
    );
    builder.push_keywords_on_line(line, &["read", kind], modifiers);
    let Some(line_index) = line.checked_sub(1) else {
        return true;
    };
    builder.push_identifiers_on_line(line_index, &["file", "dir", "join"], "function", modifiers);
    let source_expression = source_expression.trim();
    if is_simple_identifier_path(source_expression) {
        builder.push_identifier_path_on_line(line, source_expression, modifiers);
    }
    true
}

fn add_promotion_source_semantic_tokens(
    builder: &mut SemanticTokenBuilder<'_>,
    line: usize,
    source_literal: &str,
    source_span: Option<SourceSpan>,
) {
    let source_literal = source_literal.trim();
    if source_literal.is_empty() {
        return;
    }
    let modifiers = &["workflowStep", "external"];
    if let Some(span) = source_span {
        builder.push_identifiers_within_span(
            span,
            &["file", "dir", "join", "url"],
            "function",
            modifiers,
        );
        if is_simple_identifier_path(source_literal) {
            builder.push_preferred_identifier_path_span(span, source_literal, None, modifiers);
        }
    } else {
        let Some(line_index) = line.checked_sub(1) else {
            return;
        };
        builder.push_identifiers_on_line(
            line_index,
            &["file", "dir", "join", "url"],
            "function",
            modifiers,
        );
        if is_simple_identifier_path(source_literal) {
            builder.push_identifier_path_on_line(line, source_literal, modifiers);
        }
    }
}

fn add_write_target_semantic_tokens(builder: &mut SemanticTokenBuilder<'_>, write: &WriteInfo) {
    if write.format == "db" || write.path.trim().is_empty() {
        return;
    }
    let Some(path_span) = write.path_span else {
        return;
    };
    if write.format == "standard_text" {
        builder.push_identifiers_within_span(
            path_span,
            &["file", "dir", "join"],
            "function",
            &["sideEffect", "workflowStep"],
        );
    } else {
        builder.push_identifiers_within_span(
            path_span,
            &["file", "dir", "join"],
            "function",
            &["sideEffect"],
        );
    }
}

fn add_command_style_semantic_tokens(
    builder: &mut SemanticTokenBuilder<'_>,
    command: &CommandStyleInfo,
) {
    match command.verb.as_str() {
        "apply" => {
            if is_simple_identifier_path(&command.target)
                && !command.target_span.is_some_and(|span| {
                    builder.push_preferred_identifier_path_span(
                        span,
                        &command.target,
                        Some("function"),
                        &["workflowStep"],
                    )
                })
            {
                builder.push_preferred_identifier_path_on_line(
                    command.line,
                    &command.target,
                    Some("function"),
                    &["workflowStep"],
                );
            }
            push_command_clause_keywords(builder, command, &["over"], &["workflowStep"]);
            for clause in &command.clauses {
                if clause.name == "over" {
                    push_command_style_identifier_paths(
                        builder,
                        command.line,
                        &clause.value,
                        Some(clause.value_span),
                        &[],
                        &["workflowStep"],
                    );
                }
            }
        }
        "integrate" => {
            let modifiers = &["solver", "timeseries"];
            push_command_clause_keywords(builder, command, &["over"], modifiers);
            push_command_style_identifier_paths(
                builder,
                command.line,
                &command.target,
                command.target_span,
                &[],
                modifiers,
            );
        }
        "mean" | "max" | "min" | "duration" => {
            let modifiers = &["report", "timeseries"];
            push_command_clause_keywords(builder, command, &["over"], modifiers);
            push_command_style_identifier_paths(
                builder,
                command.line,
                &command.target,
                command.target_span,
                &[],
                modifiers,
            );
        }
        "plot" => {
            builder.push_keywords_on_line(command.line, &["and", "vs"], &["report"]);
            push_command_clause_keywords(builder, command, &["over", "vs", "with"], &["report"]);
            push_plot_command_function_semantic_tokens(builder, command);
            push_command_style_identifier_paths(
                builder,
                command.line,
                &command.target,
                command.target_span,
                PLOT_COMMAND_STYLE_WORDS,
                &["report"],
            );
            for clause in &command.clauses {
                push_command_style_identifier_paths(
                    builder,
                    command.line,
                    &clause.value,
                    Some(clause.value_span),
                    &[],
                    &["report"],
                );
            }
        }
        "show" => {
            push_command_style_identifier_paths(
                builder,
                command.line,
                &command.target,
                command.target_span,
                &[],
                &["report"],
            );
        }
        "check" => {
            let Some(target) = command.target.trim().strip_prefix("coverage ") else {
                return;
            };
            let modifiers = &["validation", "workflowStep", "timeseries"];
            builder.push_phrase_token_on_line(
                command.line,
                "check coverage",
                "check",
                "keyword",
                modifiers,
            );
            builder.push_phrase_token_on_line(
                command.line,
                "check coverage",
                "coverage",
                "keyword",
                modifiers,
            );
            let target_span = command
                .target_span
                .and_then(|span| source_span_for_subslice(span, &command.target, target));
            push_command_style_identifier_paths(
                builder,
                command.line,
                target,
                target_span,
                &[],
                modifiers,
            );
        }
        "fill" => {
            let modifiers = &["validation", "workflowStep", "timeseries"];
            if command.target.trim().starts_with("missing ") {
                builder.push_keywords_on_line(command.line, &["missing"], modifiers);
            }
            push_command_style_identifier_paths(
                builder,
                command.line,
                &command.target,
                command.target_span,
                &["missing"],
                modifiers,
            );
        }
        "align" | "resample" => {
            let modifiers = &["validation", "workflowStep", "timeseries"];
            push_command_clause_keywords(builder, command, &["with", "to", "by"], modifiers);
            push_command_style_identifier_paths(
                builder,
                command.line,
                &command.target,
                command.target_span,
                &[],
                modifiers,
            );
            for clause in &command.clauses {
                if clause.name == "by" {
                    continue;
                }
                push_command_style_identifier_paths(
                    builder,
                    command.line,
                    &clause.value,
                    Some(clause.value_span),
                    &[],
                    modifiers,
                );
            }
        }
        "render" => {
            if !command.target.trim().starts_with("template ") {
                return;
            }
            builder.push_keywords_on_line(
                command.line,
                &["template"],
                &["sideEffect", "workflowStep"],
            );
            let template_source = command
                .target
                .trim()
                .strip_prefix("template ")
                .unwrap_or("")
                .trim();
            push_command_style_identifier_paths(
                builder,
                command.line,
                template_source,
                command.target_span.and_then(|span| {
                    source_span_for_subslice(span, &command.target, template_source)
                }),
                &["template", "file", "dir", "join"],
                &["workflowStep"],
            );
            for clause in &command.clauses {
                if clause.name == "to" {
                    builder.push_named_span(
                        clause.name_span,
                        "to",
                        "keyword",
                        &["sideEffect", "workflowStep"],
                    );
                    push_command_style_identifier_paths(
                        builder,
                        command.line,
                        &clause.value,
                        Some(clause.value_span),
                        &["file", "dir", "join"],
                        &["sideEffect", "workflowStep"],
                    );
                }
            }
        }
        _ => {}
    }
}

fn push_plot_command_function_semantic_tokens(
    builder: &mut SemanticTokenBuilder<'_>,
    command: &CommandStyleInfo,
) {
    let target = command.target.trim_start();
    for function in PLOT_COMMAND_STYLE_FUNCTIONS {
        let Some(rest) = target.strip_prefix(function) else {
            continue;
        };
        if rest.trim_start().starts_with('(') {
            let function_source = &target[..function.len()];
            let span = command
                .target_span
                .and_then(|span| source_span_for_subslice(span, &command.target, function_source));
            if !span.is_some_and(|span| {
                builder.push_named_span(span, function, "function", &["report"]);
                true
            }) {
                builder.push_on_line(command.line, function, "function", &["report"]);
            }
        }
    }
}

fn push_command_clause_keywords(
    builder: &mut SemanticTokenBuilder<'_>,
    command: &CommandStyleInfo,
    names: &[&str],
    modifiers: &[&str],
) {
    for clause in &command.clauses {
        if names.iter().any(|name| clause.name == *name) {
            builder.push_named_span(clause.name_span, &clause.name, "keyword", modifiers);
        }
    }
}

fn push_command_style_identifier_paths(
    builder: &mut SemanticTokenBuilder<'_>,
    line_one_based: usize,
    text: &str,
    span: Option<SourceSpan>,
    skip: &[&str],
    modifiers: &[&str],
) {
    for path in command_style_identifier_paths(text, skip) {
        let path_span = span.and_then(|span| source_span_for_subslice(span, text, path));
        if !path_span.is_some_and(|path_span| {
            builder.push_preferred_identifier_path_span(path_span, path, None, modifiers)
        }) {
            builder.push_identifier_path_on_line(line_one_based, path, modifiers);
        }
    }
}

fn source_span_for_subslice(
    parent: SourceSpan,
    parent_text: &str,
    subslice: &str,
) -> Option<SourceSpan> {
    let start = (subslice.as_ptr() as usize).checked_sub(parent_text.as_ptr() as usize)?;
    let end = start.checked_add(subslice.len())?;
    if end > parent_text.len()
        || !parent_text.is_char_boundary(start)
        || !parent_text.is_char_boundary(end)
    {
        return None;
    }
    Some(SourceSpan::new_in_source(
        parent.source_id,
        parent.start + start,
        parent.start + end,
        parent.line,
        parent.column + start,
    ))
}

fn command_style_identifier_paths<'a>(text: &'a str, skip: &[&str]) -> Vec<&'a str> {
    text.split(|character: char| {
        !(character.is_ascii_alphanumeric() || character == '_' || character == '.')
    })
    .filter_map(|part| {
        let part = part.trim_matches('.');
        if part.is_empty() || skip.contains(&part) || !is_simple_identifier_path(part) {
            None
        } else {
            Some(part)
        }
    })
    .collect()
}

fn summary_statistic_names(text: &str) -> Vec<&str> {
    text.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .filter_map(|item| {
            let statistic = item.trim_start();
            let end = statistic
                .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
                .unwrap_or(statistic.len());
            let name = &statistic[..end];
            is_simple_identifier_segment(name).then_some(name)
        })
        .collect()
}

fn is_table_join_phrase(line: &str, token_start: usize) -> bool {
    let Some(after_join) = line.get(token_start + "join".len()..) else {
        return false;
    };
    let mut parts = after_join.split_whitespace();
    let Some(left_table) = parts.next() else {
        return false;
    };
    let Some(with_keyword) = parts.next() else {
        return false;
    };
    let Some(right_table) = parts.next() else {
        return false;
    };
    is_simple_identifier_path(left_table)
        && with_keyword == "with"
        && is_simple_identifier_path(right_table)
}

fn is_apply_step_phrase(line: &str, token_start: usize) -> bool {
    let Some(after_apply) = line.get(token_start + "apply".len()..) else {
        return false;
    };
    let mut parts = after_apply.split_whitespace();
    let Some(step) = parts.next() else {
        return false;
    };
    let Some(over_keyword) = parts.next() else {
        return false;
    };
    let Some(table) = parts.next() else {
        return false;
    };
    is_simple_identifier_path(step) && over_keyword == "over" && is_simple_identifier_path(table)
}

fn is_predict_using_phrase(line: &str, token_start: usize) -> bool {
    let Some(after_predict) = line.get(token_start + "predict".len()..) else {
        return false;
    };
    let mut parts = after_predict.split_whitespace();
    let Some(model) = parts.next() else {
        return false;
    };
    let Some(using_keyword) = parts.next() else {
        return false;
    };
    let Some(table) = parts.next() else {
        return false;
    };
    is_simple_identifier_path(model) && using_keyword == "using" && is_simple_identifier_path(table)
}

fn is_over_command_phrase(line: &str, token_start: usize, keyword: &str) -> bool {
    let Some(after_keyword) = line.get(token_start + keyword.len()..) else {
        return false;
    };
    let mut parts = after_keyword.split_whitespace();
    let Some(target) = parts.next() else {
        return false;
    };
    let Some(over_keyword) = parts.next() else {
        return false;
    };
    let Some(axis) = parts.next() else {
        return false;
    };
    is_simple_identifier_path(target) && over_keyword == "over" && is_simple_identifier_path(axis)
}

fn next_identifier_after(line: &str, start: usize) -> Option<&str> {
    let bytes = line.as_bytes();
    let mut index = start.min(bytes.len());
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    if index >= bytes.len() || !is_ident_start(bytes[index]) {
        return None;
    }
    let token_start = index;
    index += 1;
    while index < bytes.len() && is_ident_byte(bytes[index]) {
        index += 1;
    }
    Some(&line[token_start..index])
}

fn is_simple_identifier_path(value: &str) -> bool {
    let mut segments = value.split('.');
    segments.next().is_some_and(is_simple_identifier_segment)
        && segments.all(is_simple_identifier_segment)
}

fn is_simple_identifier_segment(value: &str) -> bool {
    let mut bytes = value.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    is_ident_start(first) && bytes.all(is_ident_byte)
}

fn previous_identifier_before(line: &str, token_start: usize) -> Option<&str> {
    let bytes = line.as_bytes();
    let mut index = token_start.min(bytes.len());
    while index > 0 && bytes[index - 1].is_ascii_whitespace() {
        index -= 1;
    }
    let end = index;
    while index > 0 && is_ident_byte(bytes[index - 1]) {
        index -= 1;
    }
    (index < end && is_ident_start(bytes[index])).then_some(&line[index..end])
}

fn next_non_whitespace_after(line: &str, start: usize) -> Option<char> {
    line.get(start..)?
        .chars()
        .find(|character| !character.is_whitespace())
}

fn token_candidates(label: &str) -> Vec<String> {
    let trimmed = label.trim().trim_end_matches("()");
    let mut candidates = Vec::new();
    candidates.push(trimmed.to_owned());
    if let Some(last) = trimmed.rsplit('.').next() {
        if last != trimmed {
            candidates.push(last.to_owned());
        }
    }
    candidates
}

fn find_token_in_line(line: &str, token: &str) -> Option<usize> {
    let mut search_start = 0usize;
    while search_start <= line.len() {
        let relative = line[search_start..].find(token)?;
        let start = search_start + relative;
        let end = start + token.len();
        if is_identifier_boundary(line, start, end) || is_unit_boundary(line, start, end) {
            return Some(start);
        }
        search_start = end;
    }
    None
}

fn code_ranges(line: &str) -> Vec<(usize, usize)> {
    let bytes = line.as_bytes();
    let mut ranges = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"//") {
            if start < index {
                ranges.push((start, index));
            }
            return ranges;
        }
        if bytes[index] == b'#' {
            if start < index {
                ranges.push((start, index));
            }
            return ranges;
        }
        if bytes[index] == b'"' {
            if start < index {
                ranges.push((start, index));
            }
            index += 1;
            while index < bytes.len() {
                if bytes[index] == b'\\' {
                    index += 2;
                    continue;
                }
                if bytes[index] == b'"' {
                    index += 1;
                    break;
                }
                index += 1;
            }
            start = index;
            continue;
        }
        index += 1;
    }
    if start < bytes.len() {
        ranges.push((start, bytes.len()));
    }
    ranges
}

fn comment_start(line: &str) -> Option<usize> {
    let mut in_string = false;
    let bytes = line.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'\\' && in_string {
            index += 2;
            continue;
        }
        if bytes[index] == b'"' {
            in_string = !in_string;
            index += 1;
            continue;
        }
        if !in_string && bytes[index..].starts_with(b"//") {
            return Some(index);
        }
        if !in_string && bytes[index] == b'#' {
            return Some(index);
        }
        index += 1;
    }
    None
}

fn is_identifier_boundary(line: &str, start: usize, end: usize) -> bool {
    let bytes = line.as_bytes();
    let before = start
        .checked_sub(1)
        .and_then(|index| bytes.get(index).copied());
    let after = bytes.get(end).copied();
    before.is_none_or(|byte| !is_ident_byte(byte)) && after.is_none_or(|byte| !is_ident_byte(byte))
}

fn is_number_token_boundary(line: &str, start: usize, end: usize) -> bool {
    let bytes = line.as_bytes();
    let before = start
        .checked_sub(1)
        .and_then(|index| bytes.get(index).copied());
    let after = bytes.get(end).copied();
    before.is_none_or(|byte| !is_ident_byte(byte)) && after.is_none_or(|byte| !is_ident_byte(byte))
}

fn dotted_identifier_segment_token_type(
    line: &str,
    start: usize,
    end: usize,
) -> Option<&'static str> {
    let bytes = line.as_bytes();
    let has_previous_segment = start >= 2
        && bytes.get(start - 1) == Some(&b'.')
        && bytes.get(start - 2).copied().is_some_and(is_ident_byte);
    let has_next_segment =
        bytes.get(end) == Some(&b'.') && bytes.get(end + 1).copied().is_some_and(is_ident_start);
    if !has_previous_segment && !has_next_segment {
        return None;
    }
    if has_previous_segment {
        if next_non_whitespace_after(line, end) == Some('(') {
            Some("method")
        } else {
            Some("property")
        }
    } else if line.get(start..end) == Some("args") {
        Some("parameter")
    } else {
        Some("variable")
    }
}

fn dotted_identifier_segment_modifiers_for_line(
    line: &str,
    start: usize,
    end: usize,
) -> &'static [&'static str] {
    if is_db_table_target_segment(line, start, end) {
        &["db", "external"]
    } else if is_connect_endpoint_segment(line, start, end) {
        &["solver"]
    } else if is_rmse_operand_segment(line, start, end) {
        RMSE_COMPARISON_MODIFIERS
    } else {
        &[]
    }
}

fn is_db_write_clause_keyword(line: &str, keyword: &str) -> bool {
    matches!(keyword, "write" | "to") && is_db_write_table_phrase(line)
}

fn is_db_read_clause_keyword(line: &str, keyword: &str, token_start: usize) -> bool {
    if !matches!(keyword, "read" | "sqlite" | "as") || !is_db_read_sqlite_table_phrase(line) {
        return false;
    }
    match keyword {
        "read" => next_identifier_after(line, token_start + "read".len()) == Some("sqlite"),
        "sqlite" => previous_identifier_before(line, token_start) == Some("read"),
        "as" => line
            .get(..token_start)
            .is_some_and(|prefix| prefix.contains("read sqlite ") && prefix.contains(".table(")),
        _ => false,
    }
}

fn is_file_operation_to_clause(line: &str, keyword: &str) -> bool {
    keyword == "to"
        && (line.trim_start().starts_with("copy ") || line.trim_start().starts_with("move "))
}

fn is_connect_to_clause_keyword(line: &str, keyword: &str, token_start: usize) -> bool {
    keyword == "to"
        && is_connect_phrase(line)
        && line
            .get(..token_start)
            .is_some_and(|prefix| prefix.contains("connect "))
}

fn is_workflow_table_clause_keyword(line: &str, keyword: &str, token_start: usize) -> bool {
    match keyword {
        "by" => is_keyword_after_phrase(line, token_start, "sort "),
        "with" => {
            is_keyword_after_phrase(line, token_start, "join ")
                && !is_report_field_with_clause(line, token_start)
        }
        _ => false,
    }
}

fn is_report_clause_keyword(line: &str, keyword: &str, token_start: usize) -> bool {
    match keyword {
        "by" => is_keyword_after_phrase(line, token_start, "summarize "),
        "and" => is_keyword_after_phrase(line, token_start, "plot "),
        "as" => {
            is_keyword_after_phrase(line, token_start, "show ")
                || is_report_field_as_clause(line, token_start)
        }
        "with" => is_report_field_with_clause(line, token_start),
        _ => false,
    }
}

fn is_validation_condition_keyword(line: &str, keyword: &str, token_start: usize) -> bool {
    match keyword {
        "is" => matches!(
            next_identifier_after(line, token_start + "is".len()),
            Some("monotonic" | "none")
        ),
        "none" => previous_identifier_before(line, token_start) == Some("is"),
        "or" => line
            .get(..token_start)
            .is_some_and(|prefix| prefix.contains(" is none")),
        "and" => line
            .get(..token_start)
            .is_some_and(|prefix| prefix.contains(" between ")),
        _ => false,
    }
}

fn is_return_statement_keyword(line: &str, keyword: &str, token_start: usize) -> bool {
    keyword == "return"
        && line
            .get(..token_start)
            .is_some_and(|prefix| prefix.trim().is_empty())
}

fn is_object_copy_with_keyword(line: &str, keyword: &str, token_start: usize) -> bool {
    keyword == "with"
        && object_copy_ranges(line).is_some_and(|(_, _, with_start)| with_start == token_start)
}

fn is_object_copy_source_token(line: &str, start: usize, end: usize) -> bool {
    object_copy_ranges(line)
        .is_some_and(|(source_start, source_end, _)| start == source_start && end == source_end)
}

fn object_copy_ranges(line: &str) -> Option<(usize, usize, usize)> {
    let equals = line.find('=')?;
    let binding = line.get(..equals)?.trim();
    if !is_simple_identifier_segment(binding) {
        return None;
    }
    let (source_start, source_end) = identifier_after(line, equals + 1)?;
    let (with_start, with_end) = identifier_after(line, source_end)?;
    if line.get(with_start..with_end) != Some("with") {
        return None;
    }
    if next_non_whitespace_after(line, with_end) != Some('{') {
        return None;
    }
    Some((source_start, source_end, with_start))
}

fn is_domain_conservation_shared_keyword(line: &str, keyword: &str, token_start: usize) -> bool {
    keyword == "is"
        && line
            .get(..token_start)
            .is_some_and(|prefix| prefix.trim_start().starts_with("conservation "))
        && line
            .get(token_start + "is".len()..)
            .is_some_and(|suffix| suffix.trim_start().starts_with("shared at connected ports"))
}

fn is_rmse_comparison_keyword(line: &str, keyword: &str, token_start: usize) -> bool {
    keyword == "vs"
        && rmse_comparison_ranges(line)
            .is_some_and(|(_, _, vs_start, _, _)| vs_start == token_start)
}

fn is_rmse_operand_segment(line: &str, start: usize, end: usize) -> bool {
    let command_operand = rmse_comparison_ranges(line).is_some_and(
        |(left_start, left_end, _, right_start, right_end)| {
            (start >= left_start && end <= left_end) || (start >= right_start && end <= right_end)
        },
    );
    command_operand
        || rmse_call_operand_ranges(line).is_some_and(
            |(left_start, left_end, right_start, right_end)| {
                (start >= left_start && end <= left_end)
                    || (start >= right_start && end <= right_end)
            },
        )
}

fn rmse_comparison_ranges(line: &str) -> Option<(usize, usize, usize, usize, usize)> {
    let mut search_start = 0usize;
    while search_start < line.len() {
        let Some(relative_start) = line.get(search_start..)?.find("rmse") else {
            break;
        };
        let rmse_start = search_start + relative_start;
        let rmse_end = rmse_start + "rmse".len();
        if !is_standalone_identifier_at(line, rmse_start, rmse_end) {
            search_start = rmse_end;
            continue;
        }
        let Some((left_start, left_end)) = identifier_path_after(line, rmse_end) else {
            search_start = rmse_end;
            continue;
        };
        let Some((vs_start, vs_end)) = identifier_after(line, left_end) else {
            search_start = rmse_end;
            continue;
        };
        if line.get(vs_start..vs_end) != Some("vs") {
            search_start = rmse_end;
            continue;
        }
        let Some((right_start, right_end)) = identifier_path_after(line, vs_end) else {
            search_start = rmse_end;
            continue;
        };
        return Some((left_start, left_end, vs_start, right_start, right_end));
    }
    None
}

fn rmse_call_operand_ranges(line: &str) -> Option<(usize, usize, usize, usize)> {
    let bytes = line.as_bytes();
    let mut search_start = 0usize;
    while search_start < line.len() {
        let relative_start = line.get(search_start..)?.find("rmse")?;
        let rmse_start = search_start + relative_start;
        let rmse_end = rmse_start + "rmse".len();
        if !is_standalone_identifier_at(line, rmse_start, rmse_end) {
            search_start = rmse_end;
            continue;
        }
        let open = skip_ascii_whitespace(bytes, rmse_end, bytes.len());
        if bytes.get(open).copied() != Some(b'(') {
            search_start = rmse_end;
            continue;
        }
        let Some((left_start, left_end)) = identifier_path_after(line, open + 1) else {
            search_start = rmse_end;
            continue;
        };
        let comma = skip_ascii_whitespace(bytes, left_end, bytes.len());
        if bytes.get(comma).copied() != Some(b',') {
            search_start = rmse_end;
            continue;
        }
        let Some((right_start, right_end)) = identifier_path_after(line, comma + 1) else {
            search_start = rmse_end;
            continue;
        };
        let close = skip_ascii_whitespace(bytes, right_end, bytes.len());
        if bytes.get(close).copied() != Some(b')') {
            search_start = rmse_end;
            continue;
        }
        return Some((left_start, left_end, right_start, right_end));
    }
    None
}

fn identifier_path_after(line: &str, start: usize) -> Option<(usize, usize)> {
    let bytes = line.as_bytes();
    let mut index = start.min(bytes.len());
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    let path_start = index;
    loop {
        if index >= bytes.len() || !is_ident_start(bytes[index]) {
            return None;
        }
        index += 1;
        while index < bytes.len() && is_ident_byte(bytes[index]) {
            index += 1;
        }
        if bytes.get(index).copied() != Some(b'.') {
            break;
        }
        let next_segment_start = index + 1;
        if next_segment_start >= bytes.len() || !is_ident_start(bytes[next_segment_start]) {
            break;
        }
        index = next_segment_start;
    }
    (index > path_start).then_some((path_start, index))
}

fn identifier_after(line: &str, start: usize) -> Option<(usize, usize)> {
    let bytes = line.as_bytes();
    let mut index = start.min(bytes.len());
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    if index >= bytes.len() || !is_ident_start(bytes[index]) {
        return None;
    }
    let token_start = index;
    index += 1;
    while index < bytes.len() && is_ident_byte(bytes[index]) {
        index += 1;
    }
    Some((token_start, index))
}

fn is_standalone_identifier_at(line: &str, start: usize, end: usize) -> bool {
    let bytes = line.as_bytes();
    let before_allows_identifier =
        start > 0 && (is_ident_byte(bytes[start - 1]) || bytes[start - 1] == b'.');
    let after_allows_identifier =
        end < bytes.len() && (is_ident_byte(bytes[end]) || bytes[end] == b'.');
    !before_allows_identifier && !after_allows_identifier
}

fn is_keyword_after_phrase(line: &str, token_start: usize, phrase: &str) -> bool {
    line.get(..token_start)
        .is_some_and(|prefix| prefix.contains(phrase))
}

fn is_report_field_as_clause(line: &str, token_start: usize) -> bool {
    if line
        .get(..token_start)
        .is_some_and(|prefix| prefix.contains("read sqlite ") || prefix.contains("promote "))
    {
        return false;
    }
    line.get(token_start + "as".len()..)
        .is_some_and(|suffix| suffix.contains(" with ") && suffix.contains('"'))
}

fn is_report_field_with_clause(line: &str, token_start: usize) -> bool {
    line.get(..token_start)
        .is_some_and(|prefix| prefix.contains(" as "))
        && next_non_whitespace_after(line, token_start + "with".len()) == Some('"')
}

fn is_db_table_target_segment(line: &str, start: usize, end: usize) -> bool {
    if !is_db_write_table_phrase(line) && !is_db_read_sqlite_table_phrase(line) {
        return false;
    }
    let bytes = line.as_bytes();
    let mut search_start = 0usize;
    while search_start < line.len() {
        let Some(relative) = line[search_start..].find(".table(") else {
            break;
        };
        let dot_start = search_start + relative;
        let table_start = dot_start + 1;
        let table_end = table_start + "table".len();
        let mut target_start = dot_start;
        while target_start > 0 {
            let byte = bytes[target_start - 1];
            if is_ident_byte(byte) || byte == b'.' {
                target_start -= 1;
            } else {
                break;
            }
        }
        if start >= target_start && end <= table_end {
            return true;
        }
        search_start = table_end;
    }
    false
}

fn is_db_write_table_phrase(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("write ") && trimmed.contains(" to ") && trimmed.contains(".table(")
}

fn is_db_read_sqlite_table_phrase(line: &str) -> bool {
    let Some(read_start) = line.find("read sqlite ") else {
        return false;
    };
    let rest = &line[read_start..];
    rest.contains(".table(") && rest.contains(" as ")
}

fn is_connect_endpoint_segment(line: &str, start: usize, end: usize) -> bool {
    let Some((left_start, left_end, right_start, right_end)) = connect_endpoint_ranges(line) else {
        return false;
    };
    (start >= left_start && end <= left_end) || (start >= right_start && end <= right_end)
}

fn is_connect_phrase(line: &str) -> bool {
    connect_endpoint_ranges(line).is_some()
}

fn connect_endpoint_ranges(line: &str) -> Option<(usize, usize, usize, usize)> {
    let leading = line.len().saturating_sub(line.trim_start().len());
    let rest = line.get(leading..)?;
    let after_connect = rest.strip_prefix("connect ")?;
    let left_start = leading + "connect ".len();
    let to_relative = after_connect.find(" to ")?;
    let left_end = left_start + to_relative;
    let right_start = left_end + " to ".len();
    let right_tail = line.get(right_start..)?;
    let right_len = right_tail
        .find(|character: char| character.is_whitespace() || character == '{')
        .unwrap_or(right_tail.len());
    let right_end = right_start + right_len;
    if left_start >= left_end || right_start >= right_end {
        return None;
    }
    Some((left_start, left_end, right_start, right_end))
}

fn is_identifier_label_token(line: &str, end: usize) -> bool {
    let bytes = line.as_bytes();
    let mut index = end;
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    match bytes.get(index).copied() {
        Some(b':') => true,
        Some(b'=') => bytes.get(index + 1).copied() != Some(b'='),
        _ => false,
    }
}

fn is_model_value_operand(line: &str, token: &str, start: usize, end: usize) -> bool {
    if token != "model" {
        return false;
    }
    if previous_identifier_before(line, start) == Some("predict")
        && next_identifier_after(line, end) == Some("using")
    {
        return true;
    }
    matches!(previous_non_whitespace_before(line, start), Some('(' | ','))
        && matches!(next_non_whitespace_after(line, end), Some(')' | ','))
}

fn previous_non_whitespace_before(line: &str, start: usize) -> Option<char> {
    line.get(..start)?
        .chars()
        .rev()
        .find(|character| !character.is_whitespace())
}

fn member_receiver_boundary(line: &str, start: usize) -> bool {
    let bytes = line.as_bytes();
    start
        .checked_sub(1)
        .and_then(|index| bytes.get(index).copied())
        .is_none_or(|byte| !is_ident_byte(byte))
}

fn is_string_literal_expression(value: &str) -> bool {
    let trimmed = value.trim();
    string_literal_byte_range_at(trimmed, 0)
        .is_some_and(|(start, end)| start == 0 && end == trimmed.len())
}

fn is_known_unit_symbol(value: &str) -> bool {
    all_unit_infos().iter().any(|unit| unit.symbol == value)
}

fn is_unit_denominator_token(line: &str, start: usize, token: &str, units: &[&str]) -> bool {
    if !units.contains(&token) {
        return false;
    }
    let bytes = line.as_bytes();
    start
        .checked_sub(1)
        .and_then(|index| bytes.get(index).copied())
        == Some(b'/')
}
fn is_unit_boundary(line: &str, start: usize, end: usize) -> bool {
    let bytes = line.as_bytes();
    let before = start
        .checked_sub(1)
        .and_then(|index| bytes.get(index).copied());
    let after = bytes.get(end).copied();
    let attached_percent =
        line.get(start..end) == Some("%") && before.is_some_and(|byte| byte.is_ascii_digit());
    (attached_percent || before.is_none_or(|byte| !is_unit_byte(byte)))
        && after.is_none_or(|byte| !is_unit_byte(byte))
}

fn is_dimensionless_unit_annotation(line: &str, start: usize, end: usize) -> bool {
    let before = line.get(..start).unwrap_or_default().trim_end();
    let after = line.get(end..).unwrap_or_default().trim_start();
    before.ends_with('[') && after.starts_with(']')
}

fn is_dimensionless_literal_unit(line: &str, start: usize) -> bool {
    let before = line.get(..start).unwrap_or_default();
    if !before.chars().last().is_some_and(char::is_whitespace) {
        return false;
    }
    before.split_whitespace().next_back().is_some_and(|value| {
        eng_compiler::parse_numeric_literal(value).is_some_and(|(_value, unit)| unit.is_none())
    })
}

fn is_unit_byte(byte: u8) -> bool {
    matches!(byte, b'_' | b'/' | b'^' | b'%') || byte.is_ascii_alphanumeric()
}

fn is_ident_start(byte: u8) -> bool {
    byte == b'_' || byte.is_ascii_alphabetic()
}

fn public_type_completion_base(type_name: &str) -> &str {
    type_name
        .split_once('[')
        .map_or(type_name, |(base, _)| base)
}

fn public_generic_type_base(type_name: &str) -> Option<&str> {
    type_name.split_once('[').map(|(base, _)| base)
}

fn skip_ascii_whitespace(bytes: &[u8], mut index: usize, end: usize) -> usize {
    while index < end && index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    index
}

fn ranges_overlap(
    left_start: usize,
    left_end: usize,
    right_start: usize,
    right_end: usize,
) -> bool {
    left_start < right_end && right_start < left_end
}

fn utf16_len(value: &str) -> usize {
    value.encode_utf16().count()
}

pub fn diagnostic_json(diagnostic: &LspDiagnostic) -> Value {
    json!({
        "range": {
            "start": {
                "line": diagnostic.line.saturating_sub(1),
                "character": diagnostic.start_character
            },
            "end": {
                "line": diagnostic.line.saturating_sub(1),
                "character": diagnostic.end_character
            }
        },
        "severity": lsp_severity(&diagnostic.severity),
        "source": "eng",
        "code": diagnostic.code,
        "message": match &diagnostic.help {
            Some(help) => format!("{}\n{}", diagnostic.message, help),
            None => diagnostic.message.clone(),
        }
    })
}

pub fn completion_json(completion: &LspCompletion) -> Value {
    completion_json_with_kind(completion, json!(completion_kind(&completion.kind)))
}

pub fn editor_completion_json(completion: &LspCompletion) -> Value {
    completion_json_with_kind(completion, json!(completion.kind))
}

fn completion_json_with_kind(completion: &LspCompletion, kind: Value) -> Value {
    let mut object = serde_json::Map::new();
    object.insert("label".to_owned(), json!(completion.label));
    object.insert("kind".to_owned(), kind);
    object.insert(
        "lsp_kind".to_owned(),
        json!(completion_kind(&completion.kind)),
    );
    object.insert("detail".to_owned(), json!(completion.detail));
    if let Some(insert) = &completion.insert {
        object.insert("insert".to_owned(), json!(insert));
    }
    if let Some(insert_snippet) = &completion.insert_snippet {
        object.insert("insert_snippet".to_owned(), json!(insert_snippet));
    }
    Value::Object(object)
}

pub fn hover_json(hover: &LspHover) -> Value {
    let mut value = format!(
        "**{}**\n\nKind: {}\n\n{}",
        hover.name,
        hover_kind_label(&hover.kind),
        hover.detail
    );
    if let Some(quantity_kind) = hover_quantity_kind(&hover.quantity_kind) {
        value.push_str(&format!("\n\nQuantity: `{quantity_kind}`"));
    }
    if let Some(display_unit) = hover_display_unit(&hover.display_unit) {
        value.push_str(&format!("\n\nDisplay unit: `{display_unit}`"));
    }
    if let Some(status) = &hover.status {
        value.push_str(&format!("\n\nStatus: {}", hover_status_label(status)));
    }
    if let Some(source_path) = &hover.source_path {
        value.push_str(&format!("\n\nSource: `{}`", source_path.replace('`', "'")));
    }
    json!({
        "name": hover.name,
        "kind": hover.kind,
        "line": hover.line,
        "source_origin": if hover.is_root_source() { "root" } else { "import" },
        "source_path": hover.source_path,
        "quantity_kind": hover.quantity_kind,
        "display_unit": hover.display_unit,
        "status": hover.status,
        "contents": {
            "kind": "markdown",
            "value": value
        }
    })
}

pub fn signature_help_lsp_json(help: &LspSignatureHelp) -> Value {
    json!({
        "signatures": help.signatures.iter().map(|signature| json!({
            "label": signature.label,
            "documentation": {
                "kind": "markdown",
                "value": signature.documentation,
            },
            "parameters": signature.parameters.iter().map(|parameter| json!({
                "label": parameter.label,
                "documentation": {
                    "kind": "markdown",
                    "value": parameter.documentation,
                },
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "activeSignature": help.active_signature,
        "activeParameter": help.active_parameter,
    })
}

pub fn inlay_hint_lsp_json(hint: &LspInlayHint) -> Value {
    json!({
        "position": {
            "line": hint.line,
            "character": hint.character,
        },
        "label": hint.label,
        "kind": 1,
        "tooltip": {
            "kind": "markdown",
            "value": hint.tooltip,
        },
        "paddingLeft": false,
        "paddingRight": false,
        "data": {
            "name": hint.name,
        },
    })
}

fn hover_kind_label(kind: &str) -> String {
    match kind.trim() {
        "variable" => "Variable".to_owned(),
        "state_space_type" => "State-space vector type".to_owned(),
        "state_space_member" => "State-space member".to_owned(),
        "domain" => "Domain".to_owned(),
        "domain_variable" => "Domain variable".to_owned(),
        "domain_conservation" => "Domain conservation".to_owned(),
        "component" => "Component".to_owned(),
        "component_port" => "Component port".to_owned(),
        "connection" => "Connection".to_owned(),
        "component_assembly" => "Component assembly".to_owned(),
        "connection_set" => "Connection set".to_owned(),
        "assembly_equation" => "Assembly equation".to_owned(),
        "function" => "Function".to_owned(),
        "function_local" => "Function local".to_owned(),
        "where_local" => "where local".to_owned(),
        "class" => "Class".to_owned(),
        "class_field" => "Class field".to_owned(),
        "class_validation" => "Class validation".to_owned(),
        "class_method" => "Class method".to_owned(),
        "class_object" => "Class object".to_owned(),
        "object_field" => "Object field".to_owned(),
        "object_validation" => "Object validation".to_owned(),
        "unit" => "Unit".to_owned(),
        "quantity" => "Quantity".to_owned(),
        "schema_field" => "Schema field".to_owned(),
        "timeseries_axis" => "TimeSeries axis".to_owned(),
        "timeseries" => "TimeSeries".to_owned(),
        "side_effect" => "Side effect".to_owned(),
        "external_boundary" => "External boundary".to_owned(),
        "uncertainty" => "Uncertainty".to_owned(),
        "validation" => "Validation".to_owned(),
        "http_response_field" => "HTTP response field".to_owned(),
        "coverage_result_field" => "Coverage result field".to_owned(),
        "time_alignment_result_field" => "Time alignment result field".to_owned(),
        "table_field" => "Table field".to_owned(),
        "sample_table_field" => "Sample table field".to_owned(),
        "db_connection_field" => "DB connection field".to_owned(),
        "case_table_field" => "Case table field".to_owned(),
        "case_output_table_field" => "Case output field".to_owned(),
        "case_run_result_table_field" => "Case run result field".to_owned(),
        "case_result_collection_table_field" => "Case result collection field".to_owned(),
        "model_field" => "Model field".to_owned(),
        "prediction_table_field" => "Prediction table field".to_owned(),
        value => hover_label_text(value),
    }
}

fn hover_status_label(status: &str) -> String {
    status
        .trim()
        .split(['_', '-'])
        .filter(|part| !part.is_empty())
        .enumerate()
        .map(|(index, part)| hover_status_word(part, index))
        .collect::<Vec<_>>()
        .join(" ")
}

fn hover_status_word(word: &str, index: usize) -> String {
    match word {
        "api" | "db" | "http" | "jit" | "lsp" | "sha" | "ttl" => word.to_uppercase(),
        value if index == 0 => hover_label_word(value),
        value => value.to_owned(),
    }
}

fn hover_label_text(value: &str) -> String {
    value
        .trim()
        .split(['_', '-'])
        .filter(|part| !part.is_empty())
        .map(hover_label_word)
        .collect::<Vec<_>>()
        .join(" ")
}

fn hover_label_word(word: &str) -> String {
    match word {
        "db" => "DB".to_owned(),
        "http" => "HTTP".to_owned(),
        value => {
            let mut chars = value.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        }
    }
}

fn hover_display_unit(display_unit: &str) -> Option<&str> {
    let trimmed = display_unit.trim();
    if trimmed.is_empty() || trimmed == "-" {
        None
    } else {
        Some(trimmed)
    }
}

fn hover_quantity_kind(quantity_kind: &str) -> Option<&str> {
    let trimmed = quantity_kind.trim();
    if trimmed.is_empty() || trimmed == "-" {
        None
    } else {
        Some(trimmed)
    }
}

fn push_public_member_field_hovers(hovers: &mut Vec<LspHover>, report: &CheckReport, source: &str) {
    for binding in &report.semantic_program.typed_bindings {
        let Some((fields, kind)) = public_member_hover_fields(&binding.semantic_type.quantity_kind)
        else {
            continue;
        };
        push_member_field_hovers(
            hovers,
            source,
            &binding.name,
            &binding.semantic_type.quantity_kind,
            fields,
            kind,
        );
    }
}

fn public_member_hover_fields(
    quantity_kind: &str,
) -> Option<(&'static [(&'static str, &'static str)], &'static str)> {
    match quantity_kind {
        "HttpResponse" => Some((HTTP_RESPONSE_FIELD_COMPLETIONS, "http_response_field")),
        "CoverageResult" => Some((COVERAGE_RESULT_FIELD_COMPLETIONS, "coverage_result_field")),
        "TimeSeriesAlignmentResult" => Some((
            TIME_ALIGNMENT_RESULT_FIELD_COMPLETIONS,
            "time_alignment_result_field",
        )),
        "Table[Sample]" => Some((SAMPLE_TABLE_FIELD_COMPLETIONS, "sample_table_field")),
        "DbConnection" => Some((DB_CONNECTION_FIELD_COMPLETIONS, "db_connection_field")),
        "Table[Case]" => Some((CASE_TABLE_FIELD_COMPLETIONS, "case_table_field")),
        "Table[CaseOutput]" => Some((
            CASE_OUTPUT_TABLE_FIELD_COMPLETIONS,
            "case_output_table_field",
        )),
        "Table[CaseRunResult]" => Some((
            CASE_RUN_RESULT_TABLE_FIELD_COMPLETIONS,
            "case_run_result_table_field",
        )),
        "Table[CaseResultCollection]" => Some((
            CASE_RESULT_COLLECTION_TABLE_FIELD_COMPLETIONS,
            "case_result_collection_table_field",
        )),
        "Table[Prediction]" => Some((PREDICTION_TABLE_FIELD_COMPLETIONS, "prediction_table_field")),
        value if value.starts_with("Model[") || value == "ModelMetrics" => {
            Some((MODEL_FIELD_COMPLETIONS, "model_field"))
        }
        value if value.starts_with("Table[") || value.starts_with("TableTransform[") => {
            Some((TABLE_FIELD_COMPLETIONS, "table_field"))
        }
        _ => None,
    }
}

fn push_member_field_hovers(
    hovers: &mut Vec<LspHover>,
    source: &str,
    receiver: &str,
    receiver_quantity_kind: &str,
    fields: &[(&str, &str)],
    kind: &str,
) {
    if receiver.trim().is_empty() {
        return;
    }
    let needle = format!("{receiver}.");
    for (line_index, line) in source.lines().enumerate() {
        for (range_start, range_end) in code_ranges(line) {
            let mut search_start = range_start;
            while search_start < range_end {
                let Some(relative) = line[search_start..range_end].find(&needle) else {
                    break;
                };
                let receiver_start = search_start + relative;
                let receiver_end = receiver_start + receiver.len();
                let field_start = receiver_end + 1;
                search_start = field_start;
                if !member_receiver_boundary(line, receiver_start) {
                    continue;
                }
                let bytes = line.as_bytes();
                if field_start >= range_end
                    || field_start >= bytes.len()
                    || !is_ident_start(bytes[field_start])
                {
                    continue;
                }
                let mut field_end = field_start + 1;
                while field_end < range_end
                    && field_end < bytes.len()
                    && is_ident_byte(bytes[field_end])
                {
                    field_end += 1;
                }
                let field = &line[field_start..field_end];
                let Some((_, detail)) = fields.iter().find(|(candidate, _)| *candidate == field)
                else {
                    continue;
                };
                let access_start = member_access_path_start(line, receiver_start);
                hovers.push(LspHover {
                    name: line[access_start..field_end].to_owned(),
                    kind: kind.to_owned(),
                    line: line_index + 1,
                    source_id: SourceSpan::ROOT_SOURCE_ID,
                    source_path: None,
                    detail: format!("{detail}; member of {receiver_quantity_kind}"),
                    quantity_kind: public_member_field_quantity_kind(field).to_owned(),
                    display_unit: "-".to_owned(),
                    status: Some("metadata".to_owned()),
                });
                search_start = field_end;
            }
        }
    }
}

fn member_access_path_start(line: &str, receiver_start: usize) -> usize {
    let bytes = line.as_bytes();
    let mut start = receiver_start;
    while start > 0 && bytes[start - 1] == b'.' {
        let dot = start - 1;
        let mut segment_start = dot;
        while segment_start > 0 && is_ident_byte(bytes[segment_start - 1]) {
            segment_start -= 1;
        }
        if segment_start == dot {
            break;
        }
        start = segment_start;
    }
    start
}

fn public_member_field_quantity_kind(field: &str) -> &'static str {
    match field {
        "status_code" | "seed" | "rows" => "Int",
        "rmse" | "mae" => "DimensionlessNumber",
        "r2" => "Ratio",
        "complete" | "materialized" => "Bool",
        "max_gap_hours" | "expected_step" | "resample_step" | "tolerance" => "Duration",
        "actual_count" | "expected_count" | "missing_count" => "Count",
        "source_count" | "reference_count" | "target_count" | "output_count" | "matched_count" => {
            "Count"
        }
        value if value.ends_with("_count") => "Int",
        _ => "String",
    }
}

pub fn hover_items(report: &CheckReport, source: Option<&str>) -> Vec<LspHover> {
    let mut hovers = report
        .semantic_program
        .hover_hints
        .iter()
        .map(|hover| LspHover {
            name: hover.name.clone(),
            kind: "variable".to_owned(),
            line: hover.line,
            source_id: hover.span.source_id,
            source_path: None,
            detail: hover.detail.clone(),
            quantity_kind: hover.quantity_kind.clone(),
            display_unit: hover.display_unit.clone(),
            status: None,
        })
        .collect::<Vec<_>>();

    for block in &report.semantic_program.state_space_type_blocks {
        let role = state_space_role_label(&block.role);
        hovers.push(LspHover {
            name: block.name.clone(),
            kind: "state_space_type".to_owned(),
            line: block.line,
            source_id: block.span.source_id,
            source_path: None,
            detail: format!("{role} vector type with {} member(s)", block.members.len()),
            quantity_kind: format!(
                "{}[{}]",
                state_space_vector_type_name(&block.role),
                block.name
            ),
            display_unit: "vector".to_owned(),
            status: Some("declared".to_owned()),
        });
        for member in &block.members {
            let display_unit = member.unit.as_deref().unwrap_or("-");
            hovers.push(LspHover {
                name: format!("{}.{}", block.name, member.name),
                kind: "state_space_member".to_owned(),
                line: member.line,
                source_id: member.span.source_id,
                source_path: None,
                detail: format!(
                    "{role} member {}: {} [{}] in {}",
                    member.name, member.type_name, display_unit, block.name
                ),
                quantity_kind: member.type_name.clone(),
                display_unit: display_unit.to_owned(),
                status: Some("declared".to_owned()),
            });
        }
    }

    for domain in &report.semantic_program.domains {
        hovers.push(LspHover {
            name: domain.name.clone(),
            kind: "domain".to_owned(),
            line: domain.line,
            source_id: domain.span.source_id,
            source_path: None,
            detail: format!(
                "{}, {} variable(s), {} conservation contract(s), package {}, version {}",
                domain_signature(&domain.name, &domain.type_parameters),
                domain.variables.len(),
                domain.conservations.len(),
                domain.package.as_deref().unwrap_or("-"),
                domain.version.as_deref().unwrap_or("-")
            ),
            quantity_kind: "domain".to_owned(),
            display_unit: "-".to_owned(),
            status: Some("metadata".to_owned()),
        });
        for variable in &domain.variables {
            hovers.push(LspHover {
                name: format!("{}.{}", domain.name, variable.name),
                kind: "domain_variable".to_owned(),
                line: variable.line,
                source_id: variable.span.source_id,
                source_path: None,
                detail: format!(
                    "{} variable in domain {}; canonical unit {}; dimension {}",
                    variable.role, domain.name, variable.canonical_unit, variable.dimension
                ),
                quantity_kind: variable.quantity_kind.clone(),
                display_unit: variable.display_unit.clone(),
                status: None,
            });
        }
        for conservation in &domain.conservations {
            hovers.push(LspHover {
                name: format!("{}.conservation", domain.name),
                kind: "domain_conservation".to_owned(),
                line: conservation.line,
                source_id: conservation.span.source_id,
                source_path: None,
                detail: conservation.text.clone(),
                quantity_kind: "conservation".to_owned(),
                display_unit: "-".to_owned(),
                status: Some(conservation.status.clone()),
            });
        }
    }

    for component in report.semantic_program.component_symbols() {
        let detail = component
            .template_name
            .as_deref()
            .map(|template| {
                format!(
                    "component instance of {template}, {} port(s), {} constructor argument(s)",
                    component.ports.len(),
                    component.constructor_arguments.len()
                )
            })
            .unwrap_or_else(|| format!("component template, {} port(s)", component.ports.len()));
        hovers.push(LspHover {
            name: component.name.clone(),
            kind: "component".to_owned(),
            line: component.line,
            source_id: component.span.source_id,
            source_path: None,
            detail,
            quantity_kind: "component".to_owned(),
            display_unit: "-".to_owned(),
            status: Some("metadata".to_owned()),
        });
        for port in &component.ports {
            hovers.push(LspHover {
                name: format!("{}.{}", component.name, port.name),
                kind: "component_port".to_owned(),
                line: port.line,
                source_id: port.span.source_id,
                source_path: None,
                detail: format!(
                    "port {} on component {}; {}",
                    port.name,
                    component.name,
                    port_metadata_detail(port, &report.semantic_program.domains)
                ),
                quantity_kind: "port".to_owned(),
                display_unit: port.domain.clone(),
                status: Some(port.status.clone()),
            });
        }
    }

    for connection in &report.semantic_program.connections {
        hovers.push(LspHover {
            name: format!("{} -> {}", connection.left, connection.right),
            kind: "connection".to_owned(),
            line: connection.line,
            source_id: connection.left_span.source_id,
            source_path: None,
            detail: format!(
                "connects {} to {} in domain {}",
                connection.left, connection.right, connection.domain
            ),
            quantity_kind: connection.domain.clone(),
            display_unit: "-".to_owned(),
            status: Some(connection.status.clone()),
        });
    }

    for assembly in &report.semantic_program.component_assemblies {
        hovers.push(LspHover {
            name: assembly.name.clone(),
            kind: "component_assembly".to_owned(),
            line: assembly.line,
            source_id: assembly.span.source_id,
            source_path: None,
            detail: format!(
                "{} connection set(s), {} generated equation(s), {} unknown(s), balance {}",
                assembly.connection_sets.len(),
                assembly.equations.len(),
                assembly.boundary.unknown_count,
                assembly.boundary.balance_status
            ),
            quantity_kind: "assembly".to_owned(),
            display_unit: "-".to_owned(),
            status: Some(assembly.status.clone()),
        });
        for connection_set in &assembly.connection_sets {
            hovers.push(LspHover {
                name: connection_set.name.clone(),
                kind: "connection_set".to_owned(),
                line: connection_set.line,
                source_id: assembly.span.source_id,
                source_path: None,
                detail: format!(
                    "{} port(s) in domain {}: {}",
                    connection_set.ports.len(),
                    connection_set.domain,
                    string_list(&connection_set.ports)
                ),
                quantity_kind: connection_set.domain.clone(),
                display_unit: "-".to_owned(),
                status: Some(connection_set.status.clone()),
            });
        }
        for equation in &assembly.equations {
            hovers.push(LspHover {
                name: equation.name.clone(),
                kind: "assembly_equation".to_owned(),
                line: equation.line,
                source_id: assembly.span.source_id,
                source_path: None,
                detail: format!(
                    "{}; residual {}; dependencies {}",
                    equation.expression,
                    equation.residual,
                    string_list(&equation.dependencies)
                ),
                quantity_kind: equation.domain.clone(),
                display_unit: "-".to_owned(),
                status: Some(equation.status.clone()),
            });
        }
    }

    for function in &report.semantic_program.functions {
        hovers.push(LspHover {
            name: function.name.clone(),
            kind: "function".to_owned(),
            line: function.line,
            source_id: function.span.source_id,
            source_path: None,
            detail: function_signature_detail(function),
            quantity_kind: function.return_quantity_kind.clone(),
            display_unit: function.return_display_unit.clone(),
            status: Some(function.status.clone()),
        });
        for local in &function.locals {
            hovers.push(LspHover {
                name: format!("{}.{}", function.name, local.name),
                kind: "function_local".to_owned(),
                line: local.line,
                source_id: local.span.source_id,
                source_path: None,
                detail: format!(
                    "local `{}` in function `{}` = {}",
                    local.name, function.name, local.expression
                ),
                quantity_kind: local.quantity_kind.clone(),
                display_unit: local.display_unit.clone(),
                status: Some(local.status.clone()),
            });
        }
    }

    for block in &report.semantic_program.where_blocks {
        for binding in &block.bindings {
            hovers.push(LspHover {
                name: format!("where.{}", binding.name),
                kind: "where_local".to_owned(),
                line: binding.line,
                source_id: binding.span.source_id,
                source_path: None,
                detail: format!(
                    "where local `{}` = {}; owner line {}; status {}",
                    binding.name,
                    binding.expression,
                    block
                        .owner_line
                        .map(|line| line.to_string())
                        .unwrap_or_else(|| "-".to_owned()),
                    binding.status
                ),
                quantity_kind: binding.quantity_kind.clone(),
                display_unit: binding.display_unit.clone(),
                status: Some(binding.status.clone()),
            });
        }
    }

    for class_info in &report.semantic_program.classes {
        hovers.push(LspHover {
            name: class_info.name.clone(),
            kind: "class".to_owned(),
            line: class_info.line,
            source_id: class_info.span.source_id,
            source_path: None,
            detail: format!("class with {} field(s)", class_info.fields.len()),
            quantity_kind: "class".to_owned(),
            display_unit: "-".to_owned(),
            status: Some(class_info.status.clone()),
        });
        for field in &class_info.fields {
            hovers.push(LspHover {
                name: format!("{}.{}", class_info.name, field.name),
                kind: "class_field".to_owned(),
                line: field.line,
                source_id: field.span.source_id,
                source_path: None,
                detail: format!(
                    "field {}: {} [{}], {}",
                    field.name,
                    field.type_name,
                    display_unit_label(&field.display_unit),
                    class_field_requirement(field)
                ),
                quantity_kind: field.quantity_kind.clone(),
                display_unit: field.display_unit.clone(),
                status: Some(field.status.clone()),
            });
        }
        for validation in &class_info.validations {
            hovers.push(LspHover {
                name: format!("{}.validate", class_info.name),
                kind: "class_validation".to_owned(),
                line: validation.line,
                source_id: validation.expression_span.source_id,
                source_path: None,
                detail: format!("validates {}", validation.expression),
                quantity_kind: "Bool".to_owned(),
                display_unit: "1".to_owned(),
                status: Some(validation.status.clone()),
            });
        }
        for method in &class_info.methods {
            hovers.push(LspHover {
                name: format!("{}.{}()", class_info.name, method.name),
                kind: "class_method".to_owned(),
                line: method.line,
                source_id: method.span.source_id,
                source_path: None,
                detail: format!("method {}() -> {}", method.name, method.return_type),
                quantity_kind: method.return_quantity_kind.clone(),
                display_unit: method.return_display_unit.clone(),
                status: Some(method.status.clone()),
            });
        }
    }

    for object in &report.semantic_program.class_objects {
        hovers.push(LspHover {
            name: object.name.clone(),
            kind: "class_object".to_owned(),
            line: object.line,
            source_id: object.span.source_id,
            source_path: None,
            detail: format!(
                "{} object with {} explicit field(s)",
                object.class_name,
                object.fields.len()
            ),
            quantity_kind: format!("Object[{}]", object.class_name),
            display_unit: "object".to_owned(),
            status: Some(object.status.clone()),
        });
        for field in &object.fields {
            hovers.push(LspHover {
                name: format!("{}.{}", object.name, field.name),
                kind: "object_field".to_owned(),
                line: field.line,
                source_id: field.span.source_id,
                source_path: None,
                detail: format!("{} = {}", field.name, field.expression),
                quantity_kind: field.quantity_kind.clone(),
                display_unit: field.display_unit.clone(),
                status: Some(field.status.clone()),
            });
        }
        for validation in &object.validations {
            hovers.push(LspHover {
                name: format!("{}.validate", object.name),
                kind: "object_validation".to_owned(),
                line: validation.line,
                source_id: object.span.source_id,
                source_path: None,
                detail: format!("{} => {}", validation.expression, validation.status),
                quantity_kind: "Bool".to_owned(),
                display_unit: validation.unit.clone(),
                status: Some(validation.status.clone()),
            });
        }
    }

    if let Some(source) = source {
        push_public_member_field_hovers(&mut hovers, report, source);
    }

    for hover in &mut hovers {
        hover.source_path = imported_hover_source_path(report, hover.source_id);
    }

    hovers.sort_by(|left, right| {
        left.line
            .cmp(&right.line)
            .then_with(|| left.kind.cmp(&right.kind))
            .then_with(|| left.name.cmp(&right.name))
    });
    hovers
}

fn imported_hover_source_path(report: &CheckReport, source_id: usize) -> Option<String> {
    if source_id == SourceSpan::ROOT_SOURCE_ID {
        return None;
    }
    let source_path = report.source_path_for_id(source_id)?;
    let root_path = report.source_path_for_id(SourceSpan::ROOT_SOURCE_ID)?;
    let display_path = root_path
        .parent()
        .and_then(|root| source_path.strip_prefix(root).ok())
        .unwrap_or(source_path);
    Some(display_path.to_string_lossy().replace('\\', "/"))
}

fn push_semantic_role_hovers(
    hovers: &mut Vec<LspHover>,
    source: &str,
    tokens: &[LspSemanticToken],
) {
    let mut candidates = BTreeMap::<(usize, String), (String, BTreeSet<String>)>::new();
    for token in tokens {
        if !semantic_token_needs_role_hover(token) {
            continue;
        }
        let Some(text) = semantic_token_source_text(source, token) else {
            continue;
        };
        let entry = candidates
            .entry((token.line + 1, text.to_owned()))
            .or_insert_with(|| (token.token_type.clone(), BTreeSet::new()));
        entry.1.extend(token.modifiers.iter().cloned());
    }

    for hover in hovers.iter_mut() {
        let suffix = hover.name.rsplit('.').next().unwrap_or(&hover.name);
        let label = suffix.strip_suffix("()").unwrap_or(suffix);
        if hover.kind == "variable"
            && candidates.get(&(hover.line, label.to_owned())).is_some_and(
                |(token_type, modifiers)| {
                    token_type == "property" && modifiers.contains("declaration")
                },
            )
        {
            hover.kind = "schema_field".to_owned();
        }
    }

    let mut covered = BTreeSet::<(usize, String)>::new();
    for hover in hovers.iter() {
        covered.insert((hover.line, hover.name.clone()));
        let suffix = hover.name.rsplit('.').next().unwrap_or(&hover.name);
        let label = suffix.strip_suffix("()").unwrap_or(suffix);
        covered.insert((hover.line, label.to_owned()));
    }

    for ((line, name), (token_type, modifiers)) in candidates {
        if covered.contains(&(line, name.clone())) {
            continue;
        }
        let Some(hover) = semantic_role_hover(line, name.clone(), &token_type, &modifiers) else {
            continue;
        };
        covered.insert((line, name));
        hovers.push(hover);
    }

    hovers.sort_by(|left, right| {
        left.line
            .cmp(&right.line)
            .then_with(|| left.kind.cmp(&right.kind))
            .then_with(|| left.name.cmp(&right.name))
    });
}

fn semantic_token_needs_role_hover(token: &LspSemanticToken) -> bool {
    (token.token_type == "property" && semantic_token_has_modifier(token, "declaration"))
        || [
            "unit",
            "quantity",
            "axis",
            "timeseries",
            "sideEffect",
            "external",
            "uncertain",
            "validation",
        ]
        .iter()
        .any(|modifier| semantic_token_has_modifier(token, modifier))
}

fn semantic_token_has_modifier(token: &LspSemanticToken, modifier: &str) -> bool {
    token
        .modifiers
        .iter()
        .any(|candidate| candidate == modifier)
}

fn semantic_token_source_text<'a>(source: &'a str, token: &LspSemanticToken) -> Option<&'a str> {
    let line = source.lines().nth(token.line)?;
    let start = utf16_offset_to_byte(line, token.start)?;
    let end = utf16_offset_to_byte(line, token.start + token.length)?;
    (start < end).then(|| &line[start..end])
}

fn utf16_offset_to_byte(line: &str, offset: usize) -> Option<usize> {
    if offset == 0 {
        return Some(0);
    }
    let mut utf16_offset = 0;
    for (byte_offset, character) in line.char_indices() {
        if utf16_offset == offset {
            return Some(byte_offset);
        }
        utf16_offset += character.len_utf16();
        if utf16_offset > offset {
            return None;
        }
    }
    (utf16_offset == offset).then_some(line.len())
}

fn semantic_role_hover(
    line: usize,
    name: String,
    token_type: &str,
    modifiers: &BTreeSet<String>,
) -> Option<LspHover> {
    let has = |modifier: &str| modifiers.contains(modifier);
    let (kind, description, quantity_kind, display_unit) = if has("unit") {
        (
            "unit",
            "Compiler-recognized unit spelling.",
            String::new(),
            name.clone(),
        )
    } else if has("quantity") {
        (
            "quantity",
            "Compiler-recognized quantity or quantity-bearing type.",
            name.clone(),
            "-".to_owned(),
        )
    } else if token_type == "property" && has("declaration") {
        (
            "schema_field",
            "Declared schema, class, or object field.",
            String::new(),
            "-".to_owned(),
        )
    } else if has("axis") {
        (
            "timeseries_axis",
            "TimeSeries axis used for alignment, aggregation, or integration.",
            "TimeAxis".to_owned(),
            "-".to_owned(),
        )
    } else if has("sideEffect") {
        (
            "side_effect",
            "Operation that can mutate files, processes, network state, or a database.",
            String::new(),
            "-".to_owned(),
        )
    } else if has("external") {
        (
            "external_boundary",
            "Operation or value that crosses an external runtime boundary.",
            String::new(),
            "-".to_owned(),
        )
    } else if has("uncertain") {
        (
            "uncertainty",
            "Uncertainty-bearing value, distribution, or propagation operation.",
            String::new(),
            "-".to_owned(),
        )
    } else if has("validation") {
        (
            "validation",
            "Validation, constraint, or data-quality expression.",
            "Bool".to_owned(),
            "-".to_owned(),
        )
    } else if has("timeseries") {
        (
            "timeseries",
            "TimeSeries value or temporal operation.",
            "TimeSeries".to_owned(),
            "-".to_owned(),
        )
    } else {
        return None;
    };
    let modifiers = modifiers
        .iter()
        .map(|modifier| format!("`{modifier}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let detail =
        format!("{description} Semantic token type: `{token_type}`. Modifiers: {modifiers}.");
    let status = if has("riskHigh") {
        Some("high_review_risk")
    } else if has("riskMedium") {
        Some("medium_review_risk")
    } else {
        None
    };
    Some(LspHover {
        name,
        kind: kind.to_owned(),
        line,
        source_id: SourceSpan::ROOT_SOURCE_ID,
        source_path: None,
        detail,
        quantity_kind,
        display_unit,
        status: status.map(str::to_owned),
    })
}

pub fn completion_items(report: &CheckReport) -> Vec<LspCompletion> {
    let mut seen = BTreeMap::new();
    let mut items = Vec::new();

    for (type_name, detail) in PUBLIC_TYPE_COMPLETIONS.iter().copied() {
        push_completion(&mut items, &mut seen, type_name, "class", detail);
    }

    for signature in builtin_function_signatures().iter().filter(|signature| {
        signature.name != "pNN"
            && matches!(
                signature.status.as_str(),
                "supported" | "supported_narrow" | "native_preview"
            )
    }) {
        push_completion(
            &mut items,
            &mut seen,
            &signature.name,
            "function",
            &format!("{} ({})", signature.label, signature.owner),
        );
    }

    for (label, detail) in WORKFLOW_BUILTIN_COMPLETIONS.iter().copied() {
        push_completion(&mut items, &mut seen, label, "function", detail);
    }
    for label in DIMENSIONLESS_MATH_FUNCTIONS.iter().copied() {
        push_completion(
            &mut items,
            &mut seen,
            label,
            "function",
            "Built-in dimensionless scalar math function",
        );
    }

    for keyword in COMPLETION_KEYWORDS.iter().copied() {
        push_completion(&mut items, &mut seen, keyword, "keyword", "EngLang keyword");
    }

    for (label, detail) in WORKFLOW_OPTION_COMPLETIONS.iter().copied() {
        push_completion(&mut items, &mut seen, label, "property", detail);
    }

    for module in bundled_module_registry()
        .map(|registry| registry.modules)
        .unwrap_or_default()
        .into_iter()
        .filter(|module| module.is_public_api())
    {
        push_completion(
            &mut items,
            &mut seen,
            &module.name,
            "stdlib",
            &module.completion_detail(),
        );
        for symbol in &module.symbols {
            if parse_module_function_signature(symbol).is_ok() {
                continue;
            }
            push_completion(
                &mut items,
                &mut seen,
                &module_symbol_label(symbol),
                "stdlib",
                &format!("{} {}", module.name, symbol),
            );
        }
    }

    for (label, detail) in [
        ("top workflow", "Top-level EngLang workflow starter"),
        ("args block", "Root CLI argument block starter"),
        ("schema csv", "Typed CSV schema starter"),
        ("test block", "Unit-aware test block starter"),
        ("expect table", "Native typed table expectation suite"),
        ("promote csv", "Typed CSV promotion starter"),
        ("plot line", "Line plot command starter"),
        ("log info", "Structured run log starter"),
        ("http get", "eng.net HTTP GET boundary"),
        ("http post", "eng.net HTTP POST boundary"),
        ("read text", "eng.io direct text read"),
        ("read json", "eng.io direct JSON read"),
        ("read toml", "eng.io direct TOML read"),
        ("write text", "eng.io text output"),
        ("write json", "eng.io JSON output"),
        (
            "write standard_text",
            "Write a stable text artifact from table rows",
        ),
        ("export summary to csv", "eng.io one-row summary CSV export"),
        ("open sqlite", "eng.db SQLite database handle"),
        ("write sqlite", "eng.db SQLite table write"),
        ("copy file", "eng.fs copy generated output"),
        ("move file", "eng.fs move generated output"),
        ("delete file", "eng.fs delete generated output"),
        ("mkdir dir", "eng.fs create generated output directory"),
        ("run command", "eng.process command boundary"),
        ("promote json config", "eng.config JSON file promotion"),
        (
            "promote json records",
            "eng.table JSON records table promotion",
        ),
        (
            "check coverage",
            "eng.timeseries coverage check with an explicit expected step",
        ),
        (
            "fill missing",
            "eng.timeseries missing-value interpolation with an explicit policy",
        ),
        ("promote toml config", "eng.config TOML file promotion"),
        (
            "materialize cases",
            "eng.case materialize native case rows from a table",
        ),
        (
            "apply cases",
            "eng.case apply a template or workflow step over case rows",
        ),
        (
            "apply run_case",
            "eng.case execute typed case results with verified resume and cache replay",
        ),
        (
            "collect results",
            "eng.case collect per-case outputs into a table",
        ),
        (
            "predict model using",
            "eng.model create predictions from a model and input table",
        ),
        (
            "sample grid",
            "eng.sampling deterministic grid sample table",
        ),
        (
            "sample random",
            "eng.sampling deterministic random sample table",
        ),
        ("sample lhs", "eng.sampling Latin hypercube sample table"),
    ] {
        let kind = if is_starter_snippet_label(label) {
            "snippet"
        } else {
            "stdlib"
        };
        push_completion(&mut items, &mut seen, label, kind, detail);
    }

    for binding in &report.semantic_program.typed_bindings {
        push_completion(
            &mut items,
            &mut seen,
            &binding.name,
            "variable",
            &format!(
                "{} [{}]",
                binding.semantic_type.quantity_kind, binding.semantic_type.display_unit
            ),
        );
        if binding.semantic_type.quantity_kind == "HttpResponse" {
            for (field, detail) in HTTP_RESPONSE_FIELD_COMPLETIONS {
                push_completion(
                    &mut items,
                    &mut seen,
                    &format!("{}.{}", binding.name, field),
                    "property",
                    detail,
                );
            }
        }
        if binding.semantic_type.quantity_kind == "CoverageResult" {
            for (field, detail) in COVERAGE_RESULT_FIELD_COMPLETIONS {
                push_completion(
                    &mut items,
                    &mut seen,
                    &format!("{}.{}", binding.name, field),
                    "property",
                    detail,
                );
            }
        }
        if binding.semantic_type.quantity_kind == "TimeSeriesAlignmentResult" {
            for (field, detail) in TIME_ALIGNMENT_RESULT_FIELD_COMPLETIONS {
                push_completion(
                    &mut items,
                    &mut seen,
                    &format!("{}.{}", binding.name, field),
                    "property",
                    detail,
                );
            }
        }
        if binding.semantic_type.quantity_kind.starts_with("Table[")
            || binding
                .semantic_type
                .quantity_kind
                .starts_with("TableTransform[")
        {
            for (field, detail) in TABLE_FIELD_COMPLETIONS {
                push_completion(
                    &mut items,
                    &mut seen,
                    &format!("{}.{}", binding.name, field),
                    "property",
                    detail,
                );
            }
        }
        if binding.semantic_type.quantity_kind == "Table[Sample]" {
            for (field, detail) in SAMPLE_TABLE_FIELD_COMPLETIONS {
                push_completion(
                    &mut items,
                    &mut seen,
                    &format!("{}.{}", binding.name, field),
                    "property",
                    detail,
                );
            }
        }
        if binding.semantic_type.quantity_kind == "DbConnection" {
            for (field, detail) in DB_CONNECTION_FIELD_COMPLETIONS {
                push_completion(
                    &mut items,
                    &mut seen,
                    &format!("{}.{}", binding.name, field),
                    "property",
                    detail,
                );
            }
        }
        if binding.semantic_type.quantity_kind == "Table[Case]" {
            for (field, detail) in CASE_TABLE_FIELD_COMPLETIONS {
                push_completion(
                    &mut items,
                    &mut seen,
                    &format!("{}.{}", binding.name, field),
                    "property",
                    detail,
                );
            }
        }
        if binding.semantic_type.quantity_kind == "Table[CaseOutput]" {
            for (field, detail) in CASE_OUTPUT_TABLE_FIELD_COMPLETIONS {
                push_completion(
                    &mut items,
                    &mut seen,
                    &format!("{}.{}", binding.name, field),
                    "property",
                    detail,
                );
            }
        }
        if binding.semantic_type.quantity_kind == "Table[CaseRunResult]" {
            for (field, detail) in CASE_RUN_RESULT_TABLE_FIELD_COMPLETIONS {
                push_completion(
                    &mut items,
                    &mut seen,
                    &format!("{}.{}", binding.name, field),
                    "property",
                    detail,
                );
            }
        }
        if binding.semantic_type.quantity_kind == "Table[CaseResultCollection]" {
            for (field, detail) in CASE_RESULT_COLLECTION_TABLE_FIELD_COMPLETIONS {
                push_completion(
                    &mut items,
                    &mut seen,
                    &format!("{}.{}", binding.name, field),
                    "property",
                    detail,
                );
            }
        }
        if binding.semantic_type.quantity_kind == "Table[Prediction]" {
            for (field, detail) in PREDICTION_TABLE_FIELD_COMPLETIONS {
                push_completion(
                    &mut items,
                    &mut seen,
                    &format!("{}.{}", binding.name, field),
                    "property",
                    detail,
                );
            }
        }
        if binding.semantic_type.quantity_kind.starts_with("Model[")
            || binding.semantic_type.quantity_kind == "ModelMetrics"
        {
            for (field, detail) in MODEL_FIELD_COMPLETIONS {
                push_completion(
                    &mut items,
                    &mut seen,
                    &format!("{}.{}", binding.name, field),
                    "property",
                    detail,
                );
            }
        }
        if binding.semantic_type.quantity_kind == "TableRow" {
            if let Some(schema_name) = table_row_schema_name(report, &binding.name) {
                if let Some(schema) = report
                    .semantic_program
                    .schemas
                    .iter()
                    .find(|schema| schema.name == schema_name)
                {
                    for column in &schema.columns {
                        push_completion(
                            &mut items,
                            &mut seen,
                            &format!("{}.{}", binding.name, column.name),
                            "property",
                            &format!(
                                "{} [{}] from {}: {}",
                                column.type_name,
                                column.unit.as_deref().unwrap_or("schema-defined"),
                                binding.name,
                                schema.name
                            ),
                        );
                    }
                }
            }
        }
    }

    for schema in &report.semantic_program.schemas {
        for column in &schema.columns {
            push_completion(
                &mut items,
                &mut seen,
                &column.name,
                "property",
                &format!(
                    "{} [{}]",
                    column.type_name,
                    column.unit.as_deref().unwrap_or("schema-defined")
                ),
            );
        }
    }

    for block in &report.semantic_program.state_space_type_blocks {
        let role = state_space_role_label(&block.role);
        push_completion(
            &mut items,
            &mut seen,
            &block.name,
            "class",
            &format!("{role} vector type with {} member(s)", block.members.len()),
        );
        for member in &block.members {
            let detail = format!(
                "{role} member {} [{}] in {}",
                member.type_name,
                member.unit.as_deref().unwrap_or("-"),
                block.name
            );
            push_completion(&mut items, &mut seen, &member.name, "property", &detail);
            push_completion(
                &mut items,
                &mut seen,
                &format!("{}.{}", block.name, member.name),
                "property",
                &detail,
            );
        }
    }

    for domain in &report.semantic_program.domains {
        push_completion(
            &mut items,
            &mut seen,
            &domain.name,
            "class",
            &format!(
                "domain {}, {} variable(s), {} conservation(s)",
                domain_signature(&domain.name, &domain.type_parameters),
                domain.variables.len(),
                domain.conservations.len()
            ),
        );
        for variable in &domain.variables {
            push_completion(
                &mut items,
                &mut seen,
                &format!("{}.{}", domain.name, variable.name),
                "property",
                &format!(
                    "{} {} [{}]",
                    variable.role, variable.quantity_kind, variable.display_unit
                ),
            );
        }
    }

    for component in report.semantic_program.component_symbols() {
        let detail = component
            .template_name
            .as_deref()
            .map(|template| {
                format!(
                    "component instance of {template}, {} port(s), {} constructor argument(s)",
                    component.ports.len(),
                    component.constructor_arguments.len()
                )
            })
            .unwrap_or_else(|| format!("component template, {} port(s)", component.ports.len()));
        push_completion(&mut items, &mut seen, &component.name, "class", &detail);
        for port in &component.ports {
            push_completion(
                &mut items,
                &mut seen,
                &format!("{}.{}", component.name, port.name),
                "property",
                &format!("port domain {} ({})", port.domain, port.status),
            );
        }
    }

    for assembly in &report.semantic_program.component_assemblies {
        push_completion(
            &mut items,
            &mut seen,
            &assembly.name,
            "value",
            &format!(
                "component assembly, {} equation(s), {} unknown(s)",
                assembly.equations.len(),
                assembly.boundary.unknown_count
            ),
        );
        for equation in &assembly.equations {
            push_completion(
                &mut items,
                &mut seen,
                &equation.name,
                "function",
                &format!("{} generated equation ({})", equation.kind, equation.status),
            );
        }
    }

    for function in &report.semantic_program.functions {
        push_completion(
            &mut items,
            &mut seen,
            &function.name,
            "function",
            &function_signature_detail(function),
        );
    }

    for class_info in &report.semantic_program.classes {
        push_completion(
            &mut items,
            &mut seen,
            &class_info.name,
            "class",
            &format!("class with {} field(s)", class_info.fields.len()),
        );
        for field in &class_info.fields {
            push_completion(
                &mut items,
                &mut seen,
                &format!("{}.{}", class_info.name, field.name),
                "property",
                &class_field_completion_detail(field, &class_info.name),
            );
        }
        for method in &class_info.methods {
            push_completion(
                &mut items,
                &mut seen,
                &format!("{}.{}()", class_info.name, method.name),
                "method",
                &format!(
                    "method returns {} [{}]",
                    method.return_type,
                    display_unit_label(&method.return_display_unit)
                ),
            );
        }
    }

    for object in &report.semantic_program.class_objects {
        for field in &object.fields {
            push_completion(
                &mut items,
                &mut seen,
                &format!("{}.{}", object.name, field.name),
                "property",
                &format!("{} [{}]", field.quantity_kind, field.display_unit),
            );
        }
    }

    for quantity in all_quantity_completions() {
        push_completion(
            &mut items,
            &mut seen,
            quantity.quantity_kind,
            "class",
            &format!("canonical unit {}", quantity.canonical_unit),
        );
    }

    for unit in all_unit_infos() {
        push_completion(
            &mut items,
            &mut seen,
            unit.symbol,
            "unit",
            &format!("{} unit", unit.quantity_hint),
        );
    }

    items
}

fn module_symbol_label(symbol: &str) -> String {
    let name = symbol
        .split_once('(')
        .map(|(name, _)| name)
        .unwrap_or(symbol)
        .trim();
    if name == "exists" {
        "exists path".to_owned()
    } else {
        format!("{name}(...)")
    }
}

fn table_row_schema_name<'a>(report: &'a CheckReport, receiver: &str) -> Option<&'a str> {
    let transform = report
        .semantic_program
        .table_transforms
        .iter()
        .find(|transform| {
            receiver_matches_binding_name(receiver, &transform.binding)
                && transform.operation == "require_one"
        })?;
    transform
        .schema_name
        .as_deref()
        .or_else(|| table_transform_source_schema_name(report, &transform.source_table, 0))
}

fn table_transform_source_schema_name<'a>(
    report: &'a CheckReport,
    source: &str,
    depth: usize,
) -> Option<&'a str> {
    if depth > 16 {
        return None;
    }
    if let Some(promotion) = report
        .semantic_program
        .csv_promotions
        .iter()
        .find(|promotion| promotion.binding == source)
    {
        return Some(promotion.schema_name.as_str());
    }
    let transform = report
        .semantic_program
        .table_transforms
        .iter()
        .find(|transform| transform.binding == source)?;
    transform
        .schema_name
        .as_deref()
        .or_else(|| table_transform_source_schema_name(report, &transform.source_table, depth + 1))
}

#[derive(Debug, Eq, PartialEq)]
struct SignatureHelpContext {
    callee: String,
    active_parameter: usize,
}

pub fn signature_help_at(
    report: &CheckReport,
    source: &str,
    line: usize,
    character: usize,
) -> Option<LspSignatureHelp> {
    let context = signature_help_context(source, line, character)?;
    if let Some(function) = report
        .semantic_program
        .functions
        .iter()
        .find(|function| function.name == context.callee)
    {
        return Some(function_signature_help(function, context.active_parameter));
    }
    class_method_signature_help(report, &context)
        .or_else(|| builtin_function_signature_help(&context))
}

fn function_signature_help(function: &FunctionInfo, active_parameter: usize) -> LspSignatureHelp {
    let parameters = function
        .parameters
        .iter()
        .map(|parameter| LspParameterInformation {
            label: function_parameter_label(parameter),
            documentation: format!(
                "Quantity: `{}`; display unit: `{}`.",
                parameter.quantity_kind,
                display_unit_label(&parameter.display_unit)
            ),
        })
        .collect::<Vec<_>>();
    LspSignatureHelp {
        signatures: vec![LspSignatureInformation {
            label: function_call_signature_label(function),
            documentation: format!(
                "User-defined function returning `{} [{}]`.",
                function.return_quantity_kind,
                display_unit_label(&function.return_display_unit)
            ),
            parameters,
        }],
        active_signature: 0,
        active_parameter: active_parameter.min(function.parameters.len().saturating_sub(1)),
    }
}

fn class_method_signature_help(
    report: &CheckReport,
    context: &SignatureHelpContext,
) -> Option<LspSignatureHelp> {
    let (receiver, method_name) = context.callee.rsplit_once('.')?;
    let object = report
        .semantic_program
        .class_objects
        .iter()
        .find(|object| receiver_matches_binding_name(receiver, &object.name))?;
    let class_info = report
        .semantic_program
        .classes
        .iter()
        .find(|class_info| class_info.name == object.class_name)?;
    let method = class_info
        .methods
        .iter()
        .find(|method| method.name == method_name)?;
    Some(LspSignatureHelp {
        signatures: vec![LspSignatureInformation {
            label: class_method_call_signature_label(&context.callee, method),
            documentation: format!(
                "Zero-argument method from `{}` returning `{} [{}]`.",
                object.class_name,
                method.return_type,
                display_unit_label(&method.return_display_unit)
            ),
            parameters: Vec::new(),
        }],
        active_signature: 0,
        active_parameter: 0,
    })
}

fn builtin_function_signature_help(context: &SignatureHelpContext) -> Option<LspSignatureHelp> {
    let builtin_signatures = builtin_function_signatures_for_name(&context.callee);
    if builtin_signatures.is_empty() {
        return None;
    }
    let active_signature = builtin_signatures
        .iter()
        .position(|signature| context.active_parameter < signature.parameters.len())
        .unwrap_or(0);
    let active_parameter = context.active_parameter.min(
        builtin_signatures[active_signature]
            .parameters
            .len()
            .saturating_sub(1),
    );
    Some(LspSignatureHelp {
        signatures: builtin_signatures
            .iter()
            .map(|signature| LspSignatureInformation {
                label: signature.label.clone(),
                documentation: format!(
                    "{} ({}). {}",
                    signature.owner, signature.status_label, signature.documentation
                ),
                parameters: signature
                    .parameters
                    .iter()
                    .map(|parameter| LspParameterInformation {
                        label: parameter.label.clone(),
                        documentation: format!(
                            "{} parameter {} expects {}.",
                            if parameter.optional {
                                "Optional"
                            } else {
                                "Required"
                            },
                            parameter.name,
                            parameter.type_name
                        ),
                    })
                    .collect(),
            })
            .collect(),
        active_signature,
        active_parameter,
    })
}

fn function_call_signature_label(function: &FunctionInfo) -> String {
    let parameters = function
        .parameters
        .iter()
        .map(function_parameter_label)
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{}({}) -> {} [{}]",
        function.name,
        parameters,
        function.return_quantity_kind,
        display_unit_label(&function.return_display_unit)
    )
}

fn function_parameter_label(parameter: &FunctionParamInfo) -> String {
    format!(
        "{}: {} [{}]",
        parameter.name,
        parameter.quantity_kind,
        display_unit_label(&parameter.display_unit)
    )
}

fn class_method_call_signature_label(callee: &str, method: &ClassMethodInfo) -> String {
    format!(
        "{}() -> {} [{}]",
        callee,
        method.return_type,
        display_unit_label(&method.return_display_unit)
    )
}

fn signature_help_context(
    source: &str,
    line: usize,
    character: usize,
) -> Option<SignatureHelpContext> {
    let before_cursor = source_prefix_at_position(source, line, character)?;
    let open_paren = last_unmatched_open_paren(&before_cursor)?;
    let (callee, callee_start) = call_target_before_open_paren(&before_cursor, open_paren)?;
    if declaration_keyword_before_target(&before_cursor, callee_start)
        .is_some_and(|keyword| matches!(keyword, "fn" | "method"))
    {
        return None;
    }
    let active_parameter = active_signature_parameter(&before_cursor[open_paren + 1..])?;
    Some(SignatureHelpContext {
        callee,
        active_parameter,
    })
}

fn call_target_before_open_paren(value: &str, open_paren: usize) -> Option<(String, usize)> {
    let bytes = value.as_bytes();
    let mut end = open_paren.min(bytes.len());
    while end > 0 && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && (is_ident_byte(bytes[start - 1]) || bytes[start - 1] == b'.') {
        start -= 1;
    }
    let target = value.get(start..end)?;
    if target.is_empty() || !target.split('.').all(is_identifier) {
        return None;
    }
    Some((target.to_owned(), start))
}

fn declaration_keyword_before_target(value: &str, target_start: usize) -> Option<&str> {
    let bytes = value.as_bytes();
    let mut end = target_start.min(bytes.len());
    while end > 0 && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && is_ident_byte(bytes[start - 1]) {
        start -= 1;
    }
    (start < end && is_ident_start(bytes[start])).then_some(&value[start..end])
}

fn active_signature_parameter(arguments: &str) -> Option<usize> {
    let mut active_parameter = 0usize;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut in_line_comment = false;
    for (index, character) in arguments.char_indices() {
        if in_line_comment {
            if character == '\n' {
                in_line_comment = false;
            }
            continue;
        }
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        match character {
            '"' => in_string = true,
            '#' => in_line_comment = true,
            '/' if arguments[index..].starts_with("//") => in_line_comment = true,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => active_parameter += 1,
            _ => {}
        }
    }
    (!in_line_comment).then_some(active_parameter)
}

pub fn completion_items_at(
    report: &CheckReport,
    source: &str,
    line: usize,
    character: usize,
) -> Vec<LspCompletion> {
    if let Some(prefix) = sample_method_completion_prefix(source, line, character) {
        let mut seen = BTreeMap::new();
        let mut items = Vec::new();
        for (label, detail) in SAMPLE_METHOD_COMPLETIONS {
            if prefix.is_empty() || label.starts_with(&prefix) {
                push_completion(&mut items, &mut seen, label, "keyword", detail);
            }
        }
        return items;
    }

    if let Some(context) = with_block_completion_context(source, line) {
        let mut seen = BTreeMap::new();
        let mut items = Vec::new();
        if let Some(labels) = with_block_option_labels(&context.owner_text) {
            for label in labels {
                if context.assigned_options.contains(*label) {
                    continue;
                }
                if let Some(detail) = contextual_workflow_option_completion_detail(label) {
                    push_completion(&mut items, &mut seen, label, "property", detail);
                }
            }
        }
        if !items.is_empty() {
            return items;
        }
    }

    if let Some(context) = object_field_completion_context(report, source, line, character) {
        if let Some(class_info) = report
            .semantic_program
            .classes
            .iter()
            .find(|class_info| class_info.name == context.class_name)
        {
            let mut seen = BTreeMap::new();
            let mut items = Vec::new();
            for field in &class_info.fields {
                if context.assigned_fields.contains(&field.name) {
                    continue;
                }
                if context.prefix.is_empty() || field.name.starts_with(&context.prefix) {
                    push_completion(
                        &mut items,
                        &mut seen,
                        &field.name,
                        "property",
                        &class_field_completion_detail(field, &class_info.name),
                    );
                }
            }
            if !items.is_empty() {
                return items;
            }
        }
    }

    if let Some((receiver, prefix)) = member_completion_context(source, line, character) {
        if report
            .semantic_program
            .typed_bindings
            .iter()
            .any(|binding| {
                receiver_matches_binding_name(&receiver, &binding.name)
                    && binding.semantic_type.quantity_kind == "HttpResponse"
            })
        {
            let mut seen = BTreeMap::new();
            let mut items = Vec::new();
            for (field, detail) in HTTP_RESPONSE_FIELD_COMPLETIONS {
                if prefix.is_empty() || field.starts_with(&prefix) {
                    push_completion(&mut items, &mut seen, field, "property", detail);
                }
            }
            return items;
        }
        if report
            .semantic_program
            .typed_bindings
            .iter()
            .any(|binding| {
                receiver_matches_binding_name(&receiver, &binding.name)
                    && binding.semantic_type.quantity_kind == "TimeSeriesAlignmentResult"
            })
        {
            let mut seen = BTreeMap::new();
            let mut items = Vec::new();
            for (field, detail) in TIME_ALIGNMENT_RESULT_FIELD_COMPLETIONS {
                if prefix.is_empty() || field.starts_with(&prefix) {
                    push_completion(&mut items, &mut seen, field, "property", detail);
                }
            }
            return items;
        }
        if report
            .semantic_program
            .typed_bindings
            .iter()
            .any(|binding| {
                receiver_matches_binding_name(&receiver, &binding.name)
                    && binding.semantic_type.quantity_kind == "CoverageResult"
            })
        {
            let mut seen = BTreeMap::new();
            let mut items = Vec::new();
            for (field, detail) in COVERAGE_RESULT_FIELD_COMPLETIONS {
                if prefix.is_empty() || field.starts_with(&prefix) {
                    push_completion(&mut items, &mut seen, field, "property", detail);
                }
            }
            return items;
        }
        if report
            .semantic_program
            .typed_bindings
            .iter()
            .any(|binding| {
                receiver_matches_binding_name(&receiver, &binding.name)
                    && binding.semantic_type.quantity_kind == "Table[Sample]"
            })
        {
            let mut seen = BTreeMap::new();
            let mut items = Vec::new();
            for (field, detail) in SAMPLE_TABLE_FIELD_COMPLETIONS {
                if prefix.is_empty() || field.starts_with(&prefix) {
                    push_completion(&mut items, &mut seen, field, "property", detail);
                }
            }
            return items;
        }
        if report
            .semantic_program
            .typed_bindings
            .iter()
            .any(|binding| {
                receiver_matches_binding_name(&receiver, &binding.name)
                    && binding.semantic_type.quantity_kind == "DbConnection"
            })
        {
            let mut seen = BTreeMap::new();
            let mut items = Vec::new();
            for (field, detail) in DB_CONNECTION_FIELD_COMPLETIONS {
                if prefix.is_empty() || field.starts_with(&prefix) {
                    push_completion(&mut items, &mut seen, field, "property", detail);
                }
            }
            return items;
        }
        if let Some(fields) = report
            .semantic_program
            .typed_bindings
            .iter()
            .find_map(|binding| {
                if !receiver_matches_binding_name(&receiver, &binding.name) {
                    return None;
                }
                match binding.semantic_type.quantity_kind.as_str() {
                    "Table[Case]" => Some(CASE_TABLE_FIELD_COMPLETIONS),
                    "Table[CaseOutput]" => Some(CASE_OUTPUT_TABLE_FIELD_COMPLETIONS),
                    "Table[CaseRunResult]" => Some(CASE_RUN_RESULT_TABLE_FIELD_COMPLETIONS),
                    "Table[CaseResultCollection]" => {
                        Some(CASE_RESULT_COLLECTION_TABLE_FIELD_COMPLETIONS)
                    }
                    "Table[Prediction]" => Some(PREDICTION_TABLE_FIELD_COMPLETIONS),
                    value if value.starts_with("Model[") || value == "ModelMetrics" => {
                        Some(MODEL_FIELD_COMPLETIONS)
                    }
                    _ => None,
                }
            })
        {
            let mut seen = BTreeMap::new();
            let mut items = Vec::new();
            for (field, detail) in fields {
                if prefix.is_empty() || field.starts_with(&prefix) {
                    push_completion(&mut items, &mut seen, field, "property", detail);
                }
            }
            return items;
        }
        let mut generic_table_member_items = None;
        if report
            .semantic_program
            .typed_bindings
            .iter()
            .any(|binding| {
                receiver_matches_binding_name(&receiver, &binding.name)
                    && (binding.semantic_type.quantity_kind.starts_with("Table[")
                        || binding
                            .semantic_type
                            .quantity_kind
                            .starts_with("TableTransform["))
            })
        {
            let mut seen = BTreeMap::new();
            let mut items = Vec::new();
            for (field, detail) in TABLE_FIELD_COMPLETIONS {
                if prefix.is_empty() || field.starts_with(&prefix) {
                    push_completion(&mut items, &mut seen, field, "property", detail);
                }
            }
            if !prefix.is_empty() && !items.is_empty() {
                return items;
            }
            generic_table_member_items = Some(items);
        }
        if let Some(schema_name) = table_row_schema_name(report, &receiver) {
            if let Some(schema) = report
                .semantic_program
                .schemas
                .iter()
                .find(|schema| schema.name == schema_name)
            {
                let mut items = generic_table_member_items.take().unwrap_or_default();
                let mut seen = items
                    .iter()
                    .enumerate()
                    .map(|(index, completion)| (completion.label.clone(), index))
                    .collect::<BTreeMap<_, _>>();
                for column in &schema.columns {
                    if prefix.is_empty() || column.name.starts_with(&prefix) {
                        push_completion(
                            &mut items,
                            &mut seen,
                            &column.name,
                            "property",
                            &format!(
                                "{} [{}] from {}: {}",
                                column.type_name,
                                column.unit.as_deref().unwrap_or("schema-defined"),
                                receiver,
                                schema.name
                            ),
                        );
                    }
                }
                return items;
            }
        }
        if let Some(schema_name) = report
            .semantic_program
            .csv_promotions
            .iter()
            .find(|promotion| receiver_matches_binding_name(&receiver, &promotion.binding))
            .map(|promotion| promotion.schema_name.as_str())
        {
            if let Some(schema) = report
                .semantic_program
                .schemas
                .iter()
                .find(|schema| schema.name == schema_name)
            {
                let mut items = generic_table_member_items.take().unwrap_or_default();
                let mut seen = items
                    .iter()
                    .enumerate()
                    .map(|(index, completion)| (completion.label.clone(), index))
                    .collect::<BTreeMap<_, _>>();
                for column in &schema.columns {
                    if prefix.is_empty() || column.name.starts_with(&prefix) {
                        push_completion(
                            &mut items,
                            &mut seen,
                            &column.name,
                            "property",
                            &format!(
                                "{} [{}] from {}: {}",
                                column.type_name,
                                column.unit.as_deref().unwrap_or("schema-defined"),
                                receiver,
                                schema.name
                            ),
                        );
                    }
                }
                return items;
            }
        }
        if let Some(items) = generic_table_member_items {
            return items;
        }
        if let Some(object) = report
            .semantic_program
            .class_objects
            .iter()
            .find(|object| receiver_matches_binding_name(&receiver, &object.name))
        {
            let mut seen = BTreeMap::new();
            let mut items = Vec::new();
            if let Some(class_info) = report
                .semantic_program
                .classes
                .iter()
                .find(|class_info| class_info.name == object.class_name)
            {
                for field in &class_info.fields {
                    if prefix.is_empty() || field.name.starts_with(&prefix) {
                        push_completion(
                            &mut items,
                            &mut seen,
                            &field.name,
                            "property",
                            &class_field_completion_detail(field, &object.class_name),
                        );
                    }
                }
                for method in &class_info.methods {
                    if prefix.is_empty() || method.name.starts_with(&prefix) {
                        push_completion(
                            &mut items,
                            &mut seen,
                            &format!("{}()", method.name),
                            "method",
                            &format!(
                                "{} [{}] from {}",
                                method.return_type,
                                display_unit_label(&method.return_display_unit),
                                object.class_name
                            ),
                        );
                    }
                }
            }
            if !items.is_empty() {
                return items;
            }
        }
    }

    if let Some(context) = function_argument_completion_context(source, line, character) {
        if let Some(labels) = function_argument_option_labels(&context.function_name) {
            let mut seen = BTreeMap::new();
            let mut items = Vec::new();
            for label in labels {
                if context.assigned_options.contains(*label) {
                    continue;
                }
                if !context.prefix.is_empty() && !label.starts_with(&context.prefix) {
                    continue;
                }
                if let Some(detail) = function_argument_option_completion_detail(label) {
                    push_completion(&mut items, &mut seen, label, "property", detail);
                }
            }
            if !items.is_empty() {
                return items;
            }
        }
    }

    completion_items(report)
}

fn sample_method_completion_prefix(source: &str, line: usize, character: usize) -> Option<String> {
    let line_text = source.lines().nth(line)?;
    let cursor = utf16_offset_to_byte(line_text, character)?;
    let before_cursor = &line_text[..cursor];
    let mut in_string = false;
    let mut escaped = false;
    let mut chars = before_cursor.char_indices().peekable();
    while let Some((_, character)) = chars.next() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        if character == '"' {
            in_string = true;
        } else if character == '#'
            || (character == '/' && chars.peek().is_some_and(|(_, next)| *next == '/'))
        {
            return None;
        }
    }
    if in_string {
        return None;
    }

    let sample_start = before_cursor.rfind("sample")?;
    if sample_start > 0 && is_ident_byte(before_cursor.as_bytes()[sample_start - 1]) {
        return None;
    }
    let method_text = &before_cursor[sample_start + "sample".len()..];
    if !method_text.chars().next().is_some_and(char::is_whitespace) {
        return None;
    }
    let prefix = method_text.trim_start();
    if prefix
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
    {
        Some(prefix.to_ascii_lowercase())
    } else {
        None
    }
}

struct WithBlockCompletionContext {
    owner_text: String,
    assigned_options: BTreeSet<String>,
}

fn with_block_completion_context(source: &str, line: usize) -> Option<WithBlockCompletionContext> {
    let lines = source.lines().collect::<Vec<_>>();
    if line >= lines.len() {
        return None;
    }
    for start in 0..=line {
        if !is_with_block_start(lines[start]) {
            continue;
        }
        let Some(end) = source_block_end(&lines, start) else {
            continue;
        };
        if line <= start || line >= end {
            continue;
        }
        let owner_line = previous_non_empty_line(&lines, start)?;
        return Some(WithBlockCompletionContext {
            owner_text: lines[owner_line].trim().to_owned(),
            assigned_options: assigned_with_options(&lines, start, end),
        });
    }
    None
}

fn with_block_option_labels(owner_text: &str) -> Option<&'static [&'static str]> {
    let owner = owner_text.trim();
    if is_http_request_owner_text(owner) {
        return Some(&[
            "query",
            "headers",
            "body",
            "offline_response",
            "expected_sha256",
            "retry",
            "timeout",
            "body_size_limit",
            "cache",
            "cache_key",
            "cache_dir",
            "cache_ttl",
            "status_code",
        ]);
    }
    if owner.starts_with("download ") {
        return Some(&[
            "offline_response",
            "expected_sha256",
            "retry",
            "timeout",
            "response_body_limit",
            "cache",
            "cache_key",
            "cache_dir",
            "cache_ttl",
        ]);
    }
    if owner.contains("run command") {
        return Some(&[
            "args",
            "cwd",
            "env",
            "timeout",
            "retry",
            "expected_outputs",
            "allow_failure",
            "tool_version",
            "cache",
            "cache_key",
            "cache_dir",
            "cache_ttl",
        ]);
    }
    if owner.starts_with("delete ") {
        return Some(&["confirm", "recursive"]);
    }
    if owner.starts_with("move ") {
        return Some(&["confirm", "overwrite"]);
    }
    if owner.starts_with("write ") && owner.contains(" to ") && owner.contains(".table(") {
        return Some(&["mode", "key", "transaction", "overwrite"]);
    }
    if owner.starts_with("copy ") || owner.starts_with("write ") || owner.starts_with("export ") {
        return Some(&["overwrite", "mode"]);
    }
    if owner.starts_with("plot ") {
        return Some(&["unit y", "unit x", "title", "confidence_band"]);
    }
    if owner.contains("require_one ") || owner.starts_with("require_one(") {
        return Some(&["on_none", "on_many"]);
    }
    if owner.contains("TimeSeries[") {
        return Some(&["sensor_std"]);
    }
    if owner.starts_with("simulate ") {
        return Some(&[
            "timestep",
            "duration",
            "solver",
            "tolerance",
            "inputs",
            "initial",
        ]);
    }
    if owner.starts_with("solve ") || owner.contains("solve component_graph") {
        return Some(&[
            "solver",
            "timestep",
            "duration",
            "initial",
            "initial_derivative",
            "initial_algebraic",
            "algebraic_initialization",
            "inputs",
            "jacobian",
            "mass_matrix",
            "tolerance",
            "max_iter",
            "finite_difference_step",
            "damping",
            "line_search_steps",
            "relaxation",
            "residual_scale",
            "residual_scales",
            "consistency_tolerance",
            "variable_scale",
            "variable_scales",
        ]);
    }
    if owner.contains("render template") {
        return Some(&[
            "values",
            "output",
            "missing",
            "overwrite",
            "artifact_kind",
            "cache",
            "cache_key",
            "cache_dir",
        ]);
    }
    if owner.contains("apply run_case") || owner.contains("apply(run_case") {
        return Some(&[
            "results",
            "result",
            "manifest",
            "on_error",
            "resume",
            "overwrite",
            "scheduler",
            "workers",
        ]);
    }
    if owner.contains("apply ") || owner.contains("apply(") {
        return Some(&[
            "template",
            "values",
            "output",
            "missing",
            "overwrite",
            "artifact_kind",
        ]);
    }
    if owner.contains("materialize ") {
        return Some(&[
            "step",
            "output_root",
            "resume",
            "case_id",
            "cache",
            "cache_key",
        ]);
    }
    if owner.contains("check coverage") || owner.contains("coverage ") {
        return Some(&[
            "expected_step",
            "year",
            "start",
            "end",
            "max_gap",
            "missing",
        ]);
    }
    if owner.contains("train_test_split") {
        return Some(&["target", "features", "test", "seed", "cache", "cache_key"]);
    }
    if owner.contains("train regression")
        || owner.contains("regression(")
        || owner.contains("train_regression")
        || owner.contains("mlp(")
        || owner.contains("ann(")
    {
        return Some(&[
            "algorithm",
            "features",
            "target",
            "test",
            "hidden",
            "epochs",
            "cache",
            "cache_key",
        ]);
    }
    if owner.contains("evaluate(") || owner.contains("leakage_lint(") {
        return Some(&["split", "cache", "cache_key"]);
    }
    if owner.contains("predict ") || owner.contains("predict(") {
        return Some(&["output", "cache", "cache_key"]);
    }
    if owner.contains("sample ") || owner.contains("lhs(") || owner.contains("uniform(") {
        return Some(&["count", "seed", "start", "end", "method"]);
    }
    None
}

fn is_http_request_owner_text(owner: &str) -> bool {
    let Some(index) = owner.find("http ") else {
        return false;
    };
    let rest = owner[index + "http ".len()..].trim_start();
    let Some(method) = rest.split_whitespace().next() else {
        return false;
    };
    matches!(
        method,
        "get" | "post" | "put" | "patch" | "head" | "request" | "fetch"
    )
}

pub fn workflow_option_label_exists(label: &str) -> bool {
    WORKFLOW_OPTION_COMPLETIONS
        .iter()
        .any(|(candidate, _detail)| *candidate == label)
}

fn workflow_option_completion_detail(label: &str) -> Option<&'static str> {
    WORKFLOW_OPTION_COMPLETIONS
        .iter()
        .find(|(candidate, _detail)| *candidate == label)
        .map(|(_candidate, detail)| *detail)
}

fn contextual_workflow_option_completion_detail(label: &str) -> Option<&'static str> {
    workflow_option_completion_detail(label)
}

struct FunctionArgumentCompletionContext {
    function_name: String,
    prefix: String,
    assigned_options: BTreeSet<String>,
}

fn function_argument_completion_context(
    source: &str,
    line: usize,
    character: usize,
) -> Option<FunctionArgumentCompletionContext> {
    let before_cursor = source_prefix_at_position(source, line, character)?;
    let open_paren = last_unmatched_open_paren(&before_cursor)?;
    let function_name = function_name_before_open_paren(&before_cursor, open_paren)?;
    let arguments = &before_cursor[open_paren + 1..];
    if current_argument_has_assignment(arguments) {
        return None;
    }
    Some(FunctionArgumentCompletionContext {
        function_name,
        prefix: current_argument_prefix(arguments),
        assigned_options: assigned_function_argument_options(arguments),
    })
}

fn source_prefix_at_position(source: &str, line: usize, character: usize) -> Option<String> {
    let mut prefix = String::new();
    for (line_index, raw_line_text) in source.split('\n').enumerate() {
        let line_text = raw_line_text.strip_suffix('\r').unwrap_or(raw_line_text);
        if line_index < line {
            prefix.push_str(line_text);
            prefix.push('\n');
            continue;
        }
        if line_index == line {
            let byte_offset = utf16_offset_to_byte(line_text, character)?;
            prefix.push_str(&line_text[..byte_offset]);
            return Some(prefix);
        }
        break;
    }
    None
}

fn function_argument_option_labels(function_name: &str) -> Option<&'static [&'static str]> {
    match function_name {
        "train_test_split" => Some(&["target", "features", "test", "seed"]),
        "regression" | "regression_table" | "train_regression" => {
            Some(&["target", "features", "algorithm", "test", "seed"])
        }
        "mlp" | "ann" => Some(&[
            "target",
            "features",
            "algorithm",
            "hidden",
            "epochs",
            "seed",
        ]),
        "evaluate" | "metrics" | "leakage_lint" => Some(&["split"]),
        "measured" => Some(&["std", "relative_error", "samples"]),
        "interval" | "uniform" => Some(&["lower", "upper", "samples"]),
        "normal" => Some(&["mean", "std", "samples"]),
        "distribution" => Some(&["kind", "mean", "std", "lower", "upper", "samples"]),
        "propagate" => Some(&["method", "scale", "offset", "samples"]),
        "ensemble" => Some(&["method", "samples"]),
        _ => None,
    }
}

fn function_argument_option_completion_detail(label: &str) -> Option<&'static str> {
    contextual_workflow_option_completion_detail(label).or(match label {
        "mean" => Some("uncertainty mean option"),
        "std" => Some("uncertainty standard deviation option"),
        _ => None,
    })
}

fn last_unmatched_open_paren(value: &str) -> Option<usize> {
    let mut stack = Vec::new();
    let mut in_string = false;
    let mut escaped = false;
    let mut in_line_comment = false;
    for (index, character) in value.char_indices() {
        if in_line_comment {
            if character == '\n' {
                in_line_comment = false;
            }
            continue;
        }
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        match character {
            '"' => in_string = true,
            '#' => in_line_comment = true,
            '/' if value[index..].starts_with("//") => in_line_comment = true,
            '(' => stack.push(index),
            ')' => {
                stack.pop();
            }
            _ => {}
        }
    }
    stack.last().copied()
}

fn function_name_before_open_paren(value: &str, open_paren: usize) -> Option<String> {
    let bytes = value.as_bytes();
    let mut end = open_paren.min(bytes.len());
    while end > 0 && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && is_ident_byte(bytes[start - 1]) {
        start -= 1;
    }
    (start < end && is_ident_start(bytes[start])).then(|| value[start..end].to_ascii_lowercase())
}

fn current_argument_has_assignment(arguments: &str) -> bool {
    top_level_current_argument(arguments).contains('=')
}

fn current_argument_prefix(arguments: &str) -> String {
    let current = top_level_current_argument(arguments).trim_end();
    let bytes = current.as_bytes();
    let mut start = bytes.len();
    while start > 0 && is_ident_byte(bytes[start - 1]) {
        start -= 1;
    }
    current[start..].to_owned()
}

fn top_level_current_argument(arguments: &str) -> &str {
    let mut segment_start = 0usize;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for (index, character) in arguments.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        match character {
            '"' => in_string = true,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => segment_start = index + character.len_utf8(),
            _ => {}
        }
    }
    &arguments[segment_start..]
}

fn assigned_function_argument_options(arguments: &str) -> BTreeSet<String> {
    let mut options = BTreeSet::new();
    let bytes = arguments.as_bytes();
    let mut index = 0usize;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    while index < bytes.len() {
        let character = arguments[index..].chars().next().unwrap_or_default();
        let width = character.len_utf8();
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            index += width;
            continue;
        }
        match character {
            '"' => {
                in_string = true;
                index += width;
            }
            '(' | '[' | '{' => {
                depth += 1;
                index += width;
            }
            ')' | ']' | '}' => {
                depth = depth.saturating_sub(1);
                index += width;
            }
            _ if depth == 0 && is_ident_start(bytes[index]) => {
                let start = index;
                index += 1;
                while index < bytes.len() && is_ident_byte(bytes[index]) {
                    index += 1;
                }
                let end = index;
                let after_key = skip_ascii_whitespace(bytes, index, bytes.len());
                if after_key < bytes.len() && bytes[after_key] == b'=' {
                    options.insert(arguments[start..end].to_owned());
                }
            }
            _ => {
                index += width;
            }
        }
    }
    options
}

fn is_with_block_start(line: &str) -> bool {
    line.trim() == "with {"
}

fn previous_non_empty_line(lines: &[&str], before: usize) -> Option<usize> {
    (0..before)
        .rev()
        .find(|line| !lines[*line].trim().is_empty())
}

fn source_block_end(lines: &[&str], start: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (line_number, line) in lines.iter().enumerate().skip(start) {
        for character in strip_source_comment(line).chars() {
            match character {
                '{' => depth += 1,
                '}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some(line_number);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

fn assigned_with_options(lines: &[&str], start: usize, end: usize) -> BTreeSet<String> {
    let mut options = BTreeSet::new();
    for line in lines.iter().take(end).skip(start + 1) {
        let Some((key, _value)) = strip_source_comment(line).trim().split_once('=') else {
            continue;
        };
        let key = key.trim();
        if is_with_option_assignment_key(key) {
            options.insert(key.to_owned());
        }
    }
    options
}

fn is_with_option_assignment_key(key: &str) -> bool {
    if key
        .chars()
        .all(|character| character == '_' || character.is_ascii_alphanumeric())
    {
        return true;
    }
    key.strip_prefix("unit ").is_some_and(|axis| {
        !axis.is_empty()
            && axis
                .chars()
                .all(|character| character == '_' || character.is_ascii_alphanumeric())
    })
}

fn strip_source_comment(line: &str) -> &str {
    comment_start(line)
        .map(|comment_start| &line[..comment_start])
        .unwrap_or(line)
}

pub fn severity_to_lsp(severity: &Severity) -> u8 {
    match severity {
        Severity::Error => 1,
        Severity::Warning => 2,
        Severity::Info => 3,
    }
}

fn push_completion(
    items: &mut Vec<LspCompletion>,
    seen: &mut BTreeMap<String, usize>,
    label: &str,
    kind: &str,
    detail: &str,
) {
    let completion = LspCompletion {
        label: label.to_owned(),
        kind: kind.to_owned(),
        detail: detail.to_owned(),
        insert: completion_insert_for_label(label).map(str::to_owned),
        insert_snippet: completion_insert_snippet_for_label(label),
    };
    if let Some(index) = seen.get(label).copied() {
        if should_replace_completion(label, &items[index].kind, kind) {
            items[index] = completion;
        }
    } else {
        seen.insert(label.to_owned(), items.len());
        items.push(completion);
    }
}

fn should_replace_completion(label: &str, existing_kind: &str, candidate_kind: &str) -> bool {
    matches!(label, "output" | "inputs")
        && existing_kind == "keyword"
        && candidate_kind == "property"
}

fn is_starter_snippet_label(label: &str) -> bool {
    matches!(
        label,
        "top workflow"
            | "args block"
            | "schema csv"
            | "test block"
            | "expect table"
            | "promote csv"
            | "plot line"
            | "log info"
    )
}

fn completion_insert_for_label(label: &str) -> Option<&'static str> {
    let label = call_completion_snippet_label(label);
    match label {
        "file(...)" => Some("file(\"data/input.csv\")"),
        "dir(...)" => Some("dir(\"build/result\")"),
        "join(...)" => Some("join(args.output, \"summary.csv\")"),
        "parent(...)" => Some("parent(args.input)"),
        "stem(...)" => Some("stem(args.input)"),
        "extension(...)" => Some("extension(args.input)"),
        "exists path" => Some("exists args.input"),
        "top workflow" => Some("args {\n    input: CsvFile = file(\"data/sensor.csv\")\n}"),
        "args block" => Some("args {\n    input: CsvFile = file(\"data/sensor.csv\")\n}"),
        "schema csv" => Some("schema Sensor {\n    time: DateTime [iso8601]\n}"),
        "test block" => Some("test \"summary values\" {\n    assert mean_Q > 0 kW\n}"),
        "expect table" => Some(
            "expect table {\n    time is continuous with { step = 1 h }\n    value between 0 kW and 10 kW\n}",
        ),
        "promote csv" => Some("promote csv file(\"data/sensor.csv\") as SensorData"),
        "plot line" => {
            Some("report {\n    plot Q over Time\n    with {\n        unit y = kW\n        title = \"Series over time\"\n    }\n}")
        },
        "log info" => Some("log info \"message\""),
        "http get" => Some("http get args.api_url"),
        "http post" => Some("http post args.api_url"),
        "read text" => Some("read text args.input"),
        "read json" => Some("read json args.config"),
        "read toml" => Some("read toml args.config"),
        "write text" => Some("write text \"outputs/log.txt\", text"),
        "write json" => Some("write json \"outputs/summary.json\", summary"),
        "write standard_text" => Some("write standard_text table"),
        "export summary to csv" => Some("export summary to csv join(args.output, \"summary.csv\")"),
        "open sqlite" => Some("open sqlite args.database_target"),
        "write sqlite" => Some("open sqlite args.database_target"),
        "copy file" => Some("copy file(\"data/template.txt\") to \"outputs/template.txt\""),
        "move file" => Some("move \"outputs/tmp.txt\" to \"outputs/archive/tmp.txt\""),
        "delete file" => Some("delete \"outputs/tmp.txt\""),
        "mkdir dir" => Some("mkdir \"outputs/archive\""),
        "run command" => Some("run command \"tool\""),
        "promote json config" => Some("promote json file(\"workflow.json\") as WorkflowConfig"),
        "promote toml config" => Some("promote toml file(\"workflow.toml\") as WorkflowConfig"),
        "check coverage" => Some("check coverage weather.time"),
        "fill missing" => Some("filled = fill missing weather.value"),
        "materialize cases" => Some("materialize cases designs"),
        "apply cases" => Some("apply case_input_template over cases"),
        "apply run_case" => Some("apply run_case over case_inputs"),
        "collect results" => Some("collect results case_runs"),
        "predict model using" => Some("predict model using designs"),
        _ => None,
    }
}

fn completion_insert_snippet_for_label(label: &str) -> Option<String> {
    let label = call_completion_snippet_label(label);
    if let Some(base) = label.strip_suffix("[T]") {
        return Some(format!("{base}[${{1:T}}]"));
    }
    if label == "LinearOperator[From -> To]" {
        return Some("LinearOperator[${1:From} -> ${2:To}]".to_owned());
    }
    match label {
        "file(...)" => Some("file(\"${1:data/input.csv}\")".to_owned()),
        "dir(...)" => Some("dir(\"${1:build/result}\")".to_owned()),
        "join(...)" => Some("join(${1:args.output}, \"${2:summary.csv}\")".to_owned()),
        "parent(...)" => Some("parent(${1:args.input})".to_owned()),
        "stem(...)" => Some("stem(${1:args.input})".to_owned()),
        "extension(...)" => Some("extension(${1:args.input})".to_owned()),
        "exists path" => Some("exists ${1:args.input}".to_owned()),
        "top workflow" => Some(
            "args {\n    ${1:input}: CsvFile = file(\"${2:data/sensor.csv}\")\n}\n\n${3:Q}: HeatRate [kW] = ${4:1 kW}\nprint \"${5:case ready}\"\nlog info \"${6:Q = {Q: .2 kW}}\"\n\nreport {\n    show ${3:Q}\n}"
                .to_owned(),
        ),
        "args block" => Some(
            "args {\n    ${1:input}: CsvFile = file(\"${2:data/sensor.csv}\")\n}"
                .to_owned(),
        ),
        "schema csv" => Some(
            "schema ${1:Sensor} {\n    ${2:time}: DateTime [iso8601]\n    ${3:T_supply}: AbsoluteTemperature [degC]\n    ${4:heat}: HeatRate [kW]\n}"
                .to_owned(),
        ),
        "test block" => Some(
            "test \"${1:summary values}\" {\n    assert ${2:mean_Q} > ${3:0 kW}\n    assert ${4:E_coil} == ${5:1.26 kWh} within ${6:0.02 kWh}\n    golden \"${7:summary.csv}\" matches file(\"${8:golden/summary.csv}\")\n}"
                .to_owned(),
        ),
        "expect table" => Some(
            "expect ${1:table} {\n    ${2:time} is continuous with { step = ${3:1 h} }\n    ${4:value} between ${5:0 kW} and ${6:10 kW}\n}"
                .to_owned(),
        ),
        "promote csv" => Some(
            "promote csv file(\"${1:data/sensor.csv}\") as ${2:SensorData}".to_owned(),
        ),
        "plot line" => Some(
            "report {\n    plot ${1:series} over Time\n    with {\n        unit y = ${2:kW}\n        title = \"${3:Series over time}\"\n    }\n}"
                .to_owned(),
        ),
        "log info" => Some("log info \"${1:message}\"".to_owned()),
        "http get" => Some(
            "http get ${1:args.api_url}\nwith {\n    query = {\n        ${2:station} = ${3:args.station_id}\n    }\n    offline_response = file(\"${4:data/response.json}\")\n    expected_sha256 = \"${5:sha256}\"\n    retry = ${6:2}\n    timeout = ${7:30 s}\n    body_size_limit = ${8:2 MB}\n    cache = true\n    cache_key = [\"${9:http}\", ${10:args.year}]\n}"
                .to_owned(),
        ),
        "http post" => Some(
            "http post ${1:args.api_url}\nwith {\n    headers = {\n        content_type = \"application/json\"\n    }\n    body = ${2:request_body}\n    offline_response = file(\"${3:data/response.json}\")\n    expected_sha256 = \"${4:sha256}\"\n    timeout = ${5:30 s}\n    body_size_limit = ${6:2 MB}\n    cache = true\n    cache_key = [\"${7:post}\", ${8:args.case_id}]\n}"
                .to_owned(),
        ),
        "read text" => Some("read text ${1:args.input}".to_owned()),
        "read json" => Some("read json ${1:args.config}".to_owned()),
        "read toml" => Some("read toml ${1:args.config}".to_owned()),
        "write text" => Some("write text \"${1:outputs/log.txt}\", ${2:text}".to_owned()),
        "write json" => Some("write json \"${1:outputs/summary.json}\", ${2:summary}".to_owned()),
        "write standard_text" => Some(
            "write standard_text ${1:table}\nwith {\n    output = join(${2:args.output}, \"${3:standard_weather_file.txt}\")\n    overwrite = true\n}"
                .to_owned(),
        ),
        "export summary to csv" => Some(
            "export summary to csv join(${1:args.output}, \"${2:summary.csv}\") {\n    ${3:metric} = ${4:value}\n}"
                .to_owned(),
        ),
        "open sqlite" => Some("open sqlite ${1:args.database_target}".to_owned()),
        "write sqlite" => Some(
            "${1:db} = open sqlite ${2:args.database_target}\nwrite ${3:predictions} to ${1:db}.table(\"${4:predictions}\")\nwith {\n    mode = ${5:replace}\n    transaction = commit\n}"
                .to_owned(),
        ),
        "copy file" => Some(
            "copy file(\"${1:data/template.txt}\") to \"${2:outputs/template.txt}\"".to_owned(),
        ),
        "move file" => {
            Some("move \"${1:outputs/tmp.txt}\" to \"${2:outputs/archive/tmp.txt}\"".to_owned())
        }
        "delete file" => Some("delete \"${1:outputs/tmp.txt}\"".to_owned()),
        "mkdir dir" => Some("mkdir \"${1:outputs/archive}\"".to_owned()),
        "run command" => Some("run command \"${1:tool}\"".to_owned()),
        "promote json config" => {
            Some("promote json file(\"${1:workflow.json}\") as ${2:WorkflowConfig}".to_owned())
        }
        "promote toml config" => {
            Some("promote toml file(\"${1:workflow.toml}\") as ${2:WorkflowConfig}".to_owned())
        }
        "check coverage" => Some(
            "check coverage ${1:weather}.${2:time}\nwith {\n    expected_step = ${3:1 h}\n}"
                .to_owned(),
        ),
        "fill missing" => Some(
            "${1:filled} = fill missing ${2:weather}.${3:value}\nwith {\n    method = interpolate\n    expected_step = ${4:1 h}\n    max_gap = ${5:3 h}\n}"
                .to_owned(),
        ),
        "materialize cases" => Some("materialize cases ${1:designs}".to_owned()),
        "apply cases" => Some(
            "apply ${1:case_input_template} over ${2:cases}\nwith {\n    template = file(\"${3:model/native_case_template.txt}\")\n    output = \"{case_dir}/${4:input.txt}\"\n    missing = error\n    overwrite = true\n}"
                .to_owned(),
        ),
        "apply run_case" => Some(
            "apply run_case over ${1:case_inputs}\nwith {\n    results = {\n        ${2:annual_energy} = ${3:load * 1 kWh}\n    }\n    result = \"{case_dir}/result.json\"\n    manifest = \"{case_dir}/case_run_manifest.json\"\n    on_error = fail\n    resume = true\n    overwrite = true\n    scheduler = parallel\n    workers = ${4:4}\n}"
                .to_owned(),
        ),
        "collect results" => Some("collect results ${1:case_runs}".to_owned()),
        "train regression" => Some(
            "train regression ${1:training_results}\nwith {\n    target = ${2:annual_electricity}\n    features = [${3:cooling_cop}]\n    test = ${4:0.25}\n    seed = ${5:7}\n}"
                .to_owned(),
        ),
        "predict model using" => Some("predict ${1:model} using ${2:designs}".to_owned()),
        "sample grid" => Some(
            "sample grid\nwith {\n    count = ${1:9}\n    ${2:parameter} = uniform(${3:0.0}, ${4:1.0})\n}"
                .to_owned(),
        ),
        "sample random" => Some(
            "sample random\nwith {\n    count = ${1:8}\n    seed = ${2:42}\n    ${3:parameter} = uniform(${4:0.0}, ${5:1.0})\n}"
                .to_owned(),
        ),
        "sample lhs" => Some(
            "sample lhs\nwith {\n    count = ${1:8}\n    seed = ${2:42}\n    ${3:parameter} = uniform(${4:0.0}, ${5:1.0})\n}"
                .to_owned(),
        ),
        _ => None,
    }
}

fn call_completion_snippet_label(label: &str) -> &str {
    match label {
        "file" => "file(...)",
        "dir" => "dir(...)",
        "join" => "join(...)",
        "parent" => "parent(...)",
        "stem" => "stem(...)",
        "extension" => "extension(...)",
        "exists" => "exists path",
        _ => label,
    }
}

fn domain_signature(name: &str, parameters: &[DomainTypeParameterInfo]) -> String {
    if parameters.is_empty() {
        name.to_owned()
    } else {
        format!(
            "{name}[{}]",
            parameters
                .iter()
                .map(|parameter| parameter.display.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

fn string_list(values: &[String]) -> String {
    if values.is_empty() {
        "-".to_owned()
    } else {
        values.join(", ")
    }
}

fn port_metadata_detail(
    port: &eng_compiler::PortInfo,
    domains: &[eng_compiler::DomainInfo],
) -> String {
    let mut labels = vec![
        format!("type {}", port.domain),
        format!("domain {}", port.domain_name),
    ];
    if let Some(domain) = domains
        .iter()
        .find(|domain| domain.name == port.domain_name)
    {
        let mut saw_medium = false;
        for (parameter, argument) in domain.type_parameters.iter().zip(&port.type_arguments) {
            let label = parameter.kind.to_ascii_lowercase();
            if label == "medium" {
                saw_medium = true;
            }
            labels.push(format!("{label} {argument}"));
        }
        if !saw_medium {
            labels.push("medium -".to_owned());
        }
    } else if port.type_arguments.is_empty() {
        labels.push("medium -".to_owned());
    } else {
        labels.push(format!("arguments {}", string_list(&port.type_arguments)));
    }
    labels.join("; ")
}

fn lsp_severity(severity: &str) -> u8 {
    match severity {
        "error" => 1,
        "warning" => 2,
        _ => 3,
    }
}

fn completion_kind(kind: &str) -> u8 {
    match kind {
        "keyword" => 14,
        "variable" => 6,
        "property" => 10,
        "class" => 7,
        "function" => 3,
        "method" => 2,
        "stdlib" => 9,
        "snippet" => 15,
        "unit" => 11,
        "value" => 12,
        _ => 1,
    }
}

#[derive(Debug)]
struct ObjectFieldCompletionContext {
    class_name: String,
    prefix: String,
    assigned_fields: BTreeSet<String>,
}

fn object_field_completion_context(
    report: &CheckReport,
    source: &str,
    line: usize,
    character: usize,
) -> Option<ObjectFieldCompletionContext> {
    let lines = source.lines().collect::<Vec<_>>();
    let current_line = lines.get(line)?;
    let before_cursor = current_line.chars().take(character).collect::<String>();
    let prefix = object_field_prefix(&before_cursor)?;
    let mut stack = Vec::<ObjectContext>::new();

    for (index, full_line) in lines.iter().enumerate().take(line + 1) {
        let line_text = if index == line {
            before_cursor.as_str()
        } else {
            full_line
        };
        let trimmed = line_text.trim();
        if trimmed.starts_with('}') {
            stack.pop();
            continue;
        }
        if let Some(class_name) = object_context_class_name(report, trimmed) {
            stack.push(ObjectContext {
                class_name,
                start_line: index,
            });
            continue;
        }
        if trimmed.contains('}') {
            stack.pop();
        }
    }

    let context = stack.last()?;
    Some(ObjectFieldCompletionContext {
        class_name: context.class_name.clone(),
        prefix,
        assigned_fields: assigned_object_fields(&lines, context.start_line, line),
    })
}

#[derive(Debug)]
struct ObjectContext {
    class_name: String,
    start_line: usize,
}

fn object_context_class_name(report: &CheckReport, trimmed_line: &str) -> Option<String> {
    if !trimmed_line.ends_with('{') {
        return None;
    }
    let (left, right) = trimmed_line.split_once('=')?;
    if !is_identifier(left.trim()) {
        return None;
    }
    let body = right.trim_end_matches('{').trim();
    let parts = body.split_whitespace().collect::<Vec<_>>();
    match parts.as_slice() {
        [class_name] if class_exists(report, class_name) => Some((*class_name).to_owned()),
        [source_object, "with"] => report
            .semantic_program
            .class_objects
            .iter()
            .find(|object| object.name == *source_object)
            .map(|object| object.class_name.clone()),
        _ => None,
    }
}

fn object_field_prefix(before_cursor: &str) -> Option<String> {
    let content = before_cursor.trim_end().trim_start();
    if content.contains('=')
        || content.contains('.')
        || content.contains('{')
        || content.contains('}')
        || content.split_whitespace().count() > 1
    {
        return None;
    }
    if !content.is_empty() && !is_identifier(content) {
        return None;
    }
    Some(content.to_owned())
}

fn assigned_object_fields(
    lines: &[&str],
    start_line: usize,
    current_line: usize,
) -> BTreeSet<String> {
    let mut assigned = BTreeSet::new();
    for line in lines
        .iter()
        .enumerate()
        .skip(start_line + 1)
        .take(current_line.saturating_sub(start_line))
        .map(|(_, line)| *line)
    {
        let Some((name, _)) = line.trim().split_once('=') else {
            continue;
        };
        let name = name.trim();
        if is_identifier(name) {
            assigned.insert(name.to_owned());
        }
    }
    assigned
}

fn class_exists(report: &CheckReport, class_name: &str) -> bool {
    report
        .semantic_program
        .classes
        .iter()
        .any(|class_info| class_info.name == class_name)
}

fn is_identifier(value: &str) -> bool {
    let mut bytes = value.as_bytes().iter();
    let Some(first) = bytes.next() else {
        return false;
    };
    if !(*first == b'_' || first.is_ascii_alphabetic()) {
        return false;
    }
    bytes.all(|byte| is_ident_byte(*byte))
}

fn class_field_requirement(field: &ClassFieldInfo) -> String {
    match (&field.default_value, field.required) {
        (_, true) => "required".to_owned(),
        (Some(default_value), false) => format!("default = {default_value}"),
        (None, false) => "optional".to_owned(),
    }
}

fn class_field_completion_detail(field: &ClassFieldInfo, class_name: &str) -> String {
    format!(
        "{} {} [{}] from {}",
        class_field_requirement(field),
        field.type_name,
        display_unit_label(&field.display_unit),
        class_name
    )
}

fn display_unit_label(unit: &str) -> &str {
    if unit.is_empty() {
        "-"
    } else {
        unit
    }
}

fn function_signature_detail(function: &FunctionInfo) -> String {
    let params = function
        .parameters
        .iter()
        .map(|parameter| {
            format!(
                "{}: {} [{}]",
                parameter.name,
                parameter.quantity_kind,
                display_unit_label(&parameter.display_unit)
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let mut detail = format!(
        "fn {}({}) -> {} [{}]",
        function.name,
        params,
        function.return_quantity_kind,
        display_unit_label(&function.return_display_unit)
    );
    if let Some(return_expression) = &function.return_expression {
        detail.push_str(&format!(" returns `{return_expression}`"));
    }
    if !function.locals.is_empty() {
        detail.push_str(&format!(
            "; locals {}",
            function
                .locals
                .iter()
                .map(|local| local.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    detail
}

fn member_completion_context(
    source: &str,
    line: usize,
    character: usize,
) -> Option<(String, String)> {
    let line_text = source.lines().nth(line)?;
    let before_cursor = line_text
        .chars()
        .take(character)
        .collect::<String>()
        .trim_end()
        .to_owned();
    let bytes = before_cursor.as_bytes();
    let prefix_end = bytes.len();
    let mut prefix_start = prefix_end;
    while prefix_start > 0 && is_ident_byte(bytes[prefix_start - 1]) {
        prefix_start -= 1;
    }
    if prefix_start == 0 || bytes[prefix_start - 1] != b'.' {
        return None;
    }
    let receiver_end = prefix_start - 1;
    let mut receiver_start = receiver_end;
    while receiver_start > 0
        && (is_ident_byte(bytes[receiver_start - 1]) || bytes[receiver_start - 1] == b'.')
    {
        receiver_start -= 1;
    }
    if receiver_start == receiver_end {
        return None;
    }
    let receiver = &before_cursor[receiver_start..receiver_end];
    if !is_simple_identifier_path(receiver) {
        return None;
    }
    Some((
        receiver.to_owned(),
        before_cursor[prefix_start..prefix_end].to_owned(),
    ))
}

fn receiver_matches_binding_name(receiver: &str, binding_name: &str) -> bool {
    receiver == binding_name
        || receiver
            .rsplit('.')
            .next()
            .is_some_and(|segment| segment != receiver && segment == binding_name)
}

fn is_ident_byte(byte: u8) -> bool {
    byte == b'_' || byte.is_ascii_alphanumeric()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn assert_semantic_token_modifier(
        snapshot: &LspSnapshot,
        source: &str,
        label: &str,
        modifier: &str,
    ) {
        assert!(
            snapshot.semantic_tokens.tokens.iter().any(|token| {
                source.lines().nth(token.line).is_some_and(|line| {
                    line.get(token.start..token.start + token.length) == Some(label)
                        && token.modifiers.iter().any(|item| item == modifier)
                })
            }),
            "semantic token `{label}` should include modifier `{modifier}`"
        );
    }

    fn assert_semantic_token_on_line(
        snapshot: &LspSnapshot,
        source: &str,
        line_match: &str,
        label: &str,
        token_type: &str,
        modifier: &str,
    ) {
        let line_number = source
            .lines()
            .position(|line| line.contains(line_match))
            .unwrap_or_else(|| panic!("source should contain line matching `{line_match}`"));
        assert!(
            snapshot.semantic_tokens.tokens.iter().any(|token| {
                token.line == line_number
                    && token.token_type == token_type
                    && token.modifiers.iter().any(|item| item == modifier)
                    && source.lines().nth(token.line).is_some_and(|line| {
                        line.get(token.start..token.start + token.length) == Some(label)
                    })
            }),
            "semantic token `{label}` on `{line_match}` should be {token_type} with modifier `{modifier}`"
        );
    }

    fn assert_no_semantic_token_overlaps(snapshot: &LspSnapshot, source_label: &str) {
        for (left_index, left) in snapshot.semantic_tokens.tokens.iter().enumerate() {
            for right in snapshot.semantic_tokens.tokens.iter().skip(left_index + 1) {
                if left.line != right.line {
                    continue;
                }
                assert!(
                    left.start + left.length <= right.start
                        || right.start + right.length <= left.start,
                    "semantic token ranges overlap in {source_label} on line {}: {left:?} and {right:?}",
                    left.line + 1
                );
            }
        }
    }

    fn repo_root_for_tests() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("eng_lsp crate should live under crates/eng_lsp")
            .to_path_buf()
    }

    fn eng_files_under(root: &Path) -> Vec<PathBuf> {
        fn visit(dir: &Path, files: &mut Vec<PathBuf>) {
            let mut entries = std::fs::read_dir(dir)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", dir.display()))
                .map(|entry| entry.expect("directory entry should be readable").path())
                .collect::<Vec<_>>();
            entries.sort();
            for path in entries {
                if path.is_dir() {
                    visit(&path, files);
                } else if path.extension().is_some_and(|extension| extension == "eng") {
                    files.push(path);
                }
            }
        }

        let mut files = Vec::new();
        visit(root, &mut files);
        files
    }

    fn flatten_document_symbols<'a>(
        symbols: &'a [LspDocumentSymbol],
        flattened: &mut Vec<&'a LspDocumentSymbol>,
    ) {
        for symbol in symbols {
            flattened.push(symbol);
            flatten_document_symbols(&symbol.children, flattened);
        }
    }

    fn document_symbol_selection_text<'a>(
        source: &'a str,
        symbol: &LspDocumentSymbol,
    ) -> Option<&'a str> {
        if symbol.selection_line != symbol.selection_end_line {
            return None;
        }
        let line = source.lines().nth(symbol.selection_line)?;
        let start = utf16_offset_to_byte(line, symbol.selection_character)?;
        let end = utf16_offset_to_byte(line, symbol.selection_end_character)?;
        (start < end).then(|| &line[start..end])
    }

    #[test]
    fn snapshot_exposes_inferred_type_hints_at_compiler_owned_name_ends() {
        let source = concat!(
            "length = 2 m\r\n",
            "explicit_length: Length [cm] = length\r\n",
            "class Zone {\r\n",
            "    name: String\r\n",
            "}\r\n",
            "office = Zone {\r\n",
            "    name = \"😀\"\r\n",
            "}\r\n",
            "label = office.name\r\n",
            "unresolved = missing_name\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("inferred_hints.eng"), source);

        assert_eq!(
            snapshot.inlay_hints,
            vec![
                LspInlayHint {
                    line: 0,
                    character: "length".encode_utf16().count(),
                    name: "length".to_owned(),
                    label: ": Length [m]".to_owned(),
                    tooltip: "`length` is inferred as `Length [m]`.".to_owned(),
                },
                LspInlayHint {
                    line: 8,
                    character: "label".encode_utf16().count(),
                    name: "label".to_owned(),
                    label: ": String".to_owned(),
                    tooltip: "`label` is inferred as `String`.".to_owned(),
                },
            ]
        );
        assert!(snapshot
            .inlay_hints
            .iter()
            .all(|hint| hint.line != 1 && hint.line != 9));
        let json = snapshot_json(&snapshot);
        assert_eq!(json["inlay_hints"][0]["kind"], 1);
        assert_eq!(
            json["inlay_hints"][0]["position"],
            json!({ "line": 0, "character": 6 })
        );
    }

    #[test]
    fn assembly_and_port_fixture_diagnostics_keep_compiler_owned_ranges() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }

        let is_target = |code: &str| {
            matches!(
                code,
                "W-ASSEMBLY-ALGEBRAIC-LOOP"
                    | "E-ASSEMBLY-UNDERDETERMINED"
                    | "E-ASSEMBLY-OVERDETERMINED"
                    | "W-CONNECT-UNCONNECTED-PORT"
                    | "E-PORT-DOMAIN-001"
                    | "E-PORT-DOMAIN-002"
            )
        };
        let mut observed = 0usize;
        let mut missing = Vec::new();
        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            let lines = source_lines(&source);
            for diagnostic in report
                .diagnostics
                .iter()
                .filter(|diagnostic| is_target(&diagnostic.code))
            {
                observed += 1;
                let line_index = line_index_from_one_based(&lines, diagnostic.line);
                let line = lines.get(line_index).copied().unwrap_or_default();
                if compiler_diagnostic_byte_range(line, diagnostic).is_none() {
                    missing.push(format!(
                        "{}:{} {}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        diagnostic.line,
                        diagnostic.code
                    ));
                }
            }
        }

        assert!(
            observed >= 130,
            "assembly/port diagnostic corpus unexpectedly shrank to {observed} item(s)"
        );
        assert!(
            missing.is_empty(),
            "assembly/port diagnostics missing valid compiler ranges: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn ml_fixture_diagnostics_keep_compiler_owned_ranges() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }

        let mut observed = 0usize;
        let mut missing = Vec::new();
        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            let lines = source_lines(&source);
            for diagnostic in report
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.code.starts_with("E-ML-"))
            {
                observed += 1;
                let line_index = line_index_from_one_based(&lines, diagnostic.line);
                let line = lines.get(line_index).copied().unwrap_or_default();
                if compiler_diagnostic_byte_range(line, diagnostic).is_none() {
                    missing.push(format!(
                        "{}:{} {}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        diagnostic.line,
                        diagnostic.code
                    ));
                }
            }
        }

        assert!(
            observed >= 15,
            "ML diagnostic corpus unexpectedly shrank to {observed} item(s)"
        );
        assert!(
            missing.is_empty(),
            "ML diagnostics missing valid compiler ranges: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn uncertainty_argument_fixture_diagnostics_keep_compiler_owned_ranges() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }

        let mut observed = 0usize;
        let mut missing = Vec::new();
        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            let lines = source_lines(&source);
            for diagnostic in report.diagnostics.iter().filter(|diagnostic| {
                diagnostic.code.starts_with("E-UNC-ARGS-")
                    || diagnostic.code.starts_with("E-UNC-SOURCE-")
            }) {
                observed += 1;
                let line_index = line_index_from_one_based(&lines, diagnostic.line);
                let line = lines.get(line_index).copied().unwrap_or_default();
                if compiler_diagnostic_byte_range(line, diagnostic).is_none() {
                    missing.push(format!(
                        "{}:{} {}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        diagnostic.line,
                        diagnostic.code
                    ));
                }
            }
        }

        assert!(
            observed >= 13,
            "uncertainty argument diagnostic corpus unexpectedly shrank to {observed} item(s)"
        );
        assert!(
            missing.is_empty(),
            "uncertainty argument diagnostics missing valid compiler ranges: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn validation_comparison_fixture_diagnostics_keep_compiler_owned_ranges() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }

        let is_target = |code: &str| {
            matches!(
                code,
                "E-UNC-DIRECT-COMPARE"
                    | "E-UNC-PERCENTILE-UNIT-MISMATCH"
                    | "E-UNC-PROBABILITY-EXPR-INVALID"
                    | "E-VALIDATE-UNIT-001"
            )
        };
        let mut observed = 0usize;
        let mut missing = Vec::new();
        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            let lines = source_lines(&source);
            for diagnostic in report
                .diagnostics
                .iter()
                .filter(|diagnostic| is_target(&diagnostic.code))
            {
                observed += 1;
                let line_index = line_index_from_one_based(&lines, diagnostic.line);
                let line = lines.get(line_index).copied().unwrap_or_default();
                if compiler_diagnostic_byte_range(line, diagnostic).is_none() {
                    missing.push(format!(
                        "{}:{} {}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        diagnostic.line,
                        diagnostic.code
                    ));
                }
            }
        }

        assert!(
            observed >= 4,
            "validation comparison diagnostic corpus unexpectedly shrank to {observed} item(s)"
        );
        assert!(
            missing.is_empty(),
            "validation comparison diagnostics missing valid compiler ranges: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn sampling_fixture_diagnostics_keep_compiler_owned_ranges() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }

        let mut observed = 0usize;
        let mut missing = Vec::new();
        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            let lines = source_lines(&source);
            for diagnostic in report
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.code.starts_with("E-SAMPLING-"))
            {
                observed += 1;
                let line_index = line_index_from_one_based(&lines, diagnostic.line);
                let line = lines.get(line_index).copied().unwrap_or_default();
                if compiler_diagnostic_byte_range(line, diagnostic).is_none() {
                    missing.push(format!(
                        "{}:{} {}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        diagnostic.line,
                        diagnostic.code
                    ));
                }
            }
        }

        assert!(
            observed >= 10,
            "sampling diagnostic corpus unexpectedly shrank to {observed} item(s)"
        );
        assert!(
            missing.is_empty(),
            "sampling diagnostics missing valid compiler ranges: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn simulation_and_solver_fixture_diagnostics_keep_compiler_owned_ranges() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }

        let mut observed = 0usize;
        let mut missing = Vec::new();
        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            let lines = source_lines(&source);
            for diagnostic in report.diagnostics.iter().filter(|diagnostic| {
                diagnostic.code.starts_with("E-SIM-") || diagnostic.code.starts_with("E-SOLVE-")
            }) {
                observed += 1;
                let line_index = line_index_from_one_based(&lines, diagnostic.line);
                let line = lines.get(line_index).copied().unwrap_or_default();
                if compiler_diagnostic_byte_range(line, diagnostic).is_none() {
                    missing.push(format!(
                        "{}:{} {}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        diagnostic.line,
                        diagnostic.code
                    ));
                }
            }
        }

        assert!(
            observed >= 15,
            "simulation/solver diagnostic corpus unexpectedly shrank to {observed} item(s)"
        );
        assert!(
            missing.is_empty(),
            "simulation/solver diagnostics missing valid compiler ranges: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn class_fixture_diagnostics_keep_compiler_owned_ranges() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }

        let mut observed = 0usize;
        let mut missing = Vec::new();
        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            let lines = source_lines(&source);
            for diagnostic in report
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.code.starts_with("E-CLASS-"))
            {
                observed += 1;
                let line_index = line_index_from_one_based(&lines, diagnostic.line);
                let line = lines.get(line_index).copied().unwrap_or_default();
                if compiler_diagnostic_byte_range(line, diagnostic).is_none() {
                    missing.push(format!(
                        "{}:{} {}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        diagnostic.line,
                        diagnostic.code
                    ));
                }
            }
        }

        assert!(
            observed >= 8,
            "class diagnostic corpus unexpectedly shrank to {observed} item(s)"
        );
        assert!(
            missing.is_empty(),
            "class diagnostics missing valid compiler ranges: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn component_domain_fixture_diagnostics_keep_compiler_owned_ranges() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }

        let is_target = |code: &str| {
            code.starts_with("E-DOMAIN-")
                || code.starts_with("E-CONNECT-")
                || code.starts_with("E-COMPONENT-")
                || code.starts_with("E-ASSEMBLY-BOUNDARY-")
                || code.starts_with("E-DELAY-")
                || code.starts_with("E-PREDICTOR-")
                || code.starts_with("E-EXTERNAL-BEHAVIOR-")
                || code.starts_with("E-EQ-")
        };
        let mut observed = 0usize;
        let mut missing = Vec::new();
        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            let lines = source_lines(&source);
            for diagnostic in report
                .diagnostics
                .iter()
                .filter(|diagnostic| is_target(&diagnostic.code))
            {
                observed += 1;
                let line_index = line_index_from_one_based(&lines, diagnostic.line);
                let line = lines.get(line_index).copied().unwrap_or_default();
                if compiler_diagnostic_byte_range(line, diagnostic).is_none() {
                    missing.push(format!(
                        "{}:{} {}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        diagnostic.line,
                        diagnostic.code
                    ));
                }
            }
        }

        assert!(
            observed >= 25,
            "component/domain diagnostic corpus unexpectedly shrank to {observed} item(s)"
        );
        assert!(
            missing.is_empty(),
            "component/domain diagnostics missing valid compiler ranges: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn promotion_fixture_diagnostics_keep_compiler_owned_ranges() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }

        let is_target = |code: &str| {
            matches!(
                code,
                "E-SCHEMA-PROMOTE-001"
                    | "E-SCHEMA-CSV-001"
                    | "E-SCHEMA-CSV-002"
                    | "E-SCHEMA-JSON-001"
                    | "E-SCHEMA-JSON-002"
                    | "E-CONFIG-SOURCE-001"
            )
        };
        let mut observed = 0usize;
        let mut missing = Vec::new();
        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            let lines = source_lines(&source);
            for diagnostic in report
                .diagnostics
                .iter()
                .filter(|diagnostic| is_target(&diagnostic.code))
            {
                observed += 1;
                let line_index = line_index_from_one_based(&lines, diagnostic.line);
                let line = lines.get(line_index).copied().unwrap_or_default();
                if compiler_diagnostic_byte_range(line, diagnostic).is_none() {
                    missing.push(format!(
                        "{}:{} {}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        diagnostic.line,
                        diagnostic.code
                    ));
                }
            }
        }

        assert!(
            observed >= 15,
            "promotion diagnostic corpus unexpectedly shrank to {observed} item(s)"
        );
        assert!(
            missing.is_empty(),
            "promotion diagnostics missing valid compiler ranges: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn side_effect_fixture_diagnostics_keep_compiler_owned_ranges() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }

        let is_target = |code: &str| {
            code.starts_with("E-PROCESS-")
                || code.starts_with("E-DB-")
                || code.starts_with("E-EXPORT-CSV-")
                || code.starts_with("E-WRITE-")
                || code.starts_with("E-PRINT-")
                || code.starts_with("E-LOG-")
                || code.starts_with("E-FS-")
        };
        let mut observed = 0usize;
        let mut missing = Vec::new();
        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            let lines = source_lines(&source);
            for diagnostic in report
                .diagnostics
                .iter()
                .filter(|diagnostic| is_target(&diagnostic.code))
            {
                observed += 1;
                let line_index = line_index_from_one_based(&lines, diagnostic.line);
                let line = lines.get(line_index).copied().unwrap_or_default();
                if compiler_diagnostic_byte_range(line, diagnostic).is_none() {
                    missing.push(format!(
                        "{}:{} {}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        diagnostic.line,
                        diagnostic.code
                    ));
                }
            }
        }

        assert!(
            observed >= 18,
            "side-effect diagnostic corpus unexpectedly shrank to {observed} item(s)"
        );
        assert!(
            missing.is_empty(),
            "side-effect diagnostics missing valid compiler ranges: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn expression_type_fixture_diagnostics_keep_compiler_owned_ranges() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }

        let is_target = |code: &str| {
            matches!(code, "W-QTY-AMBIG-001" | "W-STATS-SUM-001")
                || code.starts_with("E-DIM-ADD-")
                || code.starts_with("E-FN-CALL-")
                || code.starts_with("E-STATS-DURATION-")
        };
        let mut observed = 0usize;
        let mut missing = Vec::new();
        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            let lines = source_lines(&source);
            for diagnostic in report
                .diagnostics
                .iter()
                .filter(|diagnostic| is_target(&diagnostic.code))
            {
                observed += 1;
                let line_index = line_index_from_one_based(&lines, diagnostic.line);
                let line = lines.get(line_index).copied().unwrap_or_default();
                if compiler_diagnostic_byte_range(line, diagnostic).is_none() {
                    missing.push(format!(
                        "{}:{} {}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        diagnostic.line,
                        diagnostic.code
                    ));
                }
            }
        }

        assert!(
            observed >= 12,
            "expression-type diagnostic corpus unexpectedly shrank to {observed} item(s)"
        );
        assert!(
            missing.is_empty(),
            "expression-type diagnostics missing valid compiler ranges: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn diagnostic_corpus_compiler_range_coverage_does_not_regress() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }

        let mut fallback = Vec::new();
        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            let lines = source_lines(&source);
            for diagnostic in &report.diagnostics {
                let line_index = line_index_from_one_based(&lines, diagnostic.line);
                let line = lines.get(line_index).copied().unwrap_or_default();
                if compiler_diagnostic_byte_range(line, diagnostic).is_none() {
                    fallback.push(format!(
                        "{}:{} {}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        diagnostic.line,
                        diagnostic.code
                    ));
                }
            }
        }

        println!(
            "diagnostic range audit: {} compiler-fallback item(s)",
            fallback.len()
        );
        assert!(
            fallback.is_empty(),
            "compiler-owned diagnostic ranges must cover the corpus; inferred {} fallback item(s): {}",
            fallback.len(),
            fallback.join(", ")
        );
    }

    #[test]
    fn network_fixture_url_references_do_not_emit_invalid_url_false_positives() {
        let repo_root = repo_root_for_tests();
        for relative in [
            "tools/vscode-englang/test/grammar-fixtures/03_side_effects.eng",
            "tools/vscode-englang/test/grammar-fixtures/06_declarations_native_workflow.eng",
        ] {
            let path = repo_root.join(relative);
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let report = check_source(&path, &source, &CheckOptions::default());
            assert!(
                report
                    .diagnostics
                    .iter()
                    .all(|diagnostic| diagnostic.code != "E-NET-INVALID-URL"),
                "{relative}: {:?}",
                report.diagnostics
            );
            if relative.ends_with("06_declarations_native_workflow.eng") {
                let aliased = report
                    .semantic_program
                    .net_requests
                    .iter()
                    .filter(|request| request.url_literal == "api_url")
                    .collect::<Vec<_>>();
                assert_eq!(aliased.len(), 7);
                assert!(
                    aliased
                        .iter()
                        .all(|request| request.url_value == "https://example.org/weather"),
                    "{:?}",
                    aliased
                        .iter()
                        .map(|request| (&request.url_literal, &request.url_value))
                        .collect::<Vec<_>>()
                );
            }
        }
    }

    fn read_json_file(path: &Path) -> serde_json::Value {
        let content = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
        serde_json::from_str(&content)
            .unwrap_or_else(|error| panic!("failed to parse {}: {error}", path.display()))
    }

    fn package_semantic_scope_keys(package: &serde_json::Value) -> BTreeSet<&str> {
        package["contributes"]["semanticTokenScopes"]
            .as_array()
            .expect("package should declare semanticTokenScopes")
            .iter()
            .find(|scope| scope["language"] == "englang")
            .and_then(|scope| scope["scopes"].as_object())
            .expect("package should declare englang semanticTokenScopes")
            .keys()
            .map(String::as_str)
            .collect()
    }

    fn package_semantic_scope_values<'a>(
        package: &'a serde_json::Value,
        selector: &str,
    ) -> BTreeSet<&'a str> {
        package["contributes"]["semanticTokenScopes"]
            .as_array()
            .expect("package should declare semanticTokenScopes")
            .iter()
            .find(|scope| scope["language"] == "englang")
            .and_then(|scope| scope["scopes"].as_object())
            .and_then(|scopes| scopes.get(selector))
            .and_then(|scope| scope.as_array())
            .unwrap_or_else(|| panic!("package should declare semanticTokenScopes for {selector}"))
            .iter()
            .filter_map(|scope| scope.as_str())
            .collect()
    }
    fn collect_textmate_keyword_words(value: &serde_json::Value, words: &mut BTreeSet<String>) {
        match value {
            serde_json::Value::Array(items) => {
                for item in items {
                    collect_textmate_keyword_words(item, words);
                }
            }
            serde_json::Value::Object(object) => {
                if object
                    .get("name")
                    .and_then(|name| name.as_str())
                    .is_some_and(|name| name.starts_with("keyword."))
                {
                    if let Some(pattern) = object.get("match").and_then(|pattern| pattern.as_str())
                    {
                        for word in textmate_word_alternatives(pattern) {
                            words.insert(word);
                        }
                    }
                }
                for child in object.values() {
                    collect_textmate_keyword_words(child, words);
                }
            }
            _ => {}
        }
    }

    fn textmate_word_alternatives(pattern: &str) -> Vec<String> {
        let mut words = Vec::new();
        let mut rest = pattern;
        while let Some(start) = rest.find("\\b(") {
            let after_start = &rest[start + 3..];
            let Some(end) = after_start.find(")\\b") else {
                break;
            };
            for alternative in after_start[..end].split('|') {
                if alternative
                    .chars()
                    .all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
                {
                    words.push(alternative.to_owned());
                }
            }
            rest = &after_start[end + 3..];
        }
        words
    }

    fn assert_semantic_token_type(
        snapshot: &LspSnapshot,
        source: &str,
        label: &str,
        token_type: &str,
    ) {
        assert!(
            snapshot.semantic_tokens.tokens.iter().any(|token| {
                source.lines().nth(token.line).is_some_and(|line| {
                    line.get(token.start..token.start + token.length) == Some(label)
                        && token.token_type == token_type
                })
            }),
            "semantic token `{label}` should have type `{token_type}`"
        );
    }

    fn assert_semantic_token_on_line_type(
        snapshot: &LspSnapshot,
        source: &str,
        line_needle: &str,
        label: &str,
        token_type: &str,
    ) {
        let line_index = source
            .lines()
            .position(|line| line.contains(line_needle))
            .unwrap_or_else(|| panic!("source line `{line_needle}` should be present"));
        assert!(
            snapshot.semantic_tokens.tokens.iter().any(|token| {
                token.line == line_index
                    && source.lines().nth(token.line).is_some_and(|line| {
                        line.get(token.start..token.start + token.length) == Some(label)
                            && token.token_type == token_type
                    })
            }),
            "semantic token `{label}` on `{line_needle}` should have type `{token_type}`"
        );
    }

    fn assert_no_semantic_token_on_line_type(
        snapshot: &LspSnapshot,
        source: &str,
        line_needle: &str,
        label: &str,
        token_type: &str,
    ) {
        let line_index = source
            .lines()
            .position(|line| line.contains(line_needle))
            .unwrap_or_else(|| panic!("source line `{line_needle}` should be present"));
        assert!(
            !snapshot.semantic_tokens.tokens.iter().any(|token| {
                token.line == line_index
                    && token.token_type == token_type
                    && source.lines().nth(token.line).is_some_and(|line| {
                        line.get(token.start..token.start + token.length) == Some(label)
                    })
            }),
            "semantic token `{label}` on `{line_needle}` should not have type `{token_type}`"
        );
    }

    fn assert_no_semantic_token_on_line_with_empty_modifiers(
        snapshot: &LspSnapshot,
        source: &str,
        line_needle: &str,
        label: &str,
        token_type: &str,
    ) {
        let line_index = source
            .lines()
            .position(|line| line.contains(line_needle))
            .unwrap_or_else(|| panic!("source line `{line_needle}` should be present"));
        assert!(
            !snapshot.semantic_tokens.tokens.iter().any(|token| {
                token.line == line_index
                    && token.token_type == token_type
                    && token.modifiers.is_empty()
                    && source.lines().nth(token.line).is_some_and(|line| {
                        line.get(token.start..token.start + token.length) == Some(label)
                    })
            }),
            "semantic token `{label}` on `{line_needle}` should not be `{token_type}` with no modifiers"
        );
    }

    fn semantic_token_count(
        snapshot: &LspSnapshot,
        source: &str,
        label: &str,
        token_type: &str,
    ) -> usize {
        snapshot
            .semantic_tokens
            .tokens
            .iter()
            .filter(|token| {
                source.lines().nth(token.line).is_some_and(|line| {
                    line.get(token.start..token.start + token.length) == Some(label)
                        && token.token_type == token_type
                })
            })
            .count()
    }

    fn semantic_token_modifier_count(
        snapshot: &LspSnapshot,
        source: &str,
        label: &str,
        token_type: &str,
        modifier: &str,
    ) -> usize {
        snapshot
            .semantic_tokens
            .tokens
            .iter()
            .filter(|token| {
                source.lines().nth(token.line).is_some_and(|line| {
                    line.get(token.start..token.start + token.length) == Some(label)
                        && token.token_type == token_type
                        && token.modifiers.iter().any(|item| item == modifier)
                })
            })
            .count()
    }

    fn assert_no_conflicting_semantic_token_types(
        snapshot: &LspSnapshot,
        source: &str,
        source_label: &str,
    ) {
        let lines = source.lines().collect::<Vec<_>>();
        let mut ranges = std::collections::BTreeMap::<
            (usize, usize, usize),
            std::collections::BTreeSet<&str>,
        >::new();
        for token in &snapshot.semantic_tokens.tokens {
            ranges
                .entry((token.line, token.start, token.length))
                .or_default()
                .insert(token.token_type.as_str());
        }

        let conflicts = ranges
            .iter()
            .filter(|(_, token_types)| token_types.len() > 1)
            .map(|((line, start, length), token_types)| {
                let token_text = lines
                    .get(*line)
                    .and_then(|line_text| line_text.get(*start..start + length))
                    .unwrap_or("<invalid range>");
                format!(
                    "{}:{}:{} `{}` => {}",
                    source_label,
                    line + 1,
                    start + 1,
                    token_text,
                    token_types.iter().copied().collect::<Vec<_>>().join(", ")
                )
            })
            .collect::<Vec<_>>();

        assert!(
            conflicts.is_empty(),
            "semantic tokens must not emit conflicting types for the same source range:\n{}",
            conflicts.join("\n")
        );
    }

    fn assert_semantic_token_on_line_without_modifier(
        snapshot: &LspSnapshot,
        source: &str,
        line_needle: &str,
        label: &str,
        token_type: &str,
        modifier: &str,
    ) {
        let line_index = source
            .lines()
            .position(|line| line.contains(line_needle))
            .unwrap_or_else(|| panic!("source line `{line_needle}` should be present"));
        assert!(
            snapshot.semantic_tokens.tokens.iter().any(|token| {
                token.line == line_index
                    && source.lines().nth(token.line).is_some_and(|line| {
                        line.get(token.start..token.start + token.length) == Some(label)
                            && token.token_type == token_type
                            && !token.modifiers.iter().any(|item| item == modifier)
                    })
            }),
            "semantic token `{label}` on `{line_needle}` should be `{token_type}` without modifier `{modifier}`"
        );
    }

    fn assert_semantic_token_on_line_with_modifier(
        snapshot: &LspSnapshot,
        source: &str,
        line_needle: &str,
        label: &str,
        token_type: &str,
        modifier: &str,
    ) {
        let line_index = source
            .lines()
            .position(|line| line.contains(line_needle))
            .unwrap_or_else(|| panic!("source line `{line_needle}` should be present"));
        assert!(
            snapshot.semantic_tokens.tokens.iter().any(|token| {
                token.line == line_index
                    && source.lines().nth(token.line).is_some_and(|line| {
                        line.get(token.start..token.start + token.length) == Some(label)
                            && token.token_type == token_type
                            && token.modifiers.iter().any(|item| item == modifier)
                    })
            }),
            "semantic token `{label}` on `{line_needle}` should be `{token_type}` with modifier `{modifier}`"
        );
    }

    fn assert_semantic_token_after_line_with_modifier(
        snapshot: &LspSnapshot,
        source: &str,
        owner_line_needle: &str,
        line_needle: &str,
        label: &str,
        token_type: &str,
        modifier: &str,
    ) {
        let owner_line_index = source
            .lines()
            .position(|line| line.contains(owner_line_needle))
            .unwrap_or_else(|| panic!("source line `{owner_line_needle}` should be present"));
        let line_index = source
            .lines()
            .enumerate()
            .skip(owner_line_index + 1)
            .find(|(_, line)| line.contains(line_needle))
            .map(|(index, _)| index)
            .unwrap_or_else(|| {
                panic!("source line `{line_needle}` should be present after `{owner_line_needle}`")
            });
        assert!(
            snapshot.semantic_tokens.tokens.iter().any(|token| {
                token.line == line_index
                    && source.lines().nth(token.line).is_some_and(|line| {
                        line.get(token.start..token.start + token.length) == Some(label)
                            && token.token_type == token_type
                            && token.modifiers.iter().any(|item| item == modifier)
                    })
            }),
            "semantic token `{label}` after `{owner_line_needle}` should be `{token_type}` with modifier `{modifier}`"
        );
    }
    fn assert_first_diagnostic_underlines(source: &str, code: &str, expected_text: &str) {
        let (line, start, end) = first_diagnostic_underline(source, code);

        assert_eq!(
            line.get(start..end),
            Some(expected_text),
            "diagnostic {code} should underline `{expected_text}` on `{line}`"
        );
    }

    fn assert_first_diagnostic_underlines_after(
        source: &str,
        code: &str,
        required_prefix: &str,
        expected_text: &str,
    ) {
        let (line, start, end) = first_diagnostic_underline(source, code);

        assert_eq!(
            line.get(start..end),
            Some(expected_text),
            "diagnostic {code} should underline `{expected_text}` on `{line}`"
        );
        assert!(
            line[..start].contains(required_prefix),
            "diagnostic {code} should underline after `{required_prefix}` on `{line}`"
        );
    }

    fn first_diagnostic_underline<'a>(source: &'a str, code: &str) -> (&'a str, usize, usize) {
        let snapshot = snapshot_for_source(Path::new("diagnostic_ranges.eng"), source);
        let json = snapshot_json(&snapshot);
        let diagnostic = json["diagnostics"]
            .as_array()
            .and_then(|diagnostics| {
                diagnostics
                    .iter()
                    .find(|diagnostic| diagnostic["code"] == code)
            })
            .unwrap_or_else(|| panic!("diagnostic {code} should be present"));
        let line_index = diagnostic["range"]["start"]["line"]
            .as_u64()
            .expect("diagnostic should have a start line") as usize;
        let start = diagnostic["range"]["start"]["character"]
            .as_u64()
            .expect("diagnostic should have a start character") as usize;
        let end = diagnostic["range"]["end"]["character"]
            .as_u64()
            .expect("diagnostic should have an end character") as usize;
        let line = source.lines().nth(line_index).expect("diagnostic line");

        (line, start, end)
    }

    #[test]
    fn semantic_token_builder_prefers_compiler_owned_name_spans() {
        let source = "value + value";
        let start = source.rfind("value").unwrap();
        let mut builder = SemanticTokenBuilder::new(source);
        builder.push_named_span(
            SourceSpan::new(start, start + "value".len(), 1, start + 1),
            "value",
            "variable",
            &["declaration"],
        );
        let tokens = builder.finish().tokens;

        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].start, start);
        assert_eq!(tokens[0].length, "value".len());
        assert_eq!(tokens[0].token_type, "variable");
        assert_eq!(tokens[0].modifiers, vec!["declaration"]);
    }

    #[test]
    fn function_header_tokens_do_not_overlap_when_names_repeat() {
        let source = "fn value(value: Ratio [1]) -> Ratio [1] = value\r\n";
        let snapshot = snapshot_for_source(Path::new("function_name_spans.eng"), source);
        let line = source.lines().next().unwrap();
        let function_start = line.find("value").unwrap();
        let parameter_start = line[function_start + "value".len()..]
            .find("value")
            .map(|offset| function_start + "value".len() + offset)
            .unwrap();
        let reference_start = line.rfind("value").unwrap();
        let tokens = &snapshot.semantic_tokens.tokens;

        assert!(tokens.iter().any(|token| {
            token.line == 0
                && token.start == function_start
                && token.length == "value".len()
                && token.token_type == "function"
                && token
                    .modifiers
                    .iter()
                    .any(|modifier| modifier == "declaration")
        }));
        assert!(tokens.iter().any(|token| {
            token.line == 0
                && token.start == parameter_start
                && token.length == "value".len()
                && token.token_type == "parameter"
                && token
                    .modifiers
                    .iter()
                    .any(|modifier| modifier == "declaration")
        }));
        assert!(tokens.iter().any(|token| {
            token.line == 0
                && token.start == reference_start
                && token.length == "value".len()
                && token.token_type == "parameter"
                && !token
                    .modifiers
                    .iter()
                    .any(|modifier| modifier == "declaration")
        }));
        assert_eq!(
            tokens
                .iter()
                .filter(|token| token.line == 0 && token.start == function_start)
                .count(),
            1,
            "the function name must not also receive a parameter token"
        );
    }

    #[test]
    fn structural_container_declarations_use_compiler_name_spans() {
        let source = concat!(
            "schema Measurements {\n}\n",
            "system Plant {\n}\n",
            "domain Thermal {\n}\n",
            "component Coil {\n}\n",
            "class Settings {\n}\n",
        );
        let snapshot = snapshot_for_source(Path::new("container_name_spans.eng"), source);

        for (name, token_type) in [
            ("Measurements", "class"),
            ("Plant", "class"),
            ("Thermal", "interface"),
            ("Coil", "class"),
            ("Settings", "class"),
        ] {
            assert_semantic_token_type(&snapshot, source, name, token_type);
            assert_semantic_token_modifier(&snapshot, source, name, "declaration");
            assert_eq!(semantic_token_count(&snapshot, source, name, token_type), 1);
        }

        let instance_source = concat!(
            "component Coil {\n}\n",
            "system Plant {\n",
            "    coil = Coil()\n",
            "}\n",
        );
        let instance_snapshot = snapshot_for_source(
            Path::new("component_instance_name_span.eng"),
            instance_source,
        );
        assert_semantic_token_type(&instance_snapshot, instance_source, "coil", "class");
        assert_semantic_token_modifier(&instance_snapshot, instance_source, "coil", "declaration");
        assert_eq!(
            semantic_token_count(&instance_snapshot, instance_source, "coil", "class"),
            1
        );
        assert_semantic_token_on_line_with_modifier(
            &instance_snapshot,
            instance_source,
            "component Coil",
            "Coil",
            "class",
            "declaration",
        );
        assert_semantic_token_on_line_with_modifier(
            &instance_snapshot,
            instance_source,
            "coil = Coil()",
            "coil",
            "class",
            "declaration",
        );
        assert_semantic_token_on_line_type(
            &instance_snapshot,
            instance_source,
            "coil = Coil()",
            "Coil",
            "class",
        );
        for (name, detail) in [
            ("Coil", "component template"),
            ("coil", "component instance of Coil"),
        ] {
            assert!(instance_snapshot
                .hovers
                .iter()
                .any(|hover| hover.name == name && hover.detail.contains(detail)));
            assert!(instance_snapshot
                .completions
                .iter()
                .any(|completion| completion.label == name && completion.detail.contains(detail)));
            assert!(instance_snapshot
                .document_symbols
                .iter()
                .any(|symbol| symbol.name == name && symbol.detail.contains(detail)));
        }
    }

    #[test]
    fn nested_structural_declarations_use_compiler_name_spans() {
        let source = concat!(
            "schema Measurements {\r\n",
            "    sample: Ratio [1]\r\n",
            "}\r\n",
            "args {\r\n",
            "    limit: Int = 1\r\n",
            "}\r\n",
            "system Plant {\r\n",
            "    parameter gain: Ratio [1] = 1\r\n",
            "    state temperature: AbsoluteTemperature = 20 degC\r\n",
            "    states state_vector = [temperature]\r\n",
            "}\r\n",
            "domain SignalDomain {\r\n",
            "    across potential: Ratio [1]\r\n",
            "    through flow: Ratio [1]\r\n",
            "    conservation sum(flow) = 0\r\n",
            "}\r\n",
            "component Controller {\r\n",
            "    port signal_port: SignalDomain\r\n",
            "    parameter setpoint: Ratio [1] = 1\r\n",
            "    input signal: Ratio [1]\r\n",
            "    local_value = setpoint\r\n",
            "}\r\n",
            "class Settings {\r\n",
            "    threshold: Ratio [1] = 1\r\n",
            "    method summary() -> Ratio [1] = self.threshold\r\n",
            "}\r\n",
            "settings = Settings {\r\n",
            "    threshold = 1\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("nested_name_spans.eng"), source);

        for (line_fragment, name, token_type) in [
            ("sample: Ratio", "sample", "property"),
            ("limit: Int", "limit", "parameter"),
            ("parameter gain", "gain", "parameter"),
            ("state temperature", "temperature", "variable"),
            ("states state_vector", "state_vector", "variable"),
            ("across potential", "potential", "property"),
            ("through flow", "flow", "property"),
            ("port signal_port", "signal_port", "property"),
            ("parameter setpoint", "setpoint", "parameter"),
            ("input signal", "signal", "parameter"),
            ("local_value =", "local_value", "variable"),
            ("threshold: Ratio", "threshold", "property"),
            ("method summary", "summary", "method"),
            ("settings = Settings", "settings", "variable"),
            ("threshold = 1", "threshold", "property"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line_fragment,
                name,
                token_type,
                "declaration",
            );
        }
    }

    #[test]
    fn class_editor_features_use_compiler_owned_member_spans() {
        let source = concat!(
            "note = \"\u{1f600} Settings value Length m\"\r\n",
            "class Settings {\r\n",
            "    value: Length [m] = 1 m\r\n",
            "    validate { value > 0 m }\r\n",
            "    method value() -> Length [m] = self.value // value Length m\r\n",
            "}\r\n",
            "settings = Settings {\r\n",
            "    value = 2 m\r\n",
            "}\r\n",
            "settings_copy = settings with {\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("class_member_spans.eng"), source);
        let method_line_index = source
            .lines()
            .position(|line| line.contains("method value"))
            .expect("class method line");
        let method_line = source.lines().nth(method_line_index).expect("method line");

        for (label, prefix, modifier) in [("Length", "-> ", "quantity"), ("m", "[", "unit")] {
            let byte_start = method_line
                .find(prefix)
                .and_then(|start| {
                    method_line[start + prefix.len()..]
                        .find(label)
                        .map(|offset| start + prefix.len() + offset)
                })
                .unwrap_or_else(|| panic!("missing `{label}` after `{prefix}`"));
            let start = utf16_len(&method_line[..byte_start]);
            let length = utf16_len(label);
            assert!(
                snapshot.semantic_tokens.tokens.iter().any(|token| {
                    token.line == method_line_index
                        && token.start == start
                        && token.length == length
                        && token.token_type == "type"
                        && token.modifiers.iter().any(|actual| actual == modifier)
                }),
                "class method `{label}` should be an exact `{modifier}` type token"
            );
        }

        let class_symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "Settings" && symbol.detail == "class")
            .expect("class Outline symbol");
        assert_eq!(class_symbol.selection_line, 1);
        assert_eq!(class_symbol.selection_character, utf16_len("class "));

        let field = class_symbol
            .children
            .iter()
            .find(|symbol| symbol.name == "value" && symbol.kind == SYMBOL_KIND_PROPERTY)
            .expect("class field Outline symbol");
        assert_eq!(field.selection_line, 2);
        assert_eq!(field.selection_character, utf16_len("    "));
        let validation = class_symbol
            .children
            .iter()
            .find(|symbol| symbol.name == "validate")
            .expect("class validation Outline symbol");
        assert_eq!(validation.selection_line, 3);
        assert_eq!(validation.selection_character, utf16_len("    validate { "));
        let method = class_symbol
            .children
            .iter()
            .find(|symbol| symbol.name == "value" && symbol.kind == SYMBOL_KIND_METHOD)
            .expect("class method Outline symbol");
        assert_eq!(method.selection_line, 4);
        assert_eq!(method.selection_character, utf16_len("    method "));

        let settings = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "settings" && symbol.detail == "Settings object")
            .expect("class object Outline symbol");
        assert_eq!(settings.selection_line, 6);
        assert_eq!(settings.selection_character, 0);
        let object_field = settings
            .children
            .iter()
            .find(|symbol| symbol.name == "value")
            .expect("object field Outline symbol");
        assert_eq!(object_field.selection_line, 7);
        assert_eq!(object_field.selection_character, utf16_len("    "));

        let copy = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "settings_copy" && symbol.detail == "Settings object")
            .expect("copy-with Outline symbol");
        assert!(
            copy.children.is_empty(),
            "evaluated validations and inherited fields are not source children of the copy"
        );
        assert_no_semantic_token_overlaps(&snapshot, "class_member_spans.eng");
    }

    #[test]
    fn class_validation_semantic_tokens_use_exact_operand_operator_and_unit_spans() {
        let source = concat!(
            "note = \"\u{1f600} current minimum label m\"\r\n",
            "class Limits {\r\n",
            "    current: Length [m]\r\n",
            "    minimum: Length [m] = 0 m\r\n",
            "    label: String\r\n",
            "    validate {\r\n",
            "        current > minimum // current > minimum\r\n",
            "        current >= 0 m\r\n",
            "        label != \"\"\r\n",
            "        current > 0 mystery\r\n",
            "    }\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("class_validation_tokens.eng"), source);
        assert!(
            snapshot.diagnostics.is_empty(),
            "{:?}",
            snapshot.diagnostics
        );
        let lines = source.lines().collect::<Vec<_>>();
        let token_at = |line_index: usize, label: &str, token_type: &str| {
            let line = lines[line_index];
            let byte_start = line.find(label).expect("class validation token source");
            snapshot.semantic_tokens.tokens.iter().find(|token| {
                token.line == line_index
                    && token.start == utf16_len(&line[..byte_start])
                    && token.length == utf16_len(label)
                    && token.token_type == token_type
            })
        };

        for (line_index, label) in [(6, "current"), (6, "minimum"), (7, "current"), (8, "label")] {
            let token = token_at(line_index, label, "property")
                .unwrap_or_else(|| panic!("missing validation property `{label}`"));
            assert!(semantic_token_has_modifier(token, "readonly"));
            assert!(semantic_token_has_modifier(token, "validation"));
        }
        for (line_index, label) in [(6, ">"), (7, ">="), (8, "!=")] {
            let token = token_at(line_index, label, "operator")
                .unwrap_or_else(|| panic!("missing validation operator `{label}`"));
            assert!(semantic_token_has_modifier(token, "validation"));
        }
        let unit_line = lines[7];
        let unit_byte_start = unit_line.rfind('m').expect("class validation unit source");
        let unit = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .find(|token| {
                token.line == 7
                    && token.start == utf16_len(&unit_line[..unit_byte_start])
                    && token.length == utf16_len("m")
                    && token.token_type == "type"
            })
            .expect("class validation unit token");
        assert!(semantic_token_has_modifier(unit, "unit"));
        assert!(semantic_token_has_modifier(unit, "validation"));
        let unknown_unit_line = lines[9];
        let unknown_unit_start = unknown_unit_line
            .find("mystery")
            .expect("unknown class validation unit source");
        assert!(!snapshot.semantic_tokens.tokens.iter().any(|token| {
            token.line == 9
                && token.start == utf16_len(&unknown_unit_line[..unknown_unit_start])
                && token.length == utf16_len("mystery")
                && token.token_type == "type"
        }));
        assert_no_semantic_token_overlaps(&snapshot, "class_validation_tokens.eng");
    }

    #[test]
    fn structural_reference_tokens_use_their_compiler_owned_occurrences() {
        let source = concat!(
            "schema CollisionSchema {\r\n",
            "    Ratio: Optional[Ratio] [1]\r\n",
            "    Secret: Secret[String]\r\n",
            "    kW: HeatRate [kW]\r\n",
            "}\r\n",
            "args {\r\n",
            "    Int: Int = 1\r\n",
            "}\r\n",
            "domain SignalDomain {\r\n",
            "    across potential: Ratio [1]\r\n",
            "    through flow: Ratio [1]\r\n",
            "    conservation sum(flow) = 0\r\n",
            "}\r\n",
            "component CollisionComponent {\r\n",
            "    port SignalDomain: SignalDomain\r\n",
            "}\r\n",
            "class Settings {\r\n",
            "    Temperature: Temperature [K] = 300 K\r\n",
            "}\r\n",
            "Settings = Settings {\r\n",
            "    Temperature = 300 K\r\n",
            "}\r\n",
            "SettingsCopy = Settings with {\r\n",
            "    Temperature = 301 K\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("structural_reference_spans.eng"), source);
        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "structural_reference_spans.eng",
        );
        assert_no_semantic_token_overlaps(&snapshot, "structural_reference_spans.eng");

        let assert_occurrence = |line_needle: &str,
                                 label: &str,
                                 occurrence: usize,
                                 token_type: &str,
                                 modifier: Option<&str>| {
            let (line_index, line) = source
                .lines()
                .enumerate()
                .find(|(_, line)| line.contains(line_needle))
                .expect("fixture line");
            let start = line
                .match_indices(label)
                .nth(occurrence)
                .map(|(start, _)| start)
                .expect("fixture occurrence");
            assert!(
                snapshot.semantic_tokens.tokens.iter().any(|token| {
                    token.line == line_index
                        && token.start == start
                        && token.length == label.len()
                        && token.token_type == token_type
                        && modifier.is_none_or(|expected| {
                            token.modifiers.iter().any(|actual| actual == expected)
                        })
                }),
                "occurrence {occurrence} of `{label}` on `{line}` should be `{token_type}` with modifier {modifier:?}"
            );
        };

        assert_occurrence(
            "Ratio: Optional[Ratio]",
            "Ratio",
            0,
            "property",
            Some("declaration"),
        );
        assert_occurrence(
            "Ratio: Optional[Ratio]",
            "Ratio",
            1,
            "type",
            Some("quantity"),
        );
        assert_occurrence(
            "Secret: Secret[String]",
            "Secret",
            0,
            "property",
            Some("declaration"),
        );
        assert_occurrence("Secret: Secret[String]", "Secret", 1, "type", None);
        assert_occurrence("Secret: Secret[String]", "String", 0, "type", None);
        assert_occurrence(
            "Temperature: Temperature",
            "Temperature",
            0,
            "property",
            Some("declaration"),
        );
        assert_occurrence(
            "Temperature: Temperature",
            "Temperature",
            1,
            "type",
            Some("quantity"),
        );
        assert_occurrence("kW: HeatRate", "kW", 0, "property", Some("declaration"));
        assert_occurrence("kW: HeatRate", "kW", 1, "type", Some("unit"));
        assert_occurrence("Int: Int", "Int", 0, "parameter", Some("declaration"));
        assert_occurrence("Int: Int", "Int", 1, "type", None);
        assert_occurrence(
            "port SignalDomain",
            "SignalDomain",
            0,
            "property",
            Some("declaration"),
        );
        assert_occurrence(
            "port SignalDomain",
            "SignalDomain",
            1,
            "interface",
            Some("defaultLibrary"),
        );
        assert_occurrence(
            "Settings = Settings",
            "Settings",
            0,
            "variable",
            Some("declaration"),
        );
        assert_occurrence(
            "Settings = Settings",
            "Settings",
            1,
            "class",
            Some("defaultLibrary"),
        );
        assert_occurrence(
            "SettingsCopy = Settings",
            "Settings",
            1,
            "variable",
            Some("model"),
        );
    }

    #[test]
    fn snapshot_adds_hovers_for_semantic_roles_without_symbol_metadata() {
        let source = r#"schema SensorData {
    time: DateTime index
    T_zone: TimeSeries[Time] of AbsoluteTemperature [degC]
    irradiance: Irradiance [W/m2]
    constraints {
        time is monotonic
    }
}

Q_dist = distribution(kind=normal, mean=5 kW, sigma=0.8 kW, n=31)
print "done"
"#;
        let snapshot = snapshot_for_source(Path::new("semantic_role_hovers.eng"), source);

        for (name, kind) in [
            ("T_zone", "schema_field"),
            ("Time", "timeseries_axis"),
            ("AbsoluteTemperature", "quantity"),
            ("degC", "unit"),
            ("W/m2", "unit"),
            ("monotonic", "validation"),
            ("normal", "uncertainty"),
            ("print", "side_effect"),
        ] {
            assert!(
                snapshot
                    .hovers
                    .iter()
                    .any(|hover| hover.name == name && hover.kind == kind),
                "semantic role `{name}` should expose hover kind `{kind}`"
            );
        }

        let unit_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.name == "degC" && hover.kind == "unit")
            .expect("unit role hover");
        let unit_markdown = hover_json(unit_hover)["contents"]["value"]
            .as_str()
            .expect("unit hover markdown")
            .to_owned();
        assert!(unit_markdown.contains("Kind: Unit"));
        assert!(unit_markdown.contains("Display unit: `degC`"));
        assert!(!unit_markdown.contains("Quantity: ``"));

        let side_effect_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.name == "print" && hover.kind == "side_effect")
            .expect("side-effect role hover");
        let side_effect_markdown = hover_json(side_effect_hover)["contents"]["value"]
            .as_str()
            .expect("side-effect hover markdown")
            .to_owned();
        assert!(side_effect_markdown.contains("Kind: Side effect"));
        assert!(!side_effect_markdown.contains("Quantity:"));
    }

    #[test]
    fn snapshot_exposes_lsp_diagnostics_hover_and_completion() {
        let source = "/// heat rate smoke\n// write text should stay a comment\nQ: HeatRate [kW] = 2 kW - 1\n}\n";
        let snapshot = snapshot_for_source(Path::new("bad.eng"), source);

        assert!(snapshot
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "E-DIM-ADD-002"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "HeatRate"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "kW"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "eng.path"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "read text"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "eng.process"));
        for required in [
            "CsvFile",
            "DirectoryPath",
            "JsonFile",
            "TimeSeries[Time]",
            "ProcessResult",
            "file",
            "dir",
            "join",
            "url",
            "secret",
            "http",
            "get",
            "download",
            "render",
            "template",
            "mkdir",
            "open",
            "sqlite",
            "predict",
            "check",
            "coverage",
            "check coverage",
            "fill missing",
            "records",
            "promote json records",
            "mkdir dir",
            "materialize",
            "materialize cases",
            "apply",
            "apply cases",
            "apply run_case",
            "collect",
            "collect results",
            "predict model using",
            "case_id",
            "manifest",
            "on_error",
            "output_root",
            "result",
            "results",
            "resume",
            "step",
            "args",
            "output",
            "values",
            "offline_response",
            "expected_sha256",
            "expected_outputs",
            "artifact_kind",
            "allow_failure",
            "cache_key",
            "body_size_limit",
            "mean",
            "min",
            "sum",
        ] {
            assert!(
                snapshot
                    .completions
                    .iter()
                    .any(|completion| completion.label == required),
                "LSP completion should include {required}"
            );
        }
        assert!(snapshot.completions.iter().any(|completion| {
            completion.label == "eng.net" && completion.detail.starts_with("Native:")
        }));
        assert!(snapshot.completions.iter().any(|completion| {
            completion.label == "eng.cache" && completion.detail.starts_with("Native:")
        }));
        assert!(snapshot.completions.iter().any(|completion| {
            completion.label == "eng.uncertainty" && completion.detail.starts_with("Native:")
        }));
        assert!(snapshot.completions.iter().any(|completion| {
            completion.label == "eng.stats" && completion.detail.starts_with("Native:")
        }));
        for (label, detail_part) in [
            ("require_one", "exactly one row"),
            ("uniform", "eng.sampling"),
            ("train regression", "regression model"),
            ("predict", "predictions"),
            ("time_weighted_mean", "eng.stats"),
        ] {
            let completion = snapshot
                .completions
                .iter()
                .find(|completion| completion.label == label)
                .unwrap_or_else(|| panic!("LSP completion should include {label}"));
            assert_eq!(completion.kind, "function");
            assert!(
                completion.detail.contains(detail_part),
                "completion {label} detail should contain {detail_part}, got {}",
                completion.detail
            );
        }

        let json = snapshot_json(&snapshot);
        assert_eq!(json["format"], LSP_SNAPSHOT_FORMAT);
        assert!(!json["diagnostics"].as_array().unwrap().is_empty());
        let dim_diagnostic = json["diagnostics"]
            .as_array()
            .and_then(|diagnostics| {
                diagnostics
                    .iter()
                    .find(|diagnostic| diagnostic["code"] == "E-DIM-ADD-002")
            })
            .expect("dimensionless diagnostic");
        let dim_line_index = source
            .lines()
            .position(|line| line.contains("2 kW - 1"))
            .expect("diagnostic line");
        let dim_line = source.lines().nth(dim_line_index).expect("diagnostic line");
        let minus_character = dim_line.find('-').expect("minus operator");
        assert_eq!(
            dim_diagnostic["range"]["start"]["line"].as_u64(),
            Some(dim_line_index as u64)
        );
        assert_eq!(
            dim_diagnostic["range"]["start"]["character"].as_u64(),
            Some(minus_character as u64)
        );
        assert_eq!(
            dim_diagnostic["range"]["end"]["character"].as_u64(),
            Some((minus_character + 1) as u64)
        );
        assert!(snapshot
            .semantic_tokens
            .legend
            .token_types
            .iter()
            .any(|token_type| token_type == "variable"));
        assert!(snapshot.semantic_tokens.tokens.iter().any(|token| {
            token.token_type == "type" && token.modifiers.iter().any(|modifier| modifier == "unit")
        }));
        assert!(snapshot.semantic_tokens.tokens.iter().any(|token| {
            token.token_type == "type"
                && token
                    .modifiers
                    .iter()
                    .any(|modifier| modifier == "quantity")
        }));
        assert!(snapshot
            .semantic_tokens
            .tokens
            .iter()
            .any(|token| token.token_type == "comment"));
        let doc_comment_line = source
            .lines()
            .position(|line| line.starts_with("///"))
            .expect("doc comment line");
        assert!(snapshot.semantic_tokens.tokens.iter().any(|token| {
            token.line == doc_comment_line
                && token.token_type == "comment"
                && token
                    .modifiers
                    .iter()
                    .any(|modifier| modifier == "documentation")
        }));
        let slash_comment_line = source
            .lines()
            .position(|line| line.contains("should stay a comment"))
            .expect("slash comment line");
        assert!(snapshot.semantic_tokens.tokens.iter().any(|token| {
            token.line == slash_comment_line
                && token.token_type == "comment"
                && source.lines().nth(token.line).is_some_and(|line| {
                    line.get(token.start..token.start + token.length)
                        == Some("// write text should stay a comment")
                })
        }));
        assert!(!snapshot.semantic_tokens.tokens.iter().any(|token| {
            token.line == slash_comment_line
                && token.token_type == "keyword"
                && source.lines().nth(token.line).is_some_and(|line| {
                    line.get(token.start..token.start + token.length) == Some("write")
                })
        }));
        assert!(snapshot
            .document_symbols
            .iter()
            .any(|symbol| symbol.name == "Q" && symbol.kind == SYMBOL_KIND_VARIABLE));
        let completion_json = json["completions"].as_array().unwrap();
        assert!(completion_json
            .iter()
            .any(|completion| { completion["label"] == "kW" && completion["kind"] == 11 }));
        assert!(completion_json
            .iter()
            .any(|completion| { completion["label"] == "eng.path" && completion["kind"] == 9 }));
        assert!(!json["semantic_tokens"]["tokens"]
            .as_array()
            .unwrap()
            .is_empty());
        assert!(json["document_symbols"]
            .as_array()
            .unwrap()
            .iter()
            .any(|symbol| symbol["name"] == "Q"));
    }

    #[test]
    fn semantic_modifier_bitset_stays_within_lsp_uinteger_capacity() {
        assert_eq!(
            SEMANTIC_TOKEN_MODIFIERS.len(),
            MAX_LSP_SEMANTIC_TOKEN_MODIFIERS
        );
        assert_eq!(SEMANTIC_TOKEN_MODIFIERS.first(), Some(&"declaration"));
        assert_eq!(SEMANTIC_TOKEN_MODIFIERS.last(), Some(&"temporal"));
        assert!(SEMANTIC_TOKEN_MODIFIERS.contains(&"definition"));
        assert!(!SEMANTIC_TOKEN_MODIFIERS.contains(&"static"));

        let modifiers = vec!["declaration".to_owned(), "temporal".to_owned()];
        let bits = semantic_token_modifier_bits(&modifiers);
        assert_eq!(bits, 1usize | (1usize << 30));
        assert!(bits <= i32::MAX as usize);
    }

    #[test]
    fn editor_metadata_exports_completion_items_and_semantic_legend() {
        let metadata = editor_metadata_json();
        assert_eq!(metadata["format"], LSP_EDITOR_METADATA_FORMAT);
        assert_eq!(
            metadata["semantic_token_legend"]["token_types"][0],
            SEMANTIC_TOKEN_TYPES[0]
        );
        assert_eq!(
            metadata["semantic_token_legend"]["token_modifiers"][0],
            SEMANTIC_TOKEN_MODIFIERS[0]
        );
        let completion_items = metadata["completion_items"]
            .as_array()
            .expect("editor completion items should be an array");
        assert!(completion_items
            .iter()
            .any(|completion| completion["label"] == "date"));
        assert!(
            !completion_items
                .iter()
                .any(|completion| completion["label"] == "datetime"),
            "unsupported datetime constructor must not be advertised"
        );
        assert!(completion_items
            .iter()
            .any(|completion| completion["label"] == "uniform"));
        let normal_completion = completion_items
            .iter()
            .find(|completion| completion["label"] == "normal")
            .expect("normal completion");
        assert!(normal_completion["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("samples?: Int")));
        assert!(!completion_items
            .iter()
            .any(|completion| completion["label"] == "normal(...)"));
        let file_completion = completion_items
            .iter()
            .find(|completion| completion["label"] == "file")
            .expect("file completion");
        assert!(file_completion["insert_snippet"]
            .as_str()
            .is_some_and(|snippet| snippet.contains("data/input.csv")));
        assert!(!completion_items
            .iter()
            .any(|completion| completion["label"] == "file(...)"));
        for alias in [
            "latin_hypercube",
            "latin-hypercube",
            "sample uniform",
            "sample latin_hypercube",
            "sample latin-hypercube",
        ] {
            assert!(
                !completion_items
                    .iter()
                    .any(|completion| completion["label"] == alias),
                "sampling compatibility alias {alias} must not be advertised"
            );
        }
        for alias in ["bias", "gain", "mu", "n", "sigma"] {
            assert!(
                !completion_items
                    .iter()
                    .any(|completion| completion["label"] == alias),
                "uncertainty compatibility alias {alias} must not be advertised globally"
            );
        }
        for label in ["eng.path", "eng.net", "eng.uncertainty", "eng.building"] {
            assert!(
                completion_items
                    .iter()
                    .any(|completion| completion["label"] == label),
                "public stdlib module {label} should be advertised"
            );
        }
        for label in ["eng.system", "eng.ml"] {
            assert!(
                !completion_items
                    .iter()
                    .any(|completion| completion["label"] == label),
                "planned/internal stdlib module {label} must not be advertised"
            );
        }
        let syntax_catalog = &metadata["syntax_catalog"];
        let builtin_signatures = syntax_catalog["builtin_function_signatures"]
            .as_array()
            .expect("syntax catalog builtin signatures should be an array");
        assert_eq!(
            syntax_catalog["builtin_function_signatures_count"].as_u64(),
            Some(builtin_signatures.len() as u64)
        );
        for label in [
            "file(path: String) -> FilePath",
            "uniform(lower: Quantity, upper: Quantity) -> SampleDistribution",
            "normal(mean: Quantity, std: Quantity, samples?: Int) -> Uncertain[Quantity]",
            "duration_above(series: TimeSeries[Time], threshold: Quantity) -> Duration [s]",
            "sqrt(value: DimensionlessNumber [1]) -> DimensionlessNumber [1]",
            "pNN(series: TimeSeries | Uncertain, axis?: TimeAxis) -> Quantity",
        ] {
            assert!(
                builtin_signatures
                    .iter()
                    .any(|signature| signature["label"] == label),
                "syntax catalog should expose builtin signature {label}"
            );
        }
        let duration_signature = builtin_signatures
            .iter()
            .find(|signature| signature["name"] == "duration_above")
            .expect("duration signature");
        assert_eq!(duration_signature["return_display_unit"], "s");
        assert_eq!(duration_signature["parameters"][1]["type"], "Quantity");
        let uniform_signatures = builtin_signatures
            .iter()
            .filter(|signature| signature["name"] == "uniform")
            .collect::<Vec<_>>();
        assert_eq!(uniform_signatures.len(), 2);
        assert!(uniform_signatures
            .iter()
            .any(|signature| signature["owner"] == "eng.sampling"));
        assert!(uniform_signatures
            .iter()
            .any(|signature| signature["owner"] == "eng.uncertainty"));
        assert_eq!(syntax_catalog["keywords"][0], COMPLETION_KEYWORDS[0]);
        assert_eq!(
            syntax_catalog["percentile_statistic_pattern"],
            PERCENTILE_STATISTIC_PATTERN
        );
        let syntax_keywords = syntax_catalog["keywords"]
            .as_array()
            .expect("syntax catalog keywords should be an array");
        for label in ["parity", "residuals"] {
            assert!(
                syntax_keywords.iter().any(|keyword| keyword == label),
                "syntax catalog should expose plot report keyword {label}"
            );
        }
        let workflow_status_literals = syntax_catalog["workflow_status_literals"]
            .as_array()
            .expect("syntax catalog workflow status literals should be an array");
        for label in ["partial", "missing", "empty"] {
            assert!(
                workflow_status_literals
                    .iter()
                    .any(|status_literal| status_literal == label),
                "syntax catalog should expose workflow status literal {label}"
            );
        }
        let syntax_constants = syntax_catalog["constants"]
            .as_array()
            .expect("syntax catalog constants should be an array");
        for label in [
            "monte_carlo",
            "source_linear_terms",
            "lhs",
            "latin_hypercube",
            "planned",
            "rendered",
            "collected",
        ] {
            assert!(
                syntax_constants.iter().any(|constant| constant == label),
                "syntax catalog should expose language constant {label}"
            );
        }
        let syntax_operator_words = syntax_catalog["operator_words"]
            .as_array()
            .expect("syntax catalog operator words should be an array");
        for label in ["between", "within", "matches"] {
            assert!(
                syntax_operator_words
                    .iter()
                    .any(|operator_word| operator_word == label),
                "syntax catalog should expose operator word {label}"
            );
        }
        let keyword_groups = &syntax_catalog["keyword_groups"];
        for (group, label) in [
            ("import", "use"),
            ("declaration", "schema"),
            ("block", "args"),
            ("modifier", "state"),
            ("report", "summarize"),
            ("validation", "coverage"),
            ("side_effect", "write"),
            ("external_boundary", "http"),
            ("solver", "solve"),
            ("workflow", "require_one"),
            ("workflow", "standard_text"),
        ] {
            assert!(
                keyword_groups[group]
                    .as_array()
                    .is_some_and(|labels| labels.iter().any(|item| item == label)),
                "syntax catalog should expose keyword group {group} label {label}"
            );
        }
        let workflow_builtin_groups = syntax_catalog["workflow_builtin_groups"]
            .as_object()
            .expect("syntax catalog workflow builtin groups should be an object");
        assert_eq!(
            workflow_builtin_groups.len(),
            EDITOR_WORKFLOW_BUILTIN_GROUPS.len()
        );
        let known_workflow_builtins = WORKFLOW_BUILTIN_KEYWORDS
            .iter()
            .copied()
            .chain(DIMENSIONLESS_MATH_FUNCTIONS.iter().copied())
            .chain(HYPHENATED_WORKFLOW_BUILTIN_KEYWORDS.iter().copied())
            .chain(EDITOR_LEGACY_WORKFLOW_BUILTIN_ALIASES.iter().copied())
            .collect::<BTreeSet<_>>();
        let mut grouped_workflow_builtins = BTreeSet::new();
        for (group, labels) in workflow_builtin_groups {
            let expected_modifier = match group.as_str() {
                "workflow_step" => "workflowStep",
                "deprecated" | "validation" | "external" | "path" | "temporal" | "model"
                | "uncertain" | "timeseries" | "solver" => group.as_str(),
                _ => panic!("unexpected workflow builtin group {group}"),
            };
            let labels = labels
                .as_array()
                .unwrap_or_else(|| panic!("workflow builtin group {group} should be an array"));
            assert!(
                !labels.is_empty(),
                "workflow builtin group {group} is empty"
            );
            for label in labels {
                let label = label.as_str().unwrap_or_else(|| {
                    panic!("workflow builtin group {group} has a non-string label")
                });
                assert!(
                    known_workflow_builtins.contains(label),
                    "workflow builtin group {group} exposes unknown label {label}"
                );
                assert!(
                    grouped_workflow_builtins.insert(label),
                    "workflow builtin label {label} appears in more than one role group"
                );
                assert!(
                    workflow_builtin_modifiers(label).contains(&expected_modifier),
                    "workflow builtin group {group} label {label} is missing semantic modifier {expected_modifier}"
                );
            }
        }
        assert!(
            !known_workflow_builtins.contains("datetime"),
            "unsupported lowercase datetime helper must not appear in editor builtin metadata"
        );
        assert!(
            syntax_catalog["workflow_builtins"]
                .as_array()
                .is_some_and(|labels| labels.iter().any(|label| label == "train")),
            "syntax catalog should expose workflow builtin labels"
        );
        assert!(
            syntax_catalog["hyphenated_workflow_builtins"]
                .as_array()
                .is_some_and(|labels| labels.iter().any(|label| label == "latin-hypercube")),
            "syntax catalog should expose hyphenated workflow builtin labels"
        );
        assert!(
            syntax_catalog["legacy_workflow_builtin_aliases"]
                .as_array()
                .is_some_and(
                    |labels| labels.iter().any(|label| label == "regression_table")
                        && labels.iter().any(|label| label == "ann")
                ),
            "syntax catalog should expose legacy workflow builtin aliases"
        );
        assert!(
            syntax_catalog["legacy_workflow_option_aliases"]
                .as_array()
                .is_some_and(|labels| ["fixture", "layers", "test_fraction", "x", "y"]
                    .iter()
                    .all(|alias| labels.iter().any(|label| label == alias))),
            "syntax catalog should expose legacy workflow option aliases"
        );
        let uncertainty_argument_aliases = syntax_catalog["uncertainty_argument_aliases"]
            .as_array()
            .expect("syntax catalog should expose uncertainty argument aliases");
        assert_eq!(
            uncertainty_argument_aliases.len(),
            UNCERTAINTY_ARGUMENT_ALIASES.len()
        );
        for expected in UNCERTAINTY_ARGUMENT_ALIASES {
            assert!(
                uncertainty_argument_aliases.iter().any(|item| {
                    item["alias"].as_str() == Some(expected.alias)
                        && item["canonical"].as_str() == Some(expected.canonical)
                        && item["calls"].as_array().is_some_and(|calls| {
                            expected
                                .calls
                                .iter()
                                .all(|call| calls.iter().any(|item| item.as_str() == Some(call)))
                        })
                }),
                "syntax catalog should expose uncertainty alias {} -> {}",
                expected.alias,
                expected.canonical
            );
        }
        assert!(
            syntax_catalog["workflow_options"]
                .as_array()
                .is_some_and(|options| options
                    .iter()
                    .any(|option| option["label"] == "offline_response")),
            "syntax catalog should expose with-block option labels"
        );
        assert!(
            syntax_catalog["workflow_options"]
                .as_array()
                .is_some_and(|options| options.iter().any(|option| option["label"] == "unit y")),
            "syntax catalog should expose plot axis with-option labels"
        );
        assert!(
            syntax_catalog["http_response_fields"]
                .as_array()
                .is_some_and(|fields| fields
                    .iter()
                    .any(|field| field["label"] == "response_source")),
            "syntax catalog should expose HTTP response source field label"
        );
        assert!(
            syntax_catalog["http_response_fields"]
                .as_array()
                .is_some_and(|fields| fields
                    .iter()
                    .any(|field| field["label"] == "url_with_query")),
            "syntax catalog should expose HTTP response field labels"
        );
        assert!(
            syntax_catalog["coverage_result_fields"]
                .as_array()
                .is_some_and(|fields| fields.iter().any(|field| field["label"] == "actual_count")),
            "syntax catalog should expose coverage result field labels"
        );
        assert!(
            syntax_catalog["coverage_result_fields"]
                .as_array()
                .is_some_and(|fields| fields.iter().any(|field| field["label"] == "max_gap_hours")),
            "syntax catalog should expose coverage gap field labels"
        );
        assert!(
            syntax_catalog["time_alignment_result_fields"]
                .as_array()
                .is_some_and(|fields| fields
                    .iter()
                    .any(|field| { field["label"] == "materialization_status" })),
            "syntax catalog should expose TimeSeries alignment result fields"
        );
        assert!(
            syntax_catalog["time_alignment_result_fields"]
                .as_array()
                .is_some_and(|fields| fields.iter().any(|field| field["label"] == "output_count")),
            "syntax catalog should expose materialized TimeSeries output counts"
        );
        assert!(
            syntax_catalog["http_response_fields"]
                .as_array()
                .is_some_and(|fields| fields.iter().all(|field| field["label"] != "status")),
            "syntax catalog should not expose response.status as a completion field"
        );
        assert!(
            syntax_catalog["table_fields"]
                .as_array()
                .is_some_and(|fields| fields.iter().any(|field| field["label"] == "rows")),
            "syntax catalog should expose generic table field labels"
        );
        assert!(
            syntax_catalog["sample_table_fields"]
                .as_array()
                .is_some_and(|fields| fields.iter().any(|field| field["label"] == "sample_count")),
            "syntax catalog should expose sample table field labels"
        );
        assert!(
            syntax_catalog["sample_table_fields"]
                .as_array()
                .is_some_and(|fields| fields.iter().any(|field| field["label"] == "row_preview")),
            "syntax catalog should expose sample row preview field"
        );
        assert!(
            syntax_catalog["case_table_fields"]
                .as_array()
                .is_some_and(|fields| fields.iter().any(|field| field["label"] == "pending_count")),
            "syntax catalog should expose case table field labels"
        );
        assert!(
            syntax_catalog["case_output_table_fields"]
                .as_array()
                .is_some_and(|fields| fields
                    .iter()
                    .any(|field| field["label"] == "expected_count")),
            "syntax catalog should expose expected case output table field labels"
        );
        let case_output_fields = syntax_catalog["case_output_table_fields"]
            .as_array()
            .expect("syntax catalog should expose case output table fields");
        assert!(
            case_output_fields
                .iter()
                .any(|field| field["label"] == "rendered_count"),
            "syntax catalog should expose case output table field labels"
        );
        assert!(
            !case_output_fields
                .iter()
                .any(|field| field["label"] == "planned_count"),
            "syntax catalog should hide compatibility alias planned_count from editor suggestions"
        );
        assert!(
            syntax_catalog["case_run_result_table_fields"]
                .as_array()
                .is_some_and(|fields| fields
                    .iter()
                    .any(|field| field["label"] == "succeeded_count")),
            "syntax catalog should expose native case run result fields"
        );
        assert!(
            syntax_catalog["case_result_collection_table_fields"]
                .as_array()
                .is_some_and(|fields| fields
                    .iter()
                    .any(|field| field["label"] == "collected_count")),
            "syntax catalog should expose case result collection table field labels"
        );
        assert!(
            syntax_catalog["model_fields"]
                .as_array()
                .is_some_and(|fields| {
                    fields.iter().any(|field| field["label"] == "rmse")
                        && fields.iter().any(|field| field["label"] == "declared_seed")
                        && fields
                            .iter()
                            .any(|field| field["label"] == "split_strategy")
                        && fields.iter().any(|field| field["label"] == "split_seed")
                        && fields
                            .iter()
                            .any(|field| field["label"] == "evaluation_source")
                        && fields
                            .iter()
                            .any(|field| field["label"] == "evaluation_data_hash")
                }),
            "syntax catalog should expose model field labels"
        );
        assert!(
            syntax_catalog["prediction_table_fields"]
                .as_array()
                .is_some_and(|fields| fields.iter().any(|field| field["label"] == "output_column")),
            "syntax catalog should expose prediction table field labels"
        );
        assert!(
            syntax_catalog["units"]
                .as_array()
                .is_some_and(|units| units.iter().any(|unit| unit["label"] == "kW")),
            "syntax catalog should expose compiler unit labels"
        );
        let compiler_units = syntax_catalog["units"]
            .as_array()
            .expect("compiler unit catalog")
            .iter()
            .filter_map(|unit| unit["label"].as_str())
            .collect::<BTreeSet<_>>();
        let legacy_unit_aliases = syntax_catalog["legacy_unit_aliases"]
            .as_array()
            .expect("legacy unit aliases")
            .iter()
            .filter_map(Value::as_str)
            .collect::<BTreeSet<_>>();
        assert!(legacy_unit_aliases.contains("kJ"));
        assert!(
            compiler_units.is_disjoint(&legacy_unit_aliases),
            "editor legacy unit aliases must not duplicate compiler-owned units"
        );

        let completions = metadata["completion_items"]
            .as_array()
            .expect("editor completion items should be an array");
        assert_eq!(
            metadata["completion_items_count"].as_u64(),
            Some(completions.len() as u64)
        );
        assert!(metadata.get("completion_seed").is_none());
        assert!(metadata.get("completion_seed_count").is_none());
        for (label, kind) in [
            ("records", "keyword"),
            ("top workflow", "snippet"),
            ("args block", "snippet"),
            ("schema csv", "snippet"),
            ("test block", "snippet"),
            ("expect table", "snippet"),
            ("promote csv", "snippet"),
            ("plot line", "snippet"),
            ("log info", "snippet"),
            ("promote json records", "stdlib"),
            ("check coverage", "stdlib"),
            ("fill missing", "stdlib"),
            ("http get", "stdlib"),
            ("http post", "stdlib"),
            ("sample random", "stdlib"),
            ("sample lhs", "stdlib"),
            ("open sqlite", "stdlib"),
            ("write sqlite", "stdlib"),
            ("write standard_text", "stdlib"),
            ("export summary to csv", "stdlib"),
            ("materialize cases", "stdlib"),
            ("apply cases", "stdlib"),
            ("apply run_case", "stdlib"),
            ("collect results", "stdlib"),
            ("train regression", "function"),
            ("predict model using", "stdlib"),
            ("read json", "stdlib"),
            ("eng.table", "stdlib"),
            ("HeatRate", "class"),
            ("StateVector[T]", "class"),
            ("LinearOperator[From -> To]", "class"),
            ("kW", "unit"),
            ("output", "property"),
            ("inputs", "property"),
            ("index", "keyword"),
            ("split", "property"),
        ] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion["label"] == label && completion["kind"] == kind),
                "editor metadata should include completion {label} as {kind}"
            );
        }
        let top_workflow_completion = completions
            .iter()
            .find(|completion| completion["label"] == "top workflow")
            .expect("editor metadata should include top workflow completion");
        assert_eq!(top_workflow_completion["lsp_kind"], 15);
        assert_eq!(
            top_workflow_completion["insert_snippet"],
            "args {\n    ${1:input}: CsvFile = file(\"${2:data/sensor.csv}\")\n}\n\n${3:Q}: HeatRate [kW] = ${4:1 kW}\nprint \"${5:case ready}\"\nlog info \"${6:Q = {Q: .2 kW}}\"\n\nreport {\n    show ${3:Q}\n}"
        );
        let schema_csv_completion = completions
            .iter()
            .find(|completion| completion["label"] == "schema csv")
            .expect("editor metadata should include schema csv completion");
        assert_eq!(schema_csv_completion["lsp_kind"], 15);
        assert_eq!(
            schema_csv_completion["insert_snippet"],
            "schema ${1:Sensor} {\n    ${2:time}: DateTime [iso8601]\n    ${3:T_supply}: AbsoluteTemperature [degC]\n    ${4:heat}: HeatRate [kW]\n}"
        );
        let expect_table_completion = completions
            .iter()
            .find(|completion| completion["label"] == "expect table")
            .expect("editor metadata should include table expectation completion");
        assert_eq!(expect_table_completion["lsp_kind"], 15);
        assert_eq!(
            expect_table_completion["insert_snippet"],
            "expect ${1:table} {\n    ${2:time} is continuous with { step = ${3:1 h} }\n    ${4:value} between ${5:0 kW} and ${6:10 kW}\n}"
        );
        let http_get_completion = completions
            .iter()
            .find(|completion| completion["label"] == "http get")
            .expect("editor metadata should include http get completion");
        assert_eq!(http_get_completion["lsp_kind"], 9);
        assert_eq!(
            http_get_completion["insert_snippet"],
            "http get ${1:args.api_url}\nwith {\n    query = {\n        ${2:station} = ${3:args.station_id}\n    }\n    offline_response = file(\"${4:data/response.json}\")\n    expected_sha256 = \"${5:sha256}\"\n    retry = ${6:2}\n    timeout = ${7:30 s}\n    body_size_limit = ${8:2 MB}\n    cache = true\n    cache_key = [\"${9:http}\", ${10:args.year}]\n}"
        );
        let write_sqlite_completion = completions
            .iter()
            .find(|completion| completion["label"] == "write sqlite")
            .expect("editor metadata should include write sqlite completion");
        assert_eq!(
            write_sqlite_completion["insert_snippet"],
            "${1:db} = open sqlite ${2:args.database_target}\nwrite ${3:predictions} to ${1:db}.table(\"${4:predictions}\")\nwith {\n    mode = ${5:replace}\n    transaction = commit\n}"
        );
        let sample_random_completion = completions
            .iter()
            .find(|completion| completion["label"] == "sample random")
            .expect("editor metadata should include sample random completion");
        assert_eq!(sample_random_completion["lsp_kind"], 9);
        assert_eq!(
            sample_random_completion["insert_snippet"],
            "sample random\nwith {\n    count = ${1:8}\n    seed = ${2:42}\n    ${3:parameter} = uniform(${4:0.0}, ${5:1.0})\n}"
        );
        let check_coverage_completion = completions
            .iter()
            .find(|completion| completion["label"] == "check coverage")
            .expect("editor metadata should include check coverage completion");
        assert_eq!(
            check_coverage_completion["insert_snippet"],
            "check coverage ${1:weather}.${2:time}\nwith {\n    expected_step = ${3:1 h}\n}"
        );
        let fill_missing_completion = completions
            .iter()
            .find(|completion| completion["label"] == "fill missing")
            .expect("editor metadata should include fill missing completion");
        assert_eq!(
            fill_missing_completion["insert_snippet"],
            "${1:filled} = fill missing ${2:weather}.${3:value}\nwith {\n    method = interpolate\n    expected_step = ${4:1 h}\n    max_gap = ${5:3 h}\n}"
        );
        let train_regression_completion = completions
            .iter()
            .find(|completion| completion["label"] == "train regression")
            .expect("editor metadata should include train regression completion");
        assert_eq!(
            train_regression_completion["insert_snippet"],
            "train regression ${1:training_results}\nwith {\n    target = ${2:annual_electricity}\n    features = [${3:cooling_cop}]\n    test = ${4:0.25}\n    seed = ${5:7}\n}"
        );
        let apply_cases_completion = completions
            .iter()
            .find(|completion| completion["label"] == "apply cases")
            .expect("editor metadata should include apply cases completion");
        assert_eq!(
            apply_cases_completion["insert_snippet"],
            "apply ${1:case_input_template} over ${2:cases}\nwith {\n    template = file(\"${3:model/native_case_template.txt}\")\n    output = \"{case_dir}/${4:input.txt}\"\n    missing = error\n    overwrite = true\n}"
        );
        let apply_run_case_completion = completions
            .iter()
            .find(|completion| completion["label"] == "apply run_case")
            .expect("editor metadata should include native case run completion");
        assert_eq!(
            apply_run_case_completion["insert_snippet"],
            "apply run_case over ${1:case_inputs}\nwith {\n    results = {\n        ${2:annual_energy} = ${3:load * 1 kWh}\n    }\n    result = \"{case_dir}/result.json\"\n    manifest = \"{case_dir}/case_run_manifest.json\"\n    on_error = fail\n    resume = true\n    overwrite = true\n    scheduler = parallel\n    workers = ${4:4}\n}"
        );
        assert_eq!(
            apply_run_case_completion["detail"],
            "eng.case execute typed case results with verified resume and cache replay"
        );
        let resume_completion = completions
            .iter()
            .find(|completion| completion["label"] == "resume")
            .expect("editor metadata should include resume option completion");
        assert_eq!(
            resume_completion["detail"],
            "Reuse hash-verified case outputs or replay the local result cache"
        );
        let read_json_completion = completions
            .iter()
            .find(|completion| completion["label"] == "read json")
            .expect("editor metadata should include read json completion");
        assert_eq!(read_json_completion["insert"], "read json args.config");
        assert_eq!(
            read_json_completion["insert_snippet"],
            "read json ${1:args.config}"
        );
        let linear_operator_completion = completions
            .iter()
            .find(|completion| completion["label"] == "LinearOperator[From -> To]")
            .expect("editor metadata should include LinearOperator completion");
        assert_eq!(
            linear_operator_completion["insert_snippet"],
            "LinearOperator[${1:From} -> ${2:To}]"
        );
        let offline_response_completion = completions
            .iter()
            .find(|completion| completion["label"] == "offline_response")
            .expect("editor metadata should include offline_response option completion");
        assert_eq!(
            offline_response_completion["detail"],
            "Pinned offline HTTP response used instead of live network"
        );
        assert!(
            !completions
                .iter()
                .any(|completion| completion["label"] == "fixture"),
            "editor completion items should not suggest legacy fixture option; use offline_response"
        );
        for legacy_model_completion in ["regression_table", "train_regression", "ann"] {
            assert!(
                !completions
                    .iter()
                    .any(|completion| completion["label"] == legacy_model_completion),
                "editor completion items should not suggest legacy model completion {legacy_model_completion}"
            );
        }
        assert!(
            completions
                .iter()
                .any(|completion| completion["label"] == "mlp"),
            "editor completion items should suggest canonical mlp"
        );
        assert!(
            !completions
                .iter()
                .any(|completion| completion["label"] == "fill_missing"),
            "editor completion items should suggest the public `fill missing` phrase, not the internal fill_missing spelling"
        );
        let net_completion = completions
            .iter()
            .find(|completion| completion["label"] == "eng.net")
            .expect("editor metadata should include eng.net module completion");
        assert!(
            net_completion["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains("pinned offline/cache HTTP")),
            "eng.net completion detail should describe pinned offline/cache HTTP, got {}",
            net_completion["detail"]
        );
        let cache_completion = completions
            .iter()
            .find(|completion| completion["label"] == "eng.cache")
            .expect("editor metadata should include eng.cache module completion");
        assert!(
            cache_completion["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains("pinned network response")),
            "eng.cache completion detail should describe pinned network response replay, got {}",
            cache_completion["detail"]
        );
        assert!(
            cache_completion["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains("verified native case-result cache")),
            "eng.cache completion detail should describe verified native case-result cache replay, got {}",
            cache_completion["detail"]
        );
        assert!(
            cache_completion["detail"].as_str().is_some_and(
                |detail| !detail.contains("broader") && !detail.contains("remains planned")
            ),
            "eng.cache completion detail should hide planned-scope tail, got {}",
            cache_completion["detail"]
        );
        let case_completion = completions
            .iter()
            .find(|completion| completion["label"] == "eng.case")
            .expect("editor metadata should include eng.case module completion");
        assert!(
            case_completion["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains("verified local result-cache replay")),
            "eng.case completion detail should describe verified local result-cache replay, got {}",
            case_completion["detail"]
        );
    }

    #[test]
    fn lsp_keyword_completions_cover_compiler_lexer_keywords() {
        let root = repo_root_for_tests();
        let lexer_source = std::fs::read_to_string(
            root.join("crates")
                .join("eng_compiler")
                .join("src")
                .join("lexer.rs"),
        )
        .expect("compiler lexer source should be readable");
        let lexer_keywords = lexer_source
            .lines()
            .filter_map(|line| {
                let rest = line.trim().strip_prefix('"')?;
                let (keyword, tail) = rest.split_once('"')?;
                tail.trim_start()
                    .starts_with("=> Some(Keyword::")
                    .then_some(keyword.to_owned())
            })
            .collect::<BTreeSet<_>>();
        assert!(
            lexer_keywords.len() > 40,
            "compiler lexer keyword scan should find public keywords"
        );

        let completion_keywords = COMPLETION_KEYWORDS.iter().copied().collect::<BTreeSet<_>>();
        let missing = lexer_keywords
            .iter()
            .filter(|keyword| !completion_keywords.contains(keyword.as_str()))
            .cloned()
            .collect::<Vec<_>>();

        assert!(
            missing.is_empty(),
            "compiler lexer keywords missing from LSP keyword completions: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn lsp_keyword_completions_cover_textmate_keyword_fallback_words() {
        let root = repo_root_for_tests();
        let grammar = read_json_file(
            &root
                .join("tools")
                .join("vscode-englang")
                .join("syntaxes")
                .join("eng.tmLanguage.json"),
        );
        let mut textmate_words = BTreeSet::new();
        collect_textmate_keyword_words(&grammar, &mut textmate_words);

        let completion_keywords = COMPLETION_KEYWORDS.iter().copied().collect::<BTreeSet<_>>();
        let missing = textmate_words
            .iter()
            .filter(|word| !completion_keywords.contains(word.as_str()))
            .cloned()
            .collect::<Vec<_>>();

        assert!(
            missing.is_empty(),
            "TextMate keyword fallback words missing from LSP keyword completions: {}",
            missing.join(", ")
        );
    }

    #[test]
    fn vscode_semantic_scope_mappings_cover_lsp_legend_selectors() {
        let root = repo_root_for_tests();
        let package = read_json_file(
            &root
                .join("tools")
                .join("vscode-englang")
                .join("package.json"),
        );
        let scope_keys = package_semantic_scope_keys(&package);

        let missing_token_types = SEMANTIC_TOKEN_TYPES
            .iter()
            .filter(|token_type| !scope_keys.contains(**token_type))
            .copied()
            .collect::<Vec<_>>();
        assert!(
            missing_token_types.is_empty(),
            "VS Code semanticTokenScopes missing base mappings for LSP token types: {}",
            missing_token_types.join(", ")
        );

        let missing_modifiers = SEMANTIC_TOKEN_MODIFIERS
            .iter()
            .filter(|modifier| {
                let suffix = format!(".{modifier}");
                !scope_keys
                    .iter()
                    .any(|selector| selector.ends_with(&suffix))
            })
            .copied()
            .collect::<Vec<_>>();
        assert!(
            missing_modifiers.is_empty(),
            "VS Code semanticTokenScopes missing fallback mappings for LSP modifiers: {}",
            missing_modifiers.join(", ")
        );

        let mut unknown_selectors = Vec::new();
        for selector in &scope_keys {
            if let Some((token_type, modifier)) = selector.split_once('.') {
                if !SEMANTIC_TOKEN_TYPES.contains(&token_type)
                    || !SEMANTIC_TOKEN_MODIFIERS.contains(&modifier)
                {
                    unknown_selectors.push(*selector);
                }
            } else if !SEMANTIC_TOKEN_TYPES.contains(selector) {
                unknown_selectors.push(*selector);
            }
        }
        assert!(
            unknown_selectors.is_empty(),
            "VS Code semanticTokenScopes contains selectors outside the LSP legend: {}",
            unknown_selectors.join(", ")
        );
    }

    #[test]
    fn vscode_scope_mapping_covers_fixture_semantic_token_pairs() {
        let root = repo_root_for_tests();
        let package = read_json_file(
            &root
                .join("tools")
                .join("vscode-englang")
                .join("package.json"),
        );
        let scope_keys = package_semantic_scope_keys(&package);
        let fixture_dir = root
            .join("tools")
            .join("vscode-englang")
            .join("test")
            .join("grammar-fixtures");
        let mut fixtures = std::fs::read_dir(&fixture_dir)
            .unwrap_or_else(|error| {
                panic!(
                    "failed to read grammar fixture dir {}: {error}",
                    fixture_dir.display()
                )
            })
            .map(|entry| {
                entry
                    .expect("grammar fixture entry should be readable")
                    .path()
            })
            .filter(|path| path.extension().is_some_and(|extension| extension == "eng"))
            .collect::<Vec<_>>();
        fixtures.sort();

        let mut missing = BTreeSet::new();
        for fixture in fixtures {
            let source = std::fs::read_to_string(&fixture).unwrap_or_else(|error| {
                panic!(
                    "failed to read grammar fixture {}: {error}",
                    fixture.display()
                )
            });
            let snapshot = snapshot_for_source(&fixture, &source);
            let fixture_name = fixture
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("<fixture>");
            for token in &snapshot.semantic_tokens.tokens {
                if token.modifiers.is_empty() {
                    if !scope_keys.contains(token.token_type.as_str()) {
                        missing.insert(format!("{fixture_name}: {}", token.token_type));
                    }
                } else {
                    for modifier in &token.modifiers {
                        let scope_key = format!("{}.{}", token.token_type, modifier);
                        if !scope_keys.contains(scope_key.as_str()) {
                            missing.insert(format!("{fixture_name}: {scope_key}"));
                        }
                    }
                }
            }
        }

        assert!(
            missing.is_empty(),
            "VS Code semanticTokenScopes missing fallback mappings for fixture token pairs: {}",
            missing.into_iter().collect::<Vec<_>>().join(", ")
        );
    }

    #[test]
    fn vscode_segmented_path_scope_mappings_preserve_base_roles() {
        let root = repo_root_for_tests();
        let package = read_json_file(
            &root
                .join("tools")
                .join("vscode-englang")
                .join("package.json"),
        );
        let required: &[(&str, &[&str])] = &[
            (
                "namespace.riskMedium",
                &["markup.warning.englang", "support.namespace.module.englang"],
            ),
            (
                "parameter.riskMedium",
                &[
                    "markup.warning.englang",
                    "variable.parameter.function.englang",
                    "variable.parameter.property.englang",
                ],
            ),
            (
                "function.riskMedium",
                &[
                    "markup.warning.englang",
                    "entity.name.function.call.englang",
                    "entity.name.function.englang",
                ],
            ),
            (
                "parameter.model",
                &[
                    "entity.name.function.englang",
                    "variable.parameter.property.englang",
                ],
            ),
        ];

        for (selector, fallback_scopes) in required {
            let scopes = package_semantic_scope_values(&package, selector);
            for fallback_scope in *fallback_scopes {
                assert!(
                    scopes.contains(fallback_scope),
                    "semantic token scope mapping {selector} should include fallback {fallback_scope}"
                );
            }
        }
    }

    #[test]
    fn vscode_type_semantic_scope_mappings_cover_collection_fallbacks() {
        let root = repo_root_for_tests();
        let package = read_json_file(
            &root
                .join("tools")
                .join("vscode-englang")
                .join("package.json"),
        );
        let required: &[(&str, &[&str])] = &[
            (
                "type",
                &[
                    "support.type.englang",
                    "meta.type.generic.englang",
                    "meta.type.array-suffix.englang",
                    "variable.parameter.type.englang",
                ],
            ),
            (
                "type.quantity",
                &[
                    "support.type.englang",
                    "meta.type.generic.englang",
                    "meta.type.array-suffix.englang",
                    "variable.parameter.type.englang",
                ],
            ),
        ];

        for (selector, fallback_scopes) in required {
            let scopes = package_semantic_scope_values(&package, selector);
            for fallback_scope in *fallback_scopes {
                assert!(
                    scopes.contains(fallback_scope),
                    "semantic token scope mapping {selector} should include fallback {fallback_scope}"
                );
            }
        }
    }

    #[test]
    fn vscode_keyword_semantic_scope_mappings_cover_clause_fallbacks() {
        let root = repo_root_for_tests();
        let package = read_json_file(
            &root
                .join("tools")
                .join("vscode-englang")
                .join("package.json"),
        );
        let required: &[(&str, &[&str])] = &[
            (
                "keyword.defaultLibrary",
                &[
                    "keyword.control.workflow.englang",
                    "keyword.operator.word.englang",
                    "keyword.control.validation.englang",
                    "keyword.control.report.englang",
                    "keyword.control.solver.englang",
                    "constant.language.englang",
                ],
            ),
            (
                "keyword.workflowStep",
                &[
                    "keyword.control.workflow.englang",
                    "keyword.operator.word.englang",
                    "keyword.control.validation.englang",
                    "constant.language.englang",
                    "support.function.builtin.englang",
                ],
            ),
            (
                "keyword.model",
                &[
                    "support.function.builtin.englang",
                    "keyword.control.workflow.englang",
                    "keyword.operator.word.englang",
                    "constant.language.englang",
                ],
            ),
            (
                "keyword.timeseries",
                &[
                    "keyword.control.workflow.englang",
                    "keyword.control.validation.englang",
                    "keyword.operator.word.englang",
                ],
            ),
            (
                "keyword.validation",
                &[
                    "keyword.control.validation.englang",
                    "keyword.operator.word.englang",
                    "constant.language.englang",
                ],
            ),
            (
                "keyword.external",
                &[
                    "keyword.control.external-boundary.englang",
                    "keyword.operator.word.englang",
                ],
            ),
            (
                "keyword.sideEffect",
                &[
                    "keyword.control.side-effect.englang",
                    "keyword.operator.word.englang",
                ],
            ),
            (
                "keyword.cache",
                &[
                    "keyword.control.workflow.englang",
                    "keyword.operator.word.englang",
                    "constant.language.englang",
                ],
            ),
            (
                "keyword.db",
                &[
                    "keyword.control.external-boundary.englang",
                    "keyword.operator.word.englang",
                    "constant.language.englang",
                ],
            ),
            (
                "function.deprecated",
                &[
                    "keyword.control.deprecated.englang",
                    "entity.name.function.call.englang",
                ],
            ),
        ];

        for (selector, fallback_scopes) in required {
            let scopes = package_semantic_scope_values(&package, selector);
            for fallback_scope in *fallback_scopes {
                assert!(
                    scopes.contains(fallback_scope),
                    "semantic token scope mapping {selector} should include fallback {fallback_scope}"
                );
            }
        }
    }

    #[test]
    fn diagnostic_json_uses_source_token_ranges() {
        let source = "schema SensorData {\n    m_dot = 1 kg/s\n}\n";
        let snapshot = snapshot_for_source(Path::new("schema.eng"), source);
        let json = snapshot_json(&snapshot);
        let diagnostic = json["diagnostics"]
            .as_array()
            .and_then(|diagnostics| {
                diagnostics
                    .iter()
                    .find(|diagnostic| diagnostic["code"] == "E-PUBLIC-ANNOTATION-001")
            })
            .expect("schema annotation diagnostic");
        let line = source.lines().nth(1).expect("schema column line");
        let equals_character = line.find('=').expect("assignment operator");

        assert_eq!(diagnostic["range"]["start"]["line"].as_u64(), Some(1));
        assert_eq!(
            diagnostic["range"]["start"]["character"].as_u64(),
            Some(equals_character as u64)
        );
        assert_eq!(
            diagnostic["range"]["end"]["character"].as_u64(),
            Some((equals_character + 1) as u64)
        );
    }

    #[test]
    fn diagnostic_json_prefers_compiler_spans_and_converts_them_to_utf16() {
        let source = concat!(
            "samples = sample lhs\n",
            "with { bogus = \"😀\"; count = 0; seed = 42; x = uniform(0, 1) }\n",
        );
        let snapshot = snapshot_for_source(Path::new("sampling.eng"), source);
        let json = snapshot_json(&snapshot);
        let diagnostic = json["diagnostics"]
            .as_array()
            .and_then(|diagnostics| {
                diagnostics
                    .iter()
                    .find(|diagnostic| diagnostic["code"] == "E-SAMPLING-COUNT-INVALID")
            })
            .expect("sample count diagnostic");
        let line = source.lines().nth(1).expect("inline with line");
        let value_start_byte = line.find("count = 0").expect("count option") + "count = ".len();
        let value_start_utf16 = utf16_len(&line[..value_start_byte]);

        assert_ne!(value_start_byte, value_start_utf16);
        assert_eq!(diagnostic["range"]["start"]["line"].as_u64(), Some(1));
        assert_eq!(
            diagnostic["range"]["start"]["character"].as_u64(),
            Some(value_start_utf16 as u64)
        );
        assert_eq!(
            diagnostic["range"]["end"]["character"].as_u64(),
            Some((value_start_utf16 + 1) as u64)
        );
    }

    #[test]
    fn validation_comparison_diagnostics_use_compiler_owned_ranges() {
        let direct = concat!(
            "note = \"😀 Q validate Q\"\r\n",
            "Q = normal(mean=5 kW, std=0.8 kW, samples=31)\r\n",
            "validate 10 kW < Q # Q\r\n",
        );
        let percentile = concat!(
            "note = \"😀 10 m p95(Q)\"\r\n",
            "Q = normal(mean=5 kW, std=0.8 kW, samples=31)\r\n",
            "validate p95(Q) < 10 m # 10 m\r\n",
        );
        let probability = concat!(
            "note = \"😀 probability(5 kW < 10 kW)\"\r\n",
            "validate probability(5 kW < 10 kW) > 0.95 # probability\r\n",
        );
        let generic_unit = concat!(
            "note = \"😀 2 s validate\"\r\n",
            "validate 1 m < 2 s # 2 s\r\n",
        );

        assert_first_diagnostic_underlines(direct, "E-UNC-DIRECT-COMPARE", "Q");
        assert_first_diagnostic_underlines(percentile, "E-UNC-PERCENTILE-UNIT-MISMATCH", "10 m");
        assert_first_diagnostic_underlines(
            probability,
            "E-UNC-PROBABILITY-EXPR-INVALID",
            "probability(5 kW < 10 kW)",
        );
        assert_first_diagnostic_underlines(generic_unit, "E-VALIDATE-UNIT-001", "2 s");
    }

    #[test]
    fn command_and_assert_symbols_use_compiler_owned_spans() {
        let source = concat!(
            "note = \"😀 integrate Q over Time Q >\"\r\n",
            "Q: TimeSeries[Time] of HeatRate [kW] = 5 kW\r\n",
            "E = integrate Q over Time # Q over Time\r\n",
            "test \"operator\" {\r\n",
            "    assert 2 kW > 1 kW # >\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("command_source_spans.eng"), source);
        let command_line = source.lines().nth(2).expect("command line");
        let target_start = command_line.find("Q over").expect("command target");
        let over_start = command_line.find("over").expect("over clause");

        let target_tokens = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .filter(|token| {
                token.line == 2
                    && token.start == utf16_len(&command_line[..target_start])
                    && token.length == utf16_len("Q")
            })
            .collect::<Vec<_>>();
        assert_eq!(target_tokens.len(), 1, "{target_tokens:#?}");
        assert!(target_tokens[0]
            .modifiers
            .iter()
            .any(|modifier| modifier == "timeseries"));
        let over_tokens = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .filter(|token| {
                token.line == 2
                    && token.start == utf16_len(&command_line[..over_start])
                    && token.length == utf16_len("over")
            })
            .collect::<Vec<_>>();
        assert_eq!(over_tokens.len(), 1, "{over_tokens:#?}");
        assert_eq!(over_tokens[0].token_type, "keyword");

        let command_symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "integrate Q")
            .expect("command document symbol");
        assert_eq!(command_symbol.selection_line, 2);
        assert_eq!(
            command_symbol.selection_character,
            utf16_len(&command_line[..target_start])
        );
        assert_eq!(command_symbol.selection_end_line, 2);
        assert_eq!(
            command_symbol.selection_end_character,
            utf16_len(&command_line[..target_start]) + utf16_len("Q")
        );
        let test_symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "operator")
            .expect("test document symbol");
        assert_eq!(
            document_symbol_selection_text(source, test_symbol),
            Some("operator")
        );
        let assert_symbol = test_symbol
            .children
            .iter()
            .find(|symbol| symbol.name == "assert")
            .expect("assert document symbol");
        let assert_line = source.lines().nth(4).expect("assert line");
        assert_eq!(assert_symbol.selection_line, 4);
        assert_eq!(
            assert_symbol.selection_character,
            utf16_len(&assert_line[..assert_line.find('>').expect("assert operator")])
        );
        assert_eq!(assert_symbol.selection_end_line, 4);
        assert_eq!(
            assert_symbol.selection_end_character,
            assert_symbol.selection_character + utf16_len(">")
        );
        assert_eq!(
            document_symbol_selection_text(source, assert_symbol),
            Some(">")
        );
        assert_no_semantic_token_overlaps(&snapshot, "command_source_spans.eng");
    }

    #[test]
    fn outline_symbols_preserve_exact_utf16_selection_ends_for_synthetic_names() {
        let source = concat!(
            "note = \"\u{1f600} repeated rows filtered response\"\r\n",
            "schema Repeated {\r\n",
            "    repeated: String\r\n",
            "}\r\n",
            "args {\r\n",
            "    repeated: String = \"\u{1f600} repeated\"\r\n",
            "}\r\n",
            "rows = promote csv \"missing.csv\" as Repeated\r\n",
            "filtered = filter rows\r\n",
            "where {\r\n",
            "    repeated == \"repeated\"\r\n",
            "}\r\n",
            "response = http get url(\"https://example.org/repeated\")\r\n",
            "with {\r\n",
            "    retry = 1\r\n",
            "}\r\n",
            "test \"\u{1f600} repeated\" {\r\n",
            "    assert \"\u{1f600} repeated\" == \"\u{1f600} repeated\"\r\n",
            "    golden \"repeated.csv\" matches file(\"repeated.csv\")\r\n",
            "}\r\n",
            "expect response {\r\n",
            "    repeated is monotonic\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("outline_exact_spans.eng"), source);
        let mut symbols = Vec::new();
        flatten_document_symbols(&snapshot.document_symbols, &mut symbols);

        for (name, detail, expected) in [
            ("Repeated", "schema", "Repeated"),
            ("Args", "args", "args"),
            ("rows", "csv as Repeated", "rows"),
            ("filtered", "table transform", "filtered"),
            ("response", "http get", "response"),
            ("\u{1f600} repeated", "test", "\u{1f600} repeated"),
            (
                "assert",
                "\"\u{1f600} repeated\" == \"\u{1f600} repeated\"",
                "==",
            ),
            ("repeated.csv", "golden", "repeated.csv"),
            ("response.expectations", "expect response", "expect"),
            ("repeated", "monotonic", "repeated"),
        ] {
            let symbol = symbols
                .iter()
                .copied()
                .find(|symbol| symbol.name == name && symbol.detail == detail)
                .unwrap_or_else(|| panic!("missing Outline symbol {name:?} ({detail})"));
            assert_eq!(
                document_symbol_selection_text(source, symbol),
                Some(expected),
                "wrong selection for {name:?} ({detail})"
            );
        }

        for detail in ["where", "with"] {
            let symbol = symbols
                .iter()
                .copied()
                .find(|symbol| symbol.detail == detail)
                .unwrap_or_else(|| panic!("missing synthetic {detail} Outline symbol"));
            assert_eq!(document_symbol_selection_text(source, symbol), Some(detail));
        }

        let assertion = symbols
            .iter()
            .copied()
            .find(|symbol| symbol.name == "assert")
            .expect("assert Outline symbol");
        let assertion_json = document_symbol_json(assertion);
        assert_eq!(
            assertion_json["selectionRange"]["end"]["line"].as_u64(),
            Some(assertion.selection_end_line as u64)
        );
        assert_eq!(
            assertion_json["selectionRange"]["end"]["character"].as_u64(),
            Some(assertion.selection_end_character as u64)
        );
    }

    #[test]
    fn outline_selection_ranges_are_valid_across_source_corpus() {
        let repo_root = repo_root_for_tests();
        let mut files = BTreeSet::new();
        for relative in [
            "examples",
            "tests/diagnostics",
            "tools/vscode-englang/test/grammar-fixtures",
        ] {
            files.extend(eng_files_under(&repo_root.join(relative)));
        }
        let source_count = files.len();
        let mut symbol_count = 0usize;
        let mut invalid = Vec::new();

        for path in files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let snapshot = snapshot_for_source(&path, &source);
            let mut symbols = Vec::new();
            flatten_document_symbols(&snapshot.document_symbols, &mut symbols);
            for symbol in symbols {
                symbol_count += 1;
                let range_start = (symbol.line, symbol.character);
                let range_end = (symbol.end_line, symbol.end_character);
                let selection_start = (symbol.selection_line, symbol.selection_character);
                let selection_end = (symbol.selection_end_line, symbol.selection_end_character);
                if document_symbol_selection_text(&source, symbol).is_none()
                    || range_start > selection_start
                    || selection_start >= selection_end
                    || selection_end > range_end
                {
                    invalid.push(format!(
                        "{}: {} range={range_start:?}..{range_end:?} selection={selection_start:?}..{selection_end:?}",
                        path.strip_prefix(&repo_root).unwrap_or(&path).display(),
                        symbol.name
                    ));
                }
            }
        }

        assert!(
            source_count >= 130,
            "Outline source corpus unexpectedly shrank to {source_count} file(s)"
        );
        assert!(
            symbol_count >= 500,
            "Outline source corpus unexpectedly shrank to {symbol_count} symbol(s)"
        );
        assert!(
            invalid.is_empty(),
            "Outline selections must be non-empty UTF-16 ranges inside their symbol ranges:\n{}",
            invalid.join("\n")
        );
    }

    #[test]
    fn outline_excludes_definitions_owned_by_imported_sources() {
        let path = repo_root_for_tests()
            .join("examples")
            .join("official")
            .join("07_functions_imports")
            .join("main.eng");
        let source = std::fs::read_to_string(&path)
            .expect("function import example source")
            .replace('\n', "\r\n")
            .replace("\"wall\"", "\"😀wall\"");
        let snapshot = snapshot_for_source(&path, &source);
        let mut symbols = Vec::new();
        flatten_document_symbols(&snapshot.document_symbols, &mut symbols);

        for local in ["thermal.eng", "Args", "UA_wall", "dT_wall", "Q_wall"] {
            assert!(
                symbols.iter().any(|symbol| symbol.name == local),
                "missing source-local Outline symbol {local}"
            );
        }
        for imported in ["UA_wall_default", "heat_loss", "UA", "dT", "dT_local"] {
            assert!(
                symbols.iter().all(|symbol| symbol.name != imported),
                "import-owned definition leaked into current-document Outline: {imported}"
            );
        }
    }

    #[test]
    fn imported_source_ranges_do_not_repaint_or_diagnose_the_root_buffer() {
        let path = repo_root_for_tests()
            .join("examples")
            .join("official")
            .join("07_functions_imports")
            .join("main.eng");
        let imported_path = path
            .parent()
            .expect("example directory")
            .join("thermal.eng");
        let source = std::fs::read_to_string(&path)
            .expect("function import example source")
            .replace('\n', "\r\n")
            .replace("\"wall\"", "\"😀wall\"");
        let imported_source = concat!(
            "# imported definitions\n",
            "\n",
            "# imported offsets intentionally overlap root declarations\n",
            "class label {\n",
            "    validate { 1 > 0 }\n",
            "}\n",
            "const UA_wall_default: Conductance [W/K] = 150 W/K\n",
            "\n",
            "fn heat_loss(UA: Conductance [W/K], dT: TemperatureDelta [K]) -> HeatRate [W] {\n",
            "    return UA\n",
            "}\n",
        );
        let mut overrides = ImportSourceOverrides::new();
        overrides
            .insert(&imported_path, imported_source)
            .expect("import override");
        let report = check_source_with_import_overrides(
            &path,
            &source,
            &overrides,
            &CheckOptions::default(),
        );
        let imported_diagnostic = report
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "E-FN-RETURN-004")
            .expect("imported function return diagnostic");
        assert!(!imported_diagnostic
            .source_span
            .expect("imported diagnostic span")
            .is_root_source());

        let snapshot = snapshot_from_report_with_source(&report, Some(&source));
        assert!(
            snapshot
                .diagnostics
                .iter()
                .all(|diagnostic| diagnostic.code != "E-FN-RETURN-004"),
            "import-owned diagnostic leaked into the root document"
        );

        for (line, name) in [(6, "UA_wall_default"), (8, "heat_loss")] {
            let matching = snapshot
                .semantic_tokens
                .tokens
                .iter()
                .filter(|token| {
                    token.line == line && semantic_token_source_text(&source, token) == Some(name)
                })
                .collect::<Vec<_>>();
            assert!(!matching.is_empty(), "missing root reference token {name}");
            assert!(
                matching.iter().all(|token| {
                    !semantic_token_has_modifier(token, "declaration")
                        && !semantic_token_has_modifier(token, "definition")
                }),
                "import declaration modifiers repainted root reference {name}: {matching:?}"
            );
        }

        let label_tokens = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .filter(|token| {
                token.line == 3 && semantic_token_source_text(&source, token) == Some("label")
            })
            .collect::<Vec<_>>();
        assert!(label_tokens
            .iter()
            .any(|token| token.token_type == "parameter"));
        assert!(
            label_tokens.iter().all(|token| token.token_type != "class"),
            "imported class repainted root args field: {label_tokens:?}"
        );

        for name in ["label", "UA_wall_default", "heat_loss"] {
            let hover = snapshot
                .hovers
                .iter()
                .find(|hover| hover.name == name)
                .unwrap_or_else(|| panic!("missing imported hover metadata for {name}"));
            assert!(
                !hover.is_root_source(),
                "imported hover was mislabeled as root-owned: {hover:?}"
            );
            let json = hover_json(hover);
            assert_eq!(json["source_origin"], "import");
            assert_eq!(json["source_path"], "thermal.eng");
            assert!(json["contents"]["value"]
                .as_str()
                .is_some_and(|value| value.contains("Source: `thermal.eng`")));
        }
        let root_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.name == "Q_wall")
            .expect("root Q_wall hover");
        assert!(root_hover.is_root_source());
        assert_eq!(hover_json(root_hover)["source_origin"], "root");
        assert!(hover_json(root_hover)["source_path"].is_null());
        let imported_validation = snapshot
            .validations
            .iter()
            .find(|validation| validation.kind == "class_validation")
            .expect("imported class validation metadata");
        assert!(!imported_validation.source_span.is_root_source());
        assert_eq!(
            imported_validation.to_json_value()["source_span"]["source_origin"],
            "import"
        );
        assert_eq!(
            imported_validation.to_json_value()["source_span"]["source_path"],
            "thermal.eng"
        );
    }

    #[test]
    fn missing_sampling_options_use_compiler_expression_ranges() {
        let source = concat!(
            "note = \"😀 sample lhs designs\"\r\n",
            "designs = sample lhs # sample lhs\r\n",
        );

        assert_first_diagnostic_underlines(source, "E-SAMPLING-COUNT-INVALID", "sample lhs");
        assert_first_diagnostic_underlines(source, "E-SAMPLING-RANGE-UNIT", "sample lhs");
    }

    #[test]
    fn sampling_symbols_use_compiler_owned_spans() {
        let source = concat!(
            "note = \"😀 valid_designs cooling_cop\"\r\n",
            "valid_designs = sample latin-hypercube\r\n",
            "with {\r\n",
            "    count = 4\r\n",
            "    seed = 7\r\n",
            "    cooling_cop = uniform(2.5, 5.0) # cooling_cop\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("sampling_symbol_spans.eng"), source);

        let binding_tokens = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .filter(|token| {
                token.line == 1 && token.start == 0 && token.length == utf16_len("valid_designs")
            })
            .collect::<Vec<_>>();
        assert_eq!(binding_tokens.len(), 1, "{binding_tokens:#?}");
        assert_eq!(binding_tokens[0].token_type, "variable");
        assert!(binding_tokens[0]
            .modifiers
            .iter()
            .any(|modifier| modifier == "declaration"));

        let distribution_line = source.lines().nth(5).expect("distribution line");
        let distribution_start = distribution_line
            .find("cooling_cop")
            .expect("distribution key");
        let distribution_tokens = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .filter(|token| {
                token.line == 5
                    && token.start == utf16_len(&distribution_line[..distribution_start])
                    && token.length == utf16_len("cooling_cop")
            })
            .collect::<Vec<_>>();
        assert_eq!(distribution_tokens.len(), 1, "{distribution_tokens:#?}");
        assert_eq!(distribution_tokens[0].token_type, "property");

        let symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "valid_designs")
            .expect("sample document symbol");
        assert_eq!(symbol.selection_line, 1);
        assert_eq!(symbol.selection_character, 0);
        let child = symbol
            .children
            .iter()
            .find(|child| child.name == "cooling_cop")
            .expect("distribution document symbol");
        assert_eq!(child.selection_line, 5);
        assert_eq!(
            child.selection_character,
            utf16_len(&distribution_line[..distribution_start])
        );
        assert_no_semantic_token_overlaps(&snapshot, "sampling_symbol_spans.eng");
    }

    #[test]
    fn assembly_and_port_diagnostics_use_compiler_owned_name_ranges() {
        let source = concat!(
            "note = \"😀 component port Supply spare\"\r\n",
            "domain Fluid {\r\n",
            "    across height: Length [m]\r\n",
            "    through m_dot: MassFlowRate [kg/s]\r\n",
            "    conservation sum(m_dot) = 0\r\n",
            "}\r\n",
            "component Supply {\r\n",
            "    port outlet: Fluid\r\n",
            "}\r\n",
            "component Return {\r\n",
            "    port inlet: Fluid\r\n",
            "}\r\n",
            "component Spare {\r\n",
            "    port spare: Fluid # port spare\r\n",
            "    port slash: Fluid // port slash\r\n",
            "}\r\n",
            "component Invalid {\r\n",
            "    port invalid: Fluid[Water]\r\n",
            "}\r\n",
            "component Unknown {\r\n",
            "    port unknown: MissingDomain\r\n",
            "}\r\n",
            "connect Supply.outlet -> Return.inlet\r\n",
        );

        assert_first_diagnostic_underlines(source, "W-ASSEMBLY-ALGEBRAIC-LOOP", "Supply");
        assert_first_diagnostic_underlines(source, "E-ASSEMBLY-UNDERDETERMINED", "Supply");
        assert_first_diagnostic_underlines(source, "W-CONNECT-UNCONNECTED-PORT", "spare");
        assert_first_diagnostic_underlines(source, "E-PORT-DOMAIN-001", "MissingDomain");
        assert_first_diagnostic_underlines(source, "E-PORT-DOMAIN-002", "Fluid[Water]");
    }

    #[test]
    fn network_url_diagnostics_use_compiler_owned_operand_ranges() {
        let aliased = concat!(
            "note = \"😀 bad_url bad_url\"\r\n",
            "bad_url: Url = url(\"ftp://alias.example/data\")\r\n",
            "response = http get bad_url # bad_url\r\n",
        );
        assert_first_diagnostic_underlines(aliased, "E-NET-INVALID-URL", "bad_url");

        let inline = concat!(
            "note = \"😀 url(\\\"file://inline.example/data\\\")\"\r\n",
            "response = http get url(\"file://inline.example/data\") // repeated URL\r\n",
        );
        assert_first_diagnostic_underlines(
            inline,
            "E-NET-INVALID-URL",
            "url(\"file://inline.example/data\")",
        );

        let download = concat!(
            "note = \"😀 ftp://download.example/data\"\r\n",
            "download url(\"ftp://download.example/data\") to file(\"out/data.csv\") # ignored\r\n",
        );
        assert_first_diagnostic_underlines(
            download,
            "E-NET-INVALID-URL",
            "url(\"ftp://download.example/data\")",
        );
    }

    #[test]
    fn ml_diagnostics_use_compiler_owned_argument_ranges() {
        let source = concat!(
            "note = \"😀 Q_missing target features annual_electricity\"\r\n",
            "split = train_test_split(Q_missing, target=Q_missing, features=[], test=1.5) # ignored\r\n",
            "designs = sample lhs\r\n",
            "with { count = 1; seed = 7; x = uniform(0, 1) }\r\n",
            "target = train regression designs\r\n",
            "with {\r\n",
            "    target = annual_electricity # repeated\r\n",
            "    features = [people_density, bad.feature] // ignored\r\n",
            "    algorithm = spline\r\n",
            "    test = 1.5\r\n",
            "    seed = nope\r\n",
            "}\r\n",
            "split_with = train_test_split(Q_attached_source)\r\n",
            "with {\r\n",
            "    target = Q_attached_target # exact target range\r\n",
            "    features = [temperature]\r\n",
            "    test = 0.25\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("ml_diagnostic_ranges.eng"), source);
        let underline = |code: &str, message: &str| {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == code && diagnostic.message.contains(message))
                .unwrap_or_else(|| panic!("missing {code} diagnostic containing {message}"));
            let line = source
                .lines()
                .nth(diagnostic.line - 1)
                .expect("diagnostic source line");
            (
                line[diagnostic.start_character..diagnostic.end_character].to_owned(),
                diagnostic.start_character,
            )
        };

        let split_line = source.lines().nth(1).expect("split line");
        let source_start = split_line.find("Q_missing").expect("source occurrence");
        let target_start = split_line.rfind("Q_missing").expect("target occurrence");
        assert_eq!(
            underline("E-ML-SOURCE-001", "Unknown ML source"),
            ("Q_missing".to_owned(), source_start)
        );
        assert_eq!(
            underline("E-ML-SOURCE-001", "Unknown ML target"),
            ("Q_missing".to_owned(), target_start)
        );
        assert_eq!(underline("E-ML-ARGS-001", "at least one feature").0, "[]");
        assert_eq!(underline("E-ML-ARGS-002", "test=1.5").0, "1.5");
        assert_eq!(
            underline("E-ML-ARGS-001", "not a valid identifier").0,
            "bad.feature"
        );
        assert_eq!(
            underline("E-ML-ARGS-003", "Unsupported regression").0,
            "spline"
        );
        assert_eq!(underline("E-ML-ARGS-002", "seed=nope").0, "nope");
        assert_eq!(
            underline("E-ML-SOURCE-001", "Q_attached_target").0,
            "Q_attached_target"
        );
    }

    #[test]
    fn uncertainty_diagnostics_use_compiler_owned_argument_ranges() {
        let source = concat!(
            "note = \"😀 Q_missing sensor_value abc quadratic triangular\"\r\n",
            "Q_total_unc = propagate(Q_missing, method=linear, samples=16) # ignored\r\n",
            "T_bad = measured(sensor_value, std=abc) // ignored\r\n",
            "Q_bad_dist = normal(mean=5 kW, std=-0.8 kW, samples=0)\r\n",
            "Q_bad_uniform = uniform(0.7 kW, 0.3 kW, samples=abc)\r\n",
            "Q_source = normal(mean=4 kW, std=0.4 kW, samples=9)\r\n",
            "Q_bad_prop = propagate(Q_source, method=quadratic, scale=abc)\r\n",
            "Q_bad_distribution = distribution(kind=triangular, mean=5 kW, std=0.2 kW)\r\n",
            "arg_distribution = normal(args.cooling_mean, std=args.cooling_std)\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("uncertainty_diagnostic_ranges.eng"), source);
        let underline = |code: &str, message: &str| {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == code && diagnostic.message.contains(message))
                .unwrap_or_else(|| panic!("missing {code} diagnostic containing {message}"));
            let line = source
                .lines()
                .nth(diagnostic.line - 1)
                .expect("diagnostic source line");
            line[diagnostic.start_character..diagnostic.end_character].to_owned()
        };

        for (code, message, expected) in [
            ("E-UNC-SOURCE-001", "Q_missing", "Q_missing"),
            ("E-UNC-ARGS-001", "numeric measured", "sensor_value"),
            ("E-UNC-ARGS-002", "non-negative", "-0.8 kW"),
            ("E-UNC-ARGS-002", "sample count `0`", "0"),
            ("E-UNC-ARGS-002", "lower bound", "0.7 kW"),
            ("E-UNC-ARGS-002", "sample count `abc`", "abc"),
            ("E-UNC-ARGS-003", "propagation method", "quadratic"),
            ("E-UNC-ARGS-002", "scale/gain", "abc"),
            ("E-UNC-ARGS-003", "distribution", "triangular"),
            ("E-UNC-ARGS-001", "numeric `mean`", "args.cooling_mean"),
        ] {
            assert_eq!(underline(code, message), expected);
        }
        let dynamic_std = snapshot
            .diagnostics
            .iter()
            .filter(|diagnostic| {
                diagnostic.code == "E-UNC-ARGS-001"
                    && diagnostic.message.contains("standard deviation")
            })
            .find(|diagnostic| diagnostic.line == 9)
            .expect("dynamic uncertainty std diagnostic");
        let line = source.lines().nth(8).expect("dynamic source line");
        assert_eq!(
            &line[dynamic_std.start_character..dynamic_std.end_character],
            "args.cooling_std"
        );
    }

    #[test]
    fn simulation_diagnostics_convert_compiler_spans_to_exact_utf16_ranges() {
        let source = concat!(
            "system SimDecay {\r\n",
            "    state T: AbsoluteTemperature = 24 degC\r\n",
            "    equation {\r\n",
            "        der(T) eq 0 K/s\r\n",
            "    }\r\n",
            "}\r\n",
            "sim = simulate SimDecay\r\n",
            "with { duration = \"\u{1f600}\"; timestep = never; solver = adaptive; tolerance = zero } // never adaptive zero\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("simulation_utf16_ranges.eng"), source);

        for (code, marker, expected) in [
            ("E-SIM-DURATION-INVALID", "duration = ", "\"\u{1f600}\""),
            ("E-SIM-TIMESTEP-INVALID", "timestep = ", "never"),
            ("E-SIM-SOLVER-UNSUPPORTED", "solver = ", "adaptive"),
            ("E-SIM-TOLERANCE-INVALID", "tolerance = ", "zero"),
        ] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:?}", snapshot.diagnostics));
            let line = source
                .lines()
                .nth(diagnostic.line - 1)
                .expect("diagnostic source line");
            let marker_start = line.find(marker).expect("diagnostic option marker");
            let value_start = marker_start + marker.len();
            assert_eq!(diagnostic.start_character, utf16_len(&line[..value_start]));
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..value_start + expected.len()])
            );
        }
    }

    #[test]
    fn schema_constraint_diagnostics_select_the_invalid_source_terms() {
        let source = r#"schema Measurements {
    time: DateTime index
    energy: Energy [kWh]

    constraints {
        energy around 1 kWh
        unknown_column >= 0
        energy >= 0 degC
        energy between 2 kWh and 3.6 MJ
    }

}
"#;
        let snapshot = snapshot_for_source(Path::new("schema-constraint-errors.eng"), source);

        for (code, expected) in [
            ("E-SCHEMA-CONSTRAINT-001", "energy around 1 kWh"),
            ("E-SCHEMA-CONSTRAINT-002", "unknown_column"),
            ("E-SCHEMA-CONSTRAINT-004", "degC"),
            ("E-SCHEMA-CONSTRAINT-005", "2 kWh and 3.6 MJ"),
        ] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:?}", snapshot.diagnostics));
            let line = source.lines().nth(diagnostic.line - 1).unwrap();
            assert_eq!(
                &line[diagnostic.start_character..diagnostic.end_character],
                expected
            );
        }
    }

    #[test]
    fn missing_policy_diagnostics_select_the_invalid_source_terms() {
        let source = r#"schema SensorData {
    time: DateTime index
    value: Energy [kWh]
    label: String

    missing {
        value:
        label: interpolate
        value: fill_forward
        value: interpolate max_gap=0 min
        value: interpolate max_gap=2 m
    }
}
"#;
        let snapshot = snapshot_for_source(Path::new("missing-policy-errors.eng"), source);
        let selections = snapshot
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code.starts_with("E-SCHEMA-MISSING-"))
            .map(|diagnostic| {
                let line = source.lines().nth(diagnostic.line - 1).unwrap();
                (
                    diagnostic.code.as_str(),
                    &line[diagnostic.start_character..diagnostic.end_character],
                )
            })
            .collect::<Vec<_>>();

        assert_eq!(
            selections,
            [
                ("E-SCHEMA-MISSING-002", ":"),
                ("E-SCHEMA-MISSING-003", "label"),
                ("E-SCHEMA-MISSING-002", "fill_forward"),
                ("E-SCHEMA-MISSING-004", "0 min"),
                ("E-SCHEMA-MISSING-004", "m"),
            ]
        );
    }

    #[test]
    fn missing_policy_tokens_use_compiler_owned_spans() {
        let source = r#"schema SensorData {
    time: DateTime index
    T_supply: AbsoluteTemperature [degC]
    m_dot: MassFlowRate [kg/s]

    missing {
        T_supply: interpolate max_gap=10 min
        m_dot: error
    }
}
"#;
        let snapshot = snapshot_for_source(Path::new("missing-policy-tokens.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();
        let token_at = |line_index: usize, label: &str, token_type: &str| {
            let line = lines[line_index];
            let byte_start = line.find(label).expect("missing policy token source text");
            snapshot.semantic_tokens.tokens.iter().find(|token| {
                token.line == line_index
                    && token.start == utf16_len(&line[..byte_start])
                    && token.length == utf16_len(label)
                    && token.token_type == token_type
            })
        };

        for (label, token_type) in [
            ("T_supply", "property"),
            ("interpolate", "keyword"),
            ("max_gap", "property"),
            ("min", "type"),
        ] {
            let token = token_at(6, label, token_type)
                .unwrap_or_else(|| panic!("missing semantic token for {label}"));
            assert!(semantic_token_has_modifier(token, "validation"));
        }
        let unit = token_at(6, "min", "type").unwrap();
        assert!(semantic_token_has_modifier(unit, "unit"));
        let error = token_at(7, "error", "keyword").expect("error policy token");
        assert!(semantic_token_has_modifier(error, "validation"));
    }

    #[test]
    fn expectation_plans_color_targets_operators_and_units_from_exact_spans() {
        let source = r#"schema Measurements {
    time: DateTime index
    energy: Energy [kWh]
}
rows = promote csv file("missing.csv") as Measurements
expect rows {
    time is continuous with { step = 60 min }
    energy between 1 kWh and 3.6 MJ
    energy >= 500 Wh
}
"#;
        let snapshot = snapshot_for_source(Path::new("expectation-semantic-spans.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();
        let token_at = |line_index: usize, label: &str, token_type: &str| {
            let line = lines[line_index];
            let byte_start = line.find(label).expect("semantic token source text");
            snapshot.semantic_tokens.tokens.iter().find(|token| {
                token.line == line_index
                    && token.start == utf16_len(&line[..byte_start])
                    && token.length == utf16_len(label)
                    && token.token_type == token_type
            })
        };

        let suite_target = token_at(5, "rows", "variable").expect("suite target token");
        assert!(semantic_token_has_modifier(suite_target, "readonly"));
        assert!(semantic_token_has_modifier(suite_target, "validation"));
        let time = token_at(6, "time", "property").expect("continuous target token");
        assert!(semantic_token_has_modifier(time, "validation"));
        let step_unit = token_at(6, "min", "type").expect("step unit token");
        assert!(semantic_token_has_modifier(step_unit, "unit"));
        assert!(semantic_token_has_modifier(step_unit, "validation"));
        let energy = token_at(7, "energy", "property").expect("between target token");
        assert!(semantic_token_has_modifier(energy, "validation"));
        for unit in ["kWh", "MJ"] {
            let token = token_at(7, unit, "type").expect("between unit token");
            assert!(semantic_token_has_modifier(token, "unit"));
            assert!(semantic_token_has_modifier(token, "validation"));
        }
        let operator = token_at(8, ">=", "operator").expect("bound operator token");
        assert!(semantic_token_has_modifier(operator, "validation"));
        let threshold_unit = token_at(8, "Wh", "type").expect("threshold unit token");
        assert!(semantic_token_has_modifier(threshold_unit, "unit"));
        assert!(semantic_token_has_modifier(threshold_unit, "validation"));
        assert_no_semantic_token_overlaps(&snapshot, "expectation-semantic-spans.eng");
    }

    #[test]
    fn expectation_diagnostics_select_compiler_owned_source_terms() {
        let source = r#"schema SensorData {
    time: DateTime index
    label: String
    dry_bulb: AbsoluteTemperature [degC]
}
sensor = promote csv file("missing.csv") as SensorData
expect sensor {
    dry_bulb approximately 20 degC
    missing_column < 1
    label between 1 and 2
    dry_bulb < 10 kg
    dry_bulb between 300 K and 20 degC
}
"#;
        let snapshot = snapshot_for_source(Path::new("expectation-diagnostic-spans.eng"), source);

        for (code, expected) in [
            ("E-EXPECT-001", "dry_bulb approximately 20 degC"),
            ("E-EXPECT-002", "missing_column"),
            ("E-EXPECT-003", "label"),
            ("E-EXPECT-004", "kg"),
            ("E-EXPECT-005", "300 K and 20 degC"),
        ] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:?}", snapshot.diagnostics));
            let line = source.lines().nth(diagnostic.line - 1).unwrap();
            assert_eq!(
                &line[diagnostic.start_character..diagnostic.end_character],
                expected
            );
        }
    }

    #[test]
    fn run_case_option_diagnostics_convert_compiler_spans_after_utf16_text() {
        let source = concat!(
            "designs = sample grid\r\n",
            "with { count = 1; density = uniform(1, 2) }\r\n",
            "case_results = apply run_case over designs\r\n",
            "with { note = \"😀\"; step = run_case }\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("run_case_utf16_ranges.eng"), source);
        let diagnostic = snapshot
            .diagnostics
            .iter()
            .find(|diagnostic| {
                diagnostic.code == "E-CASE-RUN-OPTION" && diagnostic.message.contains("`step`")
            })
            .unwrap_or_else(|| {
                panic!(
                    "missing run-case step diagnostic: {:?}",
                    snapshot.diagnostics
                )
            });
        let line = source
            .lines()
            .nth(diagnostic.line - 1)
            .expect("diagnostic source line");
        let step_start = line.find("step =").expect("step option");

        assert_eq!(diagnostic.start_character, utf16_len(&line[..step_start]));
        assert_eq!(
            diagnostic.end_character,
            utf16_len(&line[..step_start + "step".len()])
        );
    }

    #[test]
    fn diagnostic_json_pins_editor_underline_targets() {
        let component_unknown_signal = r#"domain Thermal {
    across T: AbsoluteTemperature [degC]
    through Q: HeatRate [kW]
    conservation sum(Q) = 0
}

component Source {
    port heat: Thermal
    heat.unknown eq 0 kW
}

component Sink {
    port heat: Thermal
}

connect Source.heat -> Sink.heat
"#;
        let where_local_escape = "E = integrate Q_local over Time\nwhere {\n    Q_local = Q_late\n    Q_late = 1 kW\n}\nprint \"local={Q_local: .2 kW}\"\n";
        let simulate_bad_options = r#"system SimDecay {
    state T: AbsoluteTemperature = 24 degC
    equation {
        der(T) eq 0 K/s
    }
}

sim = simulate SimDecay
with {
    timestep = never
    duration = forever
    solver = adaptive
    tolerance = zero
}
"#;
        let solve_bad_options = r#"domain Scalar {
    across x: DimensionlessNumber [1]
    through balance: DimensionlessNumber [1]
    conservation sum(balance) = 0
}

component LoopNode {
    port source: Scalar
    port target: Scalar
    source.x eq 0.5 * target.x
    source.balance eq 0
}

system FixedPointLoop {
    loop_node = LoopNode()
    connect loop_node.source to loop_node.target
}

fixed_point_result = solve component_graph
with {
    solver = fixed_point
    tolerance = -1
    max_iter = 0
    relaxation = 2
    initial = bad
}
"#;
        let dynamic_solve_bad_options = r#"domain ScalarState {
    across x: DimensionlessNumber [1]
    through balance: DimensionlessNumber [1]
    conservation sum(balance) = 0
}

component DecayNode {
    port node: ScalarState
    der(node.x) eq -0.5 * node.x
}

system DynamicExplicit {
    node = DecayNode()
    connect node.node to node.node
}

explicit_result = solve component_graph
with {
    solver = dynamic_component_explicit_euler
    timestep = never
    duration = none
    initial = bad
}
"#;
        let newton_solve_bad_options = r#"domain Scalar {
    across x: DimensionlessNumber [1]
    through balance: DimensionlessNumber [1]
    conservation sum(balance) = 0
}

component ResidualNode {
    port node: Scalar
    node.x * node.x eq 2
}

system SourceSolves {
    node = ResidualNode()
    connect node.node to node.node
}

newton_result = solve component_graph
with {
    solver = newton
    finite_difference_step = 0
    damping = 2
    line_search_steps = 0
    jacobian = symbolic
    variable_scale = 0
}

dae_result = solve component_graph
with {
    solver = implicit_euler_dae
    timestep = 1 s
    duration = 2 s
    initial_derivative = bad
    consistency_tolerance = 0
    algebraic_initialization = maybe
    mass_matrix = bad
}
"#;
        let regression_bad_test = r#"designs = sample lhs
with {
    count = 4
    seed = 5
    cooling_cop = uniform(2.5, 5.0)
}

results = derive designs column annual_electricity = 10000 kWh - cooling_cop * 500 kWh
model = train regression results
with {
    target = annual_electricity
    features = [cooling_cop]
    test = 1.5
    seed = 7
}
"#;
        let regression_bad_seed = r#"designs = sample lhs
with {
    count = 4
    seed = 5
    cooling_cop = uniform(2.5, 5.0)
}

results = derive designs column annual_electricity = 10000 kWh - cooling_cop * 500 kWh
model = train regression results
with {
    target = annual_electricity
    features = [cooling_cop]
    test = 0.25
    seed = abc
}
"#;
        let regression_bad_algorithm = r#"designs = sample lhs
with {
    count = 4
    seed = 5
    cooling_cop = uniform(2.5, 5.0)
}

results = derive designs column annual_electricity = 10000 kWh - cooling_cop * 500 kWh
model = train regression results
with {
    target = annual_electricity
    features = [cooling_cop]
    test = 0.25
    seed = 7
    algorithm = tree
}
"#;
        let mlp_bad_hidden = r#"cp = 4180 J/kg/K
Q_coil = sensor.m_dot * cp * (sensor.T_return - sensor.T_supply)
split = train_test_split(Q_coil, target=Q_coil, features=[T_supply], test=0.25)
mlp_model = mlp(split)
with {
    hidden = [0]
    epochs = 20
    seed = 7
}
"#;
        let mlp_bad_epochs = r#"cp = 4180 J/kg/K
Q_coil = sensor.m_dot * cp * (sensor.T_return - sensor.T_supply)
split = train_test_split(Q_coil, target=Q_coil, features=[T_supply], test=0.25)
mlp_model = mlp(split)
with {
    hidden = [4]
    epochs = 0
    seed = 7
}
"#;
        let mlp_bad_seed = r#"cp = 4180 J/kg/K
Q_coil = sensor.m_dot * cp * (sensor.T_return - sensor.T_supply)
split = train_test_split(Q_coil, target=Q_coil, features=[T_supply], test=0.25)
mlp_model = mlp(split)
with {
    hidden = [4]
    epochs = 20
    seed = abc
}
"#;
        let write_bad_format_unit =
            "Q: HeatRate [kW] = 10 kW\nwrite text \"m.txt\", \"metric={Q: .2 m}\"\n";
        let write_bad_format_expression =
            "write text \"missing_value.txt\", \"missing_value={missing_value}\"\n";
        let print_bad_format_unit =
            "Q: HeatRate [kW] = 10 kW\nprint \"metric m before {Q: .2 m}\"\n";
        let print_bad_format_expression = "print \"missing_value={missing_value}\"\n";

        for (code, source, expected_text) in [
            ("E-DIM-ADD-002", "Q: HeatRate [kW] = 2 kW - 1\n", "-"),
            (
                "E-COMPONENT-EQUATION-SIGNAL-001",
                component_unknown_signal,
                "heat.unknown",
            ),
            ("E-NAME-LOCAL-001", where_local_escape, "Q_local"),
            (
                "E-SCRIPT-001",
                "script main(args: Args) -> Report {\n    L = 1 m\n}\n",
                "script",
            ),
            (
                "E-STRUCT-ARGS-001",
                "struct Args {\n    input: String = \"sensor.csv\"\n}\n",
                "struct Args",
            ),
            (
                "E-UNC-DIRECT-COMPARE",
                "Q = normal(mean=5 kW, std=0.8 kW, samples=31)\nvalidate 10 kW < Q\n",
                "Q",
            ),
            (
                "E-LOG-LEVEL-001",
                "log trace \"too noisy\"\n",
                "trace",
            ),
            (
                "E-NET-RETRY-POLICY",
                "response = http get url(\"https://example.org/data.json\")\nwith {\n    retry = many\n}\n",
                "many",
            ),
            (
                "E-NET-TIMEOUT",
                "response = http get url(\"https://example.org/data.json\")\nwith {\n    timeout = never\n}\n",
                "never",
            ),
            (
                "E-NET-BODY-SIZE-LIMIT",
                "download url(\"https://example.org/file.csv\") to file(\"build/raw/file.csv\")\nwith {\n    response_body_limit = 0 B\n}\n",
                "0 B",
            ),
            (
                "E-NET-INVALID-URL",
                "response = http get url(\"ftp://example.org/data.json\")\n",
                "url(\"ftp://example.org/data.json\")",
            ),
            (
                "E-IO-JSON-FIELD-ACCESS-001",
                "payload = read json file(\"payload.json\")\ncase_name = payload.case\n",
                "payload.case",
            ),
            (
                "W-TABLE-LEGACY-SELECT-FIRST-ROW",
                "selected_station_id = select_first_row(stations, return_column=\"station_id\")\n",
                "select_first_row",
            ),
            (
                "W-NET-FIXTURE-ALIAS",
                "response = http get url(\"https://api.example.org/data.json\")\nwith {\n    fixture = file(\"data/response.json\")\n}\n",
                "fixture",
            ),
            (
                "W-NET-RESPONSE-HASH-ALIAS",
                "response = http get url(\"https://api.example.org/data.json\")\nlegacy_hash = response.hash\n",
                "hash",
            ),
            (
                "W-NET-RESPONSE-STATUS-ALIAS",
                "response = http get url(\"https://api.example.org/data.json\")\nsource = response.status\ncode = response.status_code\n",
                "status",
            ),
            (
                "W-STATS-SUM-001",
                "Q_series: TimeSeries[Time] of HeatRate [kW] = 1 kW\nE_sum = sum(Q_series, over=Time)\n",
                "sum",
            ),
            (
                "E-NET-BODY-METHOD",
                "response = http get url(\"https://example.org/submit\")\nwith {\n    body = \"submitted=true\"\n}\n",
                "\"submitted=true\"",
            ),
            (
                "E-PROCESS-TIMEOUT",
                "process_result = run command \"cmd\"\nwith {\n    timeout = never\n}\n",
                "never",
            ),
            (
                "E-PROCESS-RETRY-POLICY",
                "process_result = run command \"cmd\"\nwith {\n    retry = many\n}\n",
                "many",
            ),
            (
                "E-PROCESS-ALLOW-FAILURE",
                "process_result = run command \"cmd\"\nwith {\n    allow_failure = sometimes\n}\n",
                "sometimes",
            ),
            (
                "E-PROCESS-CWD-001",
                "process_result = run command \"cmd\"\nwith {\n    cwd = true\n}\n",
                "true",
            ),
            (
                "E-PROCESS-ENV-001",
                "process_result = run command \"cmd\"\nwith {\n    env = true\n}\n",
                "true",
            ),
            (
                "E-SAMPLING-COUNT-INVALID",
                "samples = sample lhs\nwith {\n    count = 0\n    seed = 42\n    x = uniform(0, 1)\n}\n",
                "0",
            ),
            (
                "E-SAMPLING-SEED-INVALID",
                "samples = sample lhs\nwith {\n    count = 2\n    seed = later\n    x = uniform(0, 1)\n}\n",
                "later",
            ),
            (
                "E-CACHE-KEY-NONDETERMINISTIC",
                "response = http get url(\"https://example.org/data.json\")\nwith {\n    cache = true\n    cache_key = [now(), \"demo\"]\n}\n",
                "[now(), \"demo\"]",
            ),
            (
                "E-CACHE-DIR",
                "process_result = run command \"cmd\"\nwith {\n    cache = true\n    cache_dir = dir(\"../outside\")\n}\n",
                "dir(\"../outside\")",
            ),
            (
                "E-CACHE-TTL",
                "process_result = run command \"cmd\"\nwith {\n    cache = true\n    cache_ttl = forever\n}\n",
                "forever",
            ),
            ("E-SIM-TIMESTEP-INVALID", simulate_bad_options, "never"),
            ("E-SIM-DURATION-INVALID", simulate_bad_options, "forever"),
            ("E-SIM-TOLERANCE-INVALID", simulate_bad_options, "zero"),
            ("E-SIM-SOLVER-UNSUPPORTED", simulate_bad_options, "adaptive"),
            ("E-SOLVE-TOLERANCE-INVALID", solve_bad_options, "-1"),
            ("E-SOLVE-MAX-ITER-INVALID", solve_bad_options, "0"),
            ("E-SOLVE-RELAXATION-INVALID", solve_bad_options, "2"),
            ("E-SOLVE-INITIAL-INVALID", solve_bad_options, "bad"),
            (
                "E-SOLVE-TIMESTEP-INVALID",
                dynamic_solve_bad_options,
                "never",
            ),
            ("E-SOLVE-DURATION-INVALID", dynamic_solve_bad_options, "none"),
            ("E-SOLVE-FD-STEP-INVALID", newton_solve_bad_options, "0"),
            ("E-SOLVE-DAMPING-INVALID", newton_solve_bad_options, "2"),
            (
                "E-SOLVE-LINE-SEARCH-STEPS-INVALID",
                newton_solve_bad_options,
                "0",
            ),
            (
                "E-SOLVE-JACOBIAN-UNSUPPORTED",
                newton_solve_bad_options,
                "symbolic",
            ),
            (
                "E-SOLVE-VARIABLE-SCALE-INVALID",
                newton_solve_bad_options,
                "0",
            ),
            ("E-SOLVE-MASS-MATRIX-INVALID", newton_solve_bad_options, "bad"),
            (
                "E-SOLVE-INITIAL-INVALID",
                newton_solve_bad_options,
                "bad",
            ),
            (
                "E-SOLVE-CONSISTENCY-TOLERANCE-INVALID",
                newton_solve_bad_options,
                "0",
            ),
            (
                "E-SOLVE-ALGEBRAIC-INITIALIZATION-UNSUPPORTED",
                newton_solve_bad_options,
                "maybe",
            ),
            ("E-ML-ARGS-002", regression_bad_test, "1.5"),
            ("E-ML-ARGS-002", regression_bad_seed, "abc"),
            ("E-ML-ARGS-003", regression_bad_algorithm, "tree"),
            ("E-ML-ARGS-002", mlp_bad_hidden, "[0]"),
            ("E-ML-ARGS-002", mlp_bad_epochs, "0"),
            ("E-ML-ARGS-002", mlp_bad_seed, "abc"),
        ] {
            assert_first_diagnostic_underlines(source, code, expected_text);
        }
        assert_first_diagnostic_underlines_after(
            write_bad_format_unit,
            "E-WRITE-FMT-003",
            "{Q: .2 ",
            "m",
        );
        assert_first_diagnostic_underlines_after(
            write_bad_format_expression,
            "E-WRITE-FMT-004",
            "missing_value={",
            "missing_value",
        );
        assert_first_diagnostic_underlines_after(
            print_bad_format_unit,
            "E-PRINT-FMT-003",
            "{Q: .2 ",
            "m",
        );
        assert_first_diagnostic_underlines_after(
            print_bad_format_expression,
            "E-PRINT-FMT-004",
            "missing_value={",
            "missing_value",
        );
    }

    #[test]
    fn snapshot_marks_review_risk_semantic_tokens() {
        let source = r#"ambiguous_value = 5 kW

schema SensorData {
    reading: HeatRate [kW]

    missing {
        reading: interpolate max_gap=10 min
    }
}

process_result = run command "cmd"
with {
    expected_outputs = [file("outputs/result.txt")]
}

args {
    output: DirectoryPath = dir("outputs")
}

export summary to csv join(args.output, "summary.csv") {
    T_measured as degC
}
write text join(args.output, "summary.txt"), "ok"

response = http get url("https://example.org/weather")
download url("https://example.org/file.csv") to file("build/raw/file.csv")

T_measured = measured(12 degC, std=0.2 K)

system RoomThermal {
    state T_zone: AbsoluteTemperature = 22 degC
}
"#;
        let snapshot = snapshot_for_source(Path::new("risk.eng"), source);

        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "ambiguous_value = 5 kW",
            "ambiguous_value",
            "variable",
            "riskMedium",
        );
        assert_semantic_token_on_line_without_modifier(
            &snapshot,
            source,
            "ambiguous_value = 5 kW",
            "kW",
            "type",
            "riskMedium",
        );
        assert_semantic_token_modifier(&snapshot, source, "process_result", "riskHigh");
        assert_semantic_token_modifier(&snapshot, source, "run", "riskHigh");
        assert_semantic_token_modifier(&snapshot, source, "export", "riskHigh");
        assert_semantic_token_modifier(&snapshot, source, "write", "riskHigh");
        assert_semantic_token_modifier(&snapshot, source, "download", "riskHigh");
        assert_semantic_token_modifier(&snapshot, source, "response", "riskMedium");
        assert_semantic_token_modifier(&snapshot, source, "http", "riskMedium");
        assert_semantic_token_modifier(&snapshot, source, "reading", "riskMedium");
        assert_semantic_token_modifier(&snapshot, source, "T_measured", "riskMedium");
        assert_semantic_token_modifier(&snapshot, source, "RoomThermal", "riskMedium");
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"    expected_outputs = [file("outputs/result.txt")]"#,
            "file",
            "function",
            "external",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"    expected_outputs = [file("outputs/result.txt")]"#,
            "file",
            "function",
            "sideEffect",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"    expected_outputs = [file("outputs/result.txt")]"#,
            "file",
            "function",
            "workflowStep",
        );
    }

    #[test]
    fn snapshot_marks_model_db_cache_and_workflow_step_semantic_tokens() {
        let source = r#"schema SensorData {
    time: DateTime index
    T_supply: AbsoluteTemperature [degC]
    T_return: AbsoluteTemperature [degC]
    m_dot: MassFlowRate [kg/s]

    constraints {
        time is monotonic
        T_supply between 0 degC and 60 degC
        T_supply >= 273.15 K
    }

    missing {
        T_supply: interpolate max_gap=10 min
        T_return: error
    }
}

sensor = promote csv file("data/sensor.csv") as SensorData
cp = 4180 J/kg/K
Q_coil = sensor.m_dot * cp * (sensor.T_return - sensor.T_supply)
split = train_test_split(Q_coil, target=Q_coil, features=[T_supply], test=0.5, seed=7)
reg_model = regression(split, algorithm=linear)
with {
    cache = true
    cache_key = ["model", "reg", "v1"]
    epochs = 20
}

process_result = run command "cmd"
with {
    args = ["/C", "echo", "ok"]
    expected_outputs = [file("outputs/result.csv")]
    tool_version = "demo 1.0"
    retry = 1
    timeout = 10 s
    allow_failure = false
    cache = true
    cache_key = ["process", "demo"]
}

db = open sqlite file("outputs/results.sqlite")
write sensor to db.table("sensor")
with {
    mode = upsert
    mode = replace
    key = time
    transaction = commit
    transaction = rollback
}

write standard_text sensor
with {
    output = "outputs/sensor_standard.txt"
}

selected = require_one sensor
with {
    on_none = error "No sensor row"
    on_many = error "Multiple sensor rows"
}

Q_series: TimeSeries[Time] of HeatRate [kW] = 5 kW
Q_dist = distribution(kind=normal, mean=5 kW, sigma=0.8 kW, n=31)
with {
    sensor_std = 0.2 kW
}
Q_mc = propagate(Q_dist, method=linear)
with {
    uncertainty = monte_carlo
    uncertainty = interval
    uncertainty = ensemble
    samples = 64
    seed = 7
}

sim = simulate RoomThermal
with {
    timestep = 60 s
    duration = 1 h
    solver = adaptive_heun
    tolerance = 0.001
}
solve_result = solve component_graph
with {
    jacobian = source_linear_terms
    algebraic_initialization = none
}

report {
    plot Q_series over Time
    plot distribution(Q_dist)
    with {
        unit y = kW
        title = "Coil heat"
        confidence_band = sensor_std
    }
}

cases = materialize sensor
with {
    step = "prepare"
    output_root = dir("outputs/cases")
    case_id = time
    resume = true
    status = pending
    status = planned
    status = partial
    status = running
    status = passed
    status = failed
    status = succeeded
    status = skipped
    status = blocked
    status = completed
    status = rendered
    status = collected
    status = missing
    status = empty
}

on {
    status == pending
    status == planned
    status == passed
    status == partial
    status == running
    status == failed
    status == succeeded
    status == skipped
    status == blocked
    status == completed
    status != empty
    status != rendered
    status != collected
    status != missing
}

upload = http get url("https://example.org/weather")
with {
    query = {
        station = "demo"
    }
    offline_response = file("data/weather-response.json")
    expected_sha256 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
    status_code = 200
    body_size_limit = 2 MB
    cache = true
    cache_key = ["weather", "demo"]
    cache_dir = dir("build/cache")
    cache_ttl = 30 min
}

write text file("outputs/out.txt"), "ok"
with {
    overwrite = true
}
write json join(dir("outputs"), "metrics.json"), Q_coil
write standard_text sensor to file("outputs/sensor_copy.txt")
"#;
        let snapshot = snapshot_for_source(Path::new("roles.eng"), source);
        assert_eq!(
            semantic_token_modifier_count(&snapshot, source, "with", "keyword", "workflowStep"),
            semantic_token_count(&snapshot, source, "with", "keyword"),
            "every standalone with-block keyword should retain its structural workflow-step role"
        );

        for (owner_line, modifier) in [
            ("reg_model = regression(split, algorithm=linear)", "model"),
            (r#"write sensor to db.table("sensor")"#, "db"),
            ("write standard_text sensor", "sideEffect"),
            ("write standard_text sensor", "workflowStep"),
            ("selected = require_one sensor", "validation"),
            (
                "Q_dist = distribution(kind=normal, mean=5 kW, sigma=0.8 kW, n=31)",
                "uncertain",
            ),
            (r#"process_result = run command "cmd""#, "sideEffect"),
            (r#"process_result = run command "cmd""#, "external"),
            (r#"process_result = run command "cmd""#, "workflowStep"),
            ("sim = simulate RoomThermal", "solver"),
            ("sim = simulate RoomThermal", "workflowStep"),
            ("solve_result = solve component_graph", "solver"),
            ("solve_result = solve component_graph", "workflowStep"),
            ("    plot distribution(Q_dist)", "report"),
            ("    plot distribution(Q_dist)", "workflowStep"),
            ("cases = materialize sensor", "workflowStep"),
            (
                r#"upload = http get url("https://example.org/weather")"#,
                "external",
            ),
            (
                r#"upload = http get url("https://example.org/weather")"#,
                "workflowStep",
            ),
            (r#"write text file("outputs/out.txt"), "ok""#, "sideEffect"),
        ] {
            assert_semantic_token_after_line_with_modifier(
                &snapshot, source, owner_line, "with {", "with", "keyword", modifier,
            );
        }
        assert_semantic_token_modifier(&snapshot, source, "reg_model", "model");
        assert_semantic_token_modifier(&snapshot, source, "reg_model", "cache");
        assert_semantic_token_modifier(&snapshot, source, "cache_key", "cache");
        assert_semantic_token_modifier(&snapshot, source, "epochs", "model");
        assert_semantic_token_modifier(&snapshot, source, "db", "db");
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"db = open sqlite file("outputs/results.sqlite")"#,
            "db",
            "variable",
            "external",
        );
        for (label, token_type, modifier) in [
            ("open", "keyword", "sideEffect"),
            ("open", "keyword", "external"),
            ("open", "keyword", "db"),
            ("sqlite", "keyword", "db"),
            ("file", "function", "sideEffect"),
            ("file", "function", "external"),
            ("file", "function", "db"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                r#"db = open sqlite file("outputs/results.sqlite")"#,
                label,
                token_type,
                modifier,
            );
        }
        assert_semantic_token_modifier(&snapshot, source, "write", "db");
        assert_semantic_token_on_line_type(
            &snapshot,
            source,
            r#"write sensor to db.table("sensor")"#,
            "to",
            "keyword",
        );
        assert_semantic_token_on_line_type(
            &snapshot,
            source,
            r#"write sensor to db.table("sensor")"#,
            "db",
            "variable",
        );
        assert_no_semantic_token_on_line_type(
            &snapshot,
            source,
            r#"write sensor to db.table("sensor")"#,
            "db",
            "keyword",
        );
        assert_semantic_token_on_line_type(
            &snapshot,
            source,
            r#"write sensor to db.table("sensor")"#,
            "table",
            "method",
        );
        assert_semantic_token_modifier(&snapshot, source, "mode", "db");
        assert_semantic_token_modifier(&snapshot, source, "upsert", "db");
        assert_semantic_token_modifier(&snapshot, source, "replace", "db");
        assert_semantic_token_modifier(&snapshot, source, "key", "db");
        assert_semantic_token_modifier(&snapshot, source, "transaction", "db");
        assert_semantic_token_modifier(&snapshot, source, "commit", "db");
        assert_semantic_token_modifier(&snapshot, source, "rollback", "db");
        assert_semantic_token_modifier(&snapshot, source, "linear", "model");
        assert_semantic_token_modifier(&snapshot, source, "standard_text", "workflowStep");
        assert_semantic_token_modifier(&snapshot, source, "output", "sideEffect");
        assert_semantic_token_modifier(&snapshot, source, "materialize", "workflowStep");
        assert_semantic_token_modifier(&snapshot, source, "step", "workflowStep");
        assert_semantic_token_modifier(&snapshot, source, "output_root", "workflowStep");
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"    output_root = dir("outputs/cases")"#,
            "dir",
            "function",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"    output_root = dir("outputs/cases")"#,
            "dir",
            "function",
            "sideEffect",
        );
        assert_semantic_token_modifier(&snapshot, source, "case_id", "workflowStep");
        assert_semantic_token_modifier(&snapshot, source, "resume", "workflowStep");
        for status in [
            "pending",
            "planned",
            "partial",
            "running",
            "passed",
            "failed",
            "succeeded",
            "skipped",
            "blocked",
            "completed",
            "rendered",
            "collected",
            "missing",
            "empty",
        ] {
            let line = format!("    status = {status}");
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                &line,
                "status",
                "property",
                "workflowStep",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                &line,
                status,
                "keyword",
                "workflowStep",
            );
        }
        assert_semantic_token_modifier(&snapshot, source, "on_none", "validation");
        for (line, status) in [
            ("    status == pending", "pending"),
            ("    status == planned", "planned"),
            ("    status == passed", "passed"),
            ("    status == partial", "partial"),
            ("    status == running", "running"),
            ("    status == failed", "failed"),
            ("    status == succeeded", "succeeded"),
            ("    status == skipped", "skipped"),
            ("    status == blocked", "blocked"),
            ("    status == completed", "completed"),
            ("    status != empty", "empty"),
            ("    status != rendered", "rendered"),
            ("    status != collected", "collected"),
            ("    status != missing", "missing"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                "status",
                "property",
                "workflowStep",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                status,
                "keyword",
                "workflowStep",
            );
        }
        assert_semantic_token_modifier(&snapshot, source, "on_many", "validation");
        assert_semantic_token_modifier(&snapshot, source, "constraints", "validation");
        assert_semantic_token_modifier(&snapshot, source, "missing", "validation");
        assert_semantic_token_modifier(&snapshot, source, "monotonic", "validation");
        assert_semantic_token_modifier(&snapshot, source, "between", "validation");
        for (line, label, token_type) in [
            ("        time is monotonic", "time", "property"),
            (
                "        T_supply between 0 degC and 60 degC",
                "T_supply",
                "property",
            ),
            ("        T_supply >= 273.15 K", "T_supply", "property"),
            ("        T_supply >= 273.15 K", ">=", "operator"),
            ("        T_supply >= 273.15 K", "K", "type"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                label,
                token_type,
                "validation",
            );
        }
        assert_semantic_token_modifier(&snapshot, source, "interpolate", "validation");
        assert_semantic_token_modifier(&snapshot, source, "max_gap", "validation");
        assert_semantic_token_modifier(&snapshot, source, "error", "validation");
        assert_semantic_token_modifier(&snapshot, source, "sensor_std", "uncertain");
        assert_semantic_token_modifier(&snapshot, source, "confidence_band", "uncertain");
        assert_semantic_token_modifier(&snapshot, source, "Q_dist", "uncertain");
        assert_semantic_token_modifier(&snapshot, source, "uncertainty", "uncertain");
        assert_semantic_token_modifier(&snapshot, source, "monte_carlo", "uncertain");
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "    uncertainty = interval",
            "interval",
            "keyword",
            "uncertain",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "    uncertainty = ensemble",
            "ensemble",
            "keyword",
            "uncertain",
        );
        assert_eq!(
            semantic_token_modifier_count(
                &snapshot,
                source,
                "distribution",
                "function",
                "uncertain"
            ),
            1,
            "`distribution(...)` should be an uncertainty builtin"
        );
        assert_eq!(
            semantic_token_modifier_count(&snapshot, source, "distribution", "function", "report"),
            1,
            "`plot distribution(...)` should keep report context"
        );
        for (label, token_type) in [("unit", "keyword"), ("y", "property")] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                "        unit y = kW",
                label,
                token_type,
                "report",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                "        unit y = kW",
                label,
                token_type,
                "workflowStep",
            );
        }
        assert_semantic_token_modifier(&snapshot, source, "title", "report");
        assert_semantic_token_modifier(&snapshot, source, "confidence_band", "workflowStep");
        assert_semantic_token_modifier(&snapshot, source, "title", "workflowStep");
        assert_semantic_token_modifier(&snapshot, source, "timestep", "solver");
        assert_semantic_token_modifier(&snapshot, source, "duration", "solver");
        assert_semantic_token_modifier(&snapshot, source, "solver", "solver");
        assert_semantic_token_modifier(&snapshot, source, "adaptive_heun", "solver");
        assert_semantic_token_modifier(&snapshot, source, "tolerance", "solver");
        assert_semantic_token_modifier(&snapshot, source, "jacobian", "solver");
        assert_semantic_token_modifier(&snapshot, source, "source_linear_terms", "solver");
        for label in [
            "timestep",
            "duration",
            "solver",
            "adaptive_heun",
            "tolerance",
            "jacobian",
            "source_linear_terms",
        ] {
            assert_semantic_token_modifier(&snapshot, source, label, "workflowStep");
        }
        assert_semantic_token_modifier(&snapshot, source, "query", "external");
        assert_semantic_token_modifier(&snapshot, source, "station", "external");
        assert_semantic_token_modifier(&snapshot, source, "offline_response", "external");
        for label in [
            "query",
            "station",
            "offline_response",
            "expected_sha256",
            "status_code",
            "body_size_limit",
        ] {
            assert_semantic_token_modifier(&snapshot, source, label, "workflowStep");
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"    offline_response = file("data/weather-response.json")"#,
            "file",
            "function",
            "external",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"    offline_response = file("data/weather-response.json")"#,
            "file",
            "function",
            "workflowStep",
        );
        assert_semantic_token_modifier(&snapshot, source, "expected_sha256", "external");
        assert_semantic_token_modifier(&snapshot, source, "status_code", "external");
        assert_semantic_token_modifier(&snapshot, source, "body_size_limit", "external");
        for label in ["cache", "cache_key", "cache_dir", "cache_ttl"] {
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                r#"upload = http get url("https://example.org/weather")"#,
                &format!("    {label} ="),
                label,
                "property",
                "cache",
            );
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                r#"upload = http get url("https://example.org/weather")"#,
                &format!("    {label} ="),
                label,
                "property",
                "external",
            );
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                r#"upload = http get url("https://example.org/weather")"#,
                &format!("    {label} ="),
                label,
                "property",
                "workflowStep",
            );
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"    cache_dir = dir("build/cache")"#,
            "dir",
            "function",
            "cache",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"    cache_dir = dir("build/cache")"#,
            "dir",
            "function",
            "external",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"    cache_dir = dir("build/cache")"#,
            "dir",
            "function",
            "workflowStep",
        );
        for label in [
            "args",
            "expected_outputs",
            "tool_version",
            "retry",
            "timeout",
            "allow_failure",
        ] {
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                r#"process_result = run command "cmd""#,
                &format!("    {label} ="),
                label,
                "property",
                "sideEffect",
            );
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                r#"process_result = run command "cmd""#,
                &format!("    {label} ="),
                label,
                "property",
                "external",
            );
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                r#"process_result = run command "cmd""#,
                &format!("    {label} ="),
                label,
                "property",
                "workflowStep",
            );
        }
        for label in ["cache", "cache_key"] {
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                r#"process_result = run command "cmd""#,
                &format!("    {label} ="),
                label,
                "property",
                "cache",
            );
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                r#"process_result = run command "cmd""#,
                &format!("    {label} ="),
                label,
                "property",
                "sideEffect",
            );
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                r#"process_result = run command "cmd""#,
                &format!("    {label} ="),
                label,
                "property",
                "external",
            );
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                r#"process_result = run command "cmd""#,
                &format!("    {label} ="),
                label,
                "property",
                "workflowStep",
            );
        }
        for (owner_line, expected_modifier) in [
            (
                r#"upload = http get url("https://example.org/weather")"#,
                "external",
            ),
            (r#"process_result = run command "cmd""#, "sideEffect"),
        ] {
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                owner_line,
                "    cache = true",
                "true",
                "keyword",
                "cache",
            );
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                owner_line,
                "    cache = true",
                "true",
                "keyword",
                expected_modifier,
            );
        }
        assert_semantic_token_after_line_with_modifier(
            &snapshot,
            source,
            r#"process_result = run command "cmd""#,
            "    cache = true",
            "true",
            "keyword",
            "external",
        );
        assert_semantic_token_modifier(&snapshot, source, "overwrite", "sideEffect");
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"write text file("outputs/out.txt"), "ok""#,
            "file",
            "function",
            "sideEffect",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"write json join(dir("outputs"), "metrics.json"), Q_coil"#,
            "join",
            "function",
            "sideEffect",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"write json join(dir("outputs"), "metrics.json"), Q_coil"#,
            "dir",
            "function",
            "sideEffect",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"write standard_text sensor to file("outputs/sensor_copy.txt")"#,
            "file",
            "function",
            "sideEffect",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            r#"write standard_text sensor to file("outputs/sensor_copy.txt")"#,
            "file",
            "function",
            "workflowStep",
        );
    }

    #[test]
    fn snapshot_marks_rmse_comparison_semantic_modifiers() {
        let source = r#"rmse_T = rmse measured_data.T_zone vs sim.T_zone
title = "Measured vs simulated zone temperature"
"#;
        let snapshot = snapshot_for_source(Path::new("rmse_comparison_modifiers.eng"), source);
        let comparison_line = "rmse_T = rmse measured_data.T_zone vs sim.T_zone";

        for modifier in ["report", "timeseries", "validation"] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                comparison_line,
                "rmse",
                "function",
                modifier,
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                comparison_line,
                "vs",
                "keyword",
                modifier,
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                comparison_line,
                "measured_data",
                "variable",
                modifier,
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                comparison_line,
                "sim",
                "variable",
                modifier,
            );
            assert_eq!(
                semantic_token_modifier_count(&snapshot, source, "T_zone", "property", modifier),
                2,
                "both measured and simulated T_zone operands should include {modifier}"
            );
        }
        assert_no_semantic_token_on_line_with_empty_modifiers(
            &snapshot,
            source,
            comparison_line,
            "vs",
            "keyword",
        );
    }

    #[test]
    fn snapshot_marks_rmse_call_operands_with_quality_modifiers() {
        let source = "rmse_T = rmse (measured_data.T_zone, sim.T_zone)\n";
        let snapshot = snapshot_for_source(Path::new("rmse_call_modifiers.eng"), source);
        let line = source.trim_end();

        for modifier in ["report", "timeseries", "validation"] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, "rmse", "function", modifier,
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                "measured_data",
                "variable",
                modifier,
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, "sim", "variable", modifier,
            );
            assert_eq!(
                semantic_token_modifier_count(&snapshot, source, "T_zone", "property", modifier),
                2
            );
        }
        let completion = snapshot
            .completions
            .iter()
            .find(|completion| completion.label == "rmse")
            .expect("rmse completion");
        assert_eq!(
            completion.detail,
            "rmse(left: TimeSeries, right: TimeSeries) -> Quantity (eng.quality)"
        );
    }

    #[test]
    fn snapshot_marks_duration_above_as_a_native_timeseries_value_call() {
        let source = concat!(
            "Q: TimeSeries[Time] of HeatRate [kW] = 5 kW\n",
            "occupied = duration_above(Q, 4 kW)\n",
        );
        let snapshot = snapshot_for_source(Path::new("duration_above_value_call.eng"), source);
        let line = "occupied = duration_above(Q, 4 kW)";

        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            line,
            "duration_above",
            "function",
            "timeseries",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            line,
            "duration_above",
            "function",
            "defaultLibrary",
        );
        let completion = snapshot
            .completions
            .iter()
            .find(|completion| completion.label == "duration_above")
            .expect("duration_above completion");
        assert_eq!(
            completion.detail,
            "duration_above(series: TimeSeries[Time], threshold: Quantity) -> Duration [s] (eng.stats)"
        );
    }

    #[test]
    fn snapshot_marks_richer_keyword_semantic_modifiers() {
        let source = r#"system RoomThermal {
    state T: AbsoluteTemperature = 20 degC
    output Q_load: HeatRate = 1 kW
    equation balance:
        der(T) eq 0 K/s
}

simulate RoomThermal
with {
    timestep = 60 s
    duration = 1 h
    solver = fixed_step
}

report {
    summarize T
    distribution T
    plot line T vs Time
}

payload = read json file("payload.json")
settings = read toml file("settings.toml")
notes = read text file("notes.txt")
choice = if true else false
Q_series: TimeSeries[Time] of HeatRate [kW] = 5 kW
Q_total_unc: TimeSeries[Time] of HeatRate [kW] = 1 kW
E_series = integrate Q_series over Time
mean_Q = mean Q_series over Time
reg_eval = payload
report {
    summarize Q_series by [mean, time_weighted_mean, p90, p95, duration_above(5 kW)]
    plot Q_series over Time
    plot Q_series and Q_total_unc over Time
    plot histogram(Q_series)
    plot line(Q_series)
    plot bar(Q_series)
    plot parity(reg_eval)
    plot residuals(reg_eval)
}
schema JoinRow {
    id: String
}
left = promote csv file("left.csv") as JoinRow
right = promote csv file("right.csv") as JoinRow
joined = join left with right
on {
    left.id == right.id
}
export summary to csv join(dir("exports"), "summary.csv") {
    T as degC
}
write text "summary.txt", "ok"
copy file("data/template.txt") to "ops/copied_note.txt"
mkdir "ops/archive"
move "ops/copied_note.txt" to "ops/archive/copied_note.txt"
delete dir("ops/tmp")

test "temperature stays bounded" {
    assert T matches T within 1 K
}

render template file("report.md") to file("report.html")
rendered_template = render template args.template_source to args.rendered_output
with {
    template = file("report.md")
    output = file("report.html")
    missing = error
    artifact_kind = "rendered_report"
}
response = http get url("https://example.org/weather")
payload_from_response = read json response.body
submitted = http post url("https://example.org/weather")
put_response = http put url("https://example.org/weather")
patched = http patch url("https://example.org/weather")
probed = http head url("https://example.org/weather")
raw_request = http request url("https://example.org/weather")
fetched = http fetch url("https://example.org/weather")
download url("https://example.org/file.csv") to file("outputs/file.csv")
log debug "debug details"
log info "ready"
log warn "slow"
log error "failed"
print "quick status"
profile_safe = safe
profile_repro = repro
cache_status = cached
cache_freshness = stale
cache_lookup = hit
cache_miss = miss
case_created = created
case_updated = updated
case_metadata = metadata_ready
case_warning = warnings_present
case_diagnostics = diagnostics_present
solver_mode = rk4
uncertainty_policy = monte_carlo
jacobian_policy = source_linear_terms

script LegacyScript
struct LegacyArgs
"#;
        let snapshot = snapshot_for_source(Path::new("keyword_modifiers.eng"), source);

        for label in ["simulate", "equation", "der"] {
            assert_semantic_token_modifier(&snapshot, source, label, "solver");
        }
        for label in ["summarize", "summary", "distribution", "line", "bar"] {
            assert_semantic_token_modifier(&snapshot, source, label, "report");
        }
        for line in [
            "log debug",
            "log info",
            "log warn",
            "log error",
            "print \"quick status\"",
        ] {
            let label = if line.starts_with("print") {
                "print"
            } else {
                "log"
            };
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                label,
                "keyword",
                "sideEffect",
            );
            assert_semantic_token_on_line_without_modifier(
                &snapshot, source, line, label, "keyword", "report",
            );
        }
        for (line, level) in [
            ("log debug", "debug"),
            ("log info", "info"),
            ("log warn", "warn"),
            ("log error", "error"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                level,
                "keyword",
                "sideEffect",
            );
        }
        let summary_line =
            "    summarize Q_series by [mean, time_weighted_mean, p90, p95, duration_above(5 kW)]";
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            summary_line,
            "by",
            "keyword",
            "report",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            summary_line,
            "Q_series",
            "variable",
            "report",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            summary_line,
            "Q_series",
            "variable",
            "timeseries",
        );
        for label in ["mean", "time_weighted_mean", "p90", "p95", "duration_above"] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                "    summarize Q_series by [mean, time_weighted_mean, p90, p95, duration_above(5 kW)]",
                label,
                "function",
                "report",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                "    summarize Q_series by [mean, time_weighted_mean, p90, p95, duration_above(5 kW)]",
                label,
                "function",
                "timeseries",
            );
        }
        let summary_line_index = source
            .lines()
            .position(|line| line.contains(summary_line))
            .expect("summary source line should be present");
        for modifier in ["report", "timeseries"] {
            assert!(
                !snapshot.semantic_tokens.tokens.iter().any(|token| {
                    token.line == summary_line_index
                        && token.token_type == "function"
                        && source.lines().nth(token.line).is_some_and(|line| {
                            line.get(token.start..token.start + token.length) == Some("kW")
                                && token.modifiers.iter().any(|item| item == modifier)
                        })
                }),
                "duration statistic unit `kW` should not be a report statistic function"
            );
        }

        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "E_series = integrate Q_series over Time",
            "over",
            "keyword",
            "solver",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "E_series = integrate Q_series over Time",
            "over",
            "keyword",
            "timeseries",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "E_series = integrate Q_series over Time",
            "Q_series",
            "variable",
            "timeseries",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "mean_Q = mean Q_series over Time",
            "over",
            "keyword",
            "report",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "mean_Q = mean Q_series over Time",
            "over",
            "keyword",
            "timeseries",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "    plot Q_series over Time",
            "over",
            "keyword",
            "report",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "    plot line T vs Time",
            "vs",
            "keyword",
            "report",
        );
        for label in ["Q_series", "Q_total_unc"] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                "    plot Q_series and Q_total_unc over Time",
                label,
                "variable",
                "report",
            );
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "    plot Q_series and Q_total_unc over Time",
            "and",
            "keyword",
            "report",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "    plot Q_series and Q_total_unc over Time",
            "over",
            "keyword",
            "report",
        );
        for label in ["histogram", "line", "bar"] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                &format!("    plot {label}(Q_series)"),
                label,
                "function",
                "report",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                &format!("    plot {label}(Q_series)"),
                "Q_series",
                "variable",
                "report",
            );
        }
        for label in ["parity", "residuals"] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                &format!("    plot {label}(reg_eval)"),
                label,
                "function",
                "report",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                &format!("    plot {label}(reg_eval)"),
                "reg_eval",
                "variable",
                "report",
            );
        }
        for label in ["else", "of", "on", "output", "vs"] {
            assert_semantic_token_type(&snapshot, source, label, "keyword");
        }
        for label in ["read", "csv", "json", "toml", "text"] {
            assert_semantic_token_modifier(&snapshot, source, label, "workflowStep");
        }
        for (line, label) in [
            (r#"payload = read json file("payload.json")"#, "read"),
            (r#"payload = read json file("payload.json")"#, "json"),
            (r#"settings = read toml file("settings.toml")"#, "read"),
            (r#"settings = read toml file("settings.toml")"#, "toml"),
            (r#"notes = read text file("notes.txt")"#, "read"),
            (r#"notes = read text file("notes.txt")"#, "text"),
            ("payload_from_response = read json response.body", "read"),
            ("payload_from_response = read json response.body", "json"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, "keyword", "external",
            );
        }
        for (line, label, token_type) in [
            (
                r#"payload = read json file("payload.json")"#,
                "payload",
                "variable",
            ),
            (
                r#"payload = read json file("payload.json")"#,
                "file",
                "function",
            ),
            (
                r#"settings = read toml file("settings.toml")"#,
                "file",
                "function",
            ),
            (
                "payload_from_response = read json response.body",
                "payload_from_response",
                "variable",
            ),
            (
                "payload_from_response = read json response.body",
                "response",
                "variable",
            ),
            (
                "payload_from_response = read json response.body",
                "body",
                "property",
            ),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                label,
                token_type,
                "workflowStep",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, token_type, "external",
            );
        }
        for label in ["assert", "matches", "within"] {
            assert_semantic_token_modifier(&snapshot, source, label, "validation");
        }
        for label in [
            "export", "write", "copy", "mkdir", "move", "delete", "render", "template", "download",
        ] {
            assert_semantic_token_modifier(&snapshot, source, label, "sideEffect");
        }
        for (label, token_type) in [
            ("to", "keyword"),
            ("csv", "keyword"),
            ("join", "function"),
            ("dir", "function"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                r#"export summary to csv join(dir("exports"), "summary.csv") {"#,
                label,
                token_type,
                "sideEffect",
            );
        }
        for label in ["render", "template"] {
            assert_semantic_token_modifier(&snapshot, source, label, "workflowStep");
        }
        for label in [
            "copy", "mkdir", "move", "delete", "http", "get", "post", "put", "patch", "head",
            "request", "fetch", "download",
        ] {
            assert_semantic_token_modifier(&snapshot, source, label, "external");
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "render template file(\"report.md\") to file(\"report.html\")",
            "to",
            "keyword",
            "sideEffect",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "render template file(\"report.md\") to file(\"report.html\")",
            "to",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "rendered_template = render template args.template_source to args.rendered_output",
            "template_source",
            "property",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "rendered_template = render template args.template_source to args.rendered_output",
            "rendered_output",
            "property",
            "sideEffect",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "    template = file(\"report.md\")",
            "file",
            "function",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "    output = file(\"report.html\")",
            "file",
            "function",
            "sideEffect",
        );
        for line in [
            "copy file(\"data/template.txt\") to \"ops/copied_note.txt\"",
            "move \"ops/copied_note.txt\" to \"ops/archive/copied_note.txt\"",
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                "to",
                "keyword",
                "sideEffect",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, "to", "keyword", "external",
            );
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "copy file(\"data/template.txt\") to \"ops/copied_note.txt\"",
            "file",
            "function",
            "sideEffect",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "copy file(\"data/template.txt\") to \"ops/copied_note.txt\"",
            "file",
            "function",
            "external",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "delete dir(\"ops/tmp\")",
            "dir",
            "function",
            "sideEffect",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "delete dir(\"ops/tmp\")",
            "dir",
            "function",
            "external",
        );
        for line in [
            "response = http get url(\"https://example.org/weather\")",
            "submitted = http post url(\"https://example.org/weather\")",
            "put_response = http put url(\"https://example.org/weather\")",
            "patched = http patch url(\"https://example.org/weather\")",
            "probed = http head url(\"https://example.org/weather\")",
            "raw_request = http request url(\"https://example.org/weather\")",
            "fetched = http fetch url(\"https://example.org/weather\")",
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                "url",
                "function",
                "sideEffect",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, "url", "function", "external",
            );
        }
        for (line, method) in [
            (
                "put_response = http put url(\"https://example.org/weather\")",
                "put",
            ),
            (
                "patched = http patch url(\"https://example.org/weather\")",
                "patch",
            ),
            (
                "probed = http head url(\"https://example.org/weather\")",
                "head",
            ),
            (
                "raw_request = http request url(\"https://example.org/weather\")",
                "request",
            ),
            (
                "fetched = http fetch url(\"https://example.org/weather\")",
                "fetch",
            ),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                method,
                "keyword",
                "sideEffect",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, method, "keyword", "external",
            );
        }
        for (label, token_type) in [("to", "keyword"), ("url", "function"), ("file", "function")] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                "download url(\"https://example.org/file.csv\") to file(\"outputs/file.csv\")",
                label,
                token_type,
                "sideEffect",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                "download url(\"https://example.org/file.csv\") to file(\"outputs/file.csv\")",
                label,
                token_type,
                "external",
            );
        }
        for label in [
            "debug",
            "info",
            "warn",
            "safe",
            "repro",
            "cached",
            "stale",
            "hit",
            "miss",
            "created",
            "updated",
            "metadata_ready",
            "warnings_present",
            "diagnostics_present",
            "rk4",
            "monte_carlo",
            "source_linear_terms",
        ] {
            assert_semantic_token_type(&snapshot, source, label, "keyword");
        }
        for label in ["cached", "stale", "hit", "miss"] {
            assert_semantic_token_modifier(&snapshot, source, label, "cache");
        }
        for label in [
            "created",
            "updated",
            "metadata_ready",
            "warnings_present",
            "diagnostics_present",
        ] {
            assert_semantic_token_modifier(&snapshot, source, label, "workflowStep");
        }
        assert_semantic_token_modifier(&snapshot, source, "rk4", "solver");
        assert_semantic_token_modifier(&snapshot, source, "source_linear_terms", "solver");
        assert_semantic_token_modifier(&snapshot, source, "monte_carlo", "uncertain");
        for label in ["script", "struct"] {
            assert_semantic_token_modifier(&snapshot, source, label, "deprecated");
        }
        for label in ["LegacyScript", "LegacyArgs"] {
            assert_semantic_token_type(&snapshot, source, label, "class");
            assert_semantic_token_modifier(&snapshot, source, label, "declaration");
            assert_semantic_token_modifier(&snapshot, source, label, "deprecated");
        }
    }

    #[test]
    fn snapshot_marks_core_symbol_roles_as_semantic_tokens() {
        let source = r#"import eng.table
use eng.stats
use eng.system

const cp_water: SpecificHeat [J/kg/K] = 4180 J/kg/K

schema SensorData {
    time: DateTime [iso8601]
    T_supply: AbsoluteTemperature [degC]
}

schema WorkflowArtifactRefs {
    api_key: Secret[String]
    predictions: Table[T]
    records: Array[WeatherApiRecord]
    tags: List[String]
    flags: Bool[]
    maybe_output: Optional[DirectoryPath]
    heat_series: TimeSeries[Time]
}

args {
    input: CsvFile = file("data/sensor.csv")
}

sensor = 1 kg/s

fn coil_heat(m_dot: MassFlowRate, dT: TemperatureDelta) -> HeatRate {
    Q = m_dot * cp_water * dT
    return Q
}
"#;
        let snapshot = snapshot_for_source(Path::new("core_symbol_roles.eng"), source);

        assert_semantic_token_type(&snapshot, source, "eng.table", "namespace");
        assert_semantic_token_modifier(&snapshot, source, "eng.table", "imported");
        assert_semantic_token_modifier(&snapshot, source, "eng.table", "declaration");
        assert_semantic_token_modifier(&snapshot, source, "eng.table", "defaultLibrary");
        assert_semantic_token_type(&snapshot, source, "eng.stats", "namespace");
        assert_semantic_token_modifier(&snapshot, source, "eng.stats", "imported");
        assert_semantic_token_modifier(&snapshot, source, "eng.stats", "declaration");
        assert_semantic_token_modifier(&snapshot, source, "eng.stats", "defaultLibrary");
        assert!(!snapshot.semantic_tokens.tokens.iter().any(|token| {
            source.lines().nth(token.line).is_some_and(|line| {
                line.get(token.start..token.start + token.length) == Some("eng.stats")
                    && token.modifiers.iter().any(|modifier| modifier == "planned")
            })
        }));
        assert_semantic_token_type(&snapshot, source, "eng.system", "namespace");
        assert_semantic_token_modifier(&snapshot, source, "eng.system", "internal");
        assert_semantic_token_modifier(&snapshot, source, "eng.system", "defaultLibrary");
        assert_semantic_token_type(&snapshot, source, "cp_water", "variable");
        assert_semantic_token_modifier(&snapshot, source, "cp_water", "readonly");
        assert_semantic_token_modifier(&snapshot, source, "cp_water", "declaration");
        assert_semantic_token_type(&snapshot, source, "SensorData", "class");
        assert_semantic_token_type(&snapshot, source, "time", "property");
        assert_semantic_token_modifier(&snapshot, source, "time", "declaration");
        for label in [
            "Secret",
            "String",
            "Table",
            "T",
            "Array",
            "WeatherApiRecord",
            "List",
            "Optional",
            "DirectoryPath",
            "TimeSeries",
            "Time",
        ] {
            assert_semantic_token_type(&snapshot, source, label, "type");
        }
        assert_semantic_token_type(&snapshot, source, "input", "parameter");
        assert_semantic_token_modifier(&snapshot, source, "input", "declaration");
        assert_semantic_token_type(&snapshot, source, "sensor", "variable");
        assert_semantic_token_type(&snapshot, source, "m_dot", "parameter");
        assert_semantic_token_modifier(&snapshot, source, "m_dot", "declaration");
        assert_semantic_token_type(&snapshot, source, "Q", "variable");
        assert_semantic_token_modifier(&snapshot, source, "Q", "local");
        assert_eq!(
            semantic_token_count(&snapshot, source, "m_dot", "parameter"),
            2,
            "function parameter declaration and body reference should both be semantic tokens"
        );
        assert_eq!(
            semantic_token_count(&snapshot, source, "dT", "parameter"),
            2,
            "second function parameter declaration and body reference should both be semantic tokens"
        );
        assert_eq!(
            semantic_token_count(&snapshot, source, "Q", "variable"),
            2,
            "function local declaration and return reference should both be semantic tokens"
        );
        assert_semantic_token_on_line_without_modifier(
            &snapshot,
            source,
            "Q = m_dot",
            "m_dot",
            "parameter",
            "declaration",
        );
        assert_semantic_token_on_line_without_modifier(
            &snapshot,
            source,
            "return Q",
            "Q",
            "variable",
            "declaration",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot, source, "return Q", "return", "keyword", "local",
        );
        assert_no_semantic_token_on_line_with_empty_modifiers(
            &snapshot, source, "return Q", "return", "keyword",
        );
    }

    #[test]
    fn snapshot_marks_compiler_resolved_arithmetic_references_as_semantic_tokens() {
        let source = r#"left_power: HeatRate [kW] = 5 kW
right_power: HeatRate [kW] = 3 kW
total: HeatRate [kW] = left_power + right_power
"#;
        let snapshot = snapshot_for_source(Path::new("arithmetic_references.eng"), source);

        assert_eq!(
            semantic_token_count(&snapshot, source, "left_power", "variable"),
            2,
            "the declaration and arithmetic reference should both be semantic tokens"
        );
        assert_eq!(
            semantic_token_count(&snapshot, source, "right_power", "variable"),
            2,
            "the declaration and arithmetic reference should both be semantic tokens"
        );
        for label in ["left_power", "right_power"] {
            assert_semantic_token_on_line_without_modifier(
                &snapshot,
                source,
                "total: HeatRate",
                label,
                "variable",
                "declaration",
            );
        }
    }

    #[test]
    fn snapshot_marks_lexical_strings_and_symbol_operators_as_semantic_tokens() {
        let source = r#"print "flow {Q: .2 kW} status={coverage.status} arg={args.region}"
ratio = Q / cp_water
specific = 4180 J/kg/K
irradiance = 850 W/m^2
density = 0.12 people/m2
max_gap = 10 min
min_value = min(Q_series)
valid = Q >= 0 kW and Q != 1 kW
operator A: LinearOperator[RoomState -> Derivative[RoomState]] = [[-0.012 1/min]]
"#;
        let snapshot = snapshot_for_source(Path::new("lexical_tokens.eng"), source);

        let string_segments = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .filter(|token| token.line == 0 && token.token_type == "string")
            .filter_map(|token| semantic_token_source_text(source, token))
            .collect::<Vec<_>>();
        assert_eq!(
            string_segments,
            vec![
                "\"flow {",
                ": .",
                " ",
                "} status={",
                ".",
                "} arg={",
                ".",
                "}\""
            ]
        );
        assert_no_semantic_token_overlaps(&snapshot, "lexical_tokens.eng");
        for (label, token_type) in [
            ("Q", "variable"),
            ("2", "number"),
            ("coverage", "variable"),
            ("status", "property"),
            ("args", "parameter"),
            ("region", "property"),
        ] {
            assert_semantic_token_on_line_type(
                &snapshot,
                source,
                "print \"flow",
                label,
                token_type,
            );
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "print \"flow",
            "kW",
            "type",
            "unit",
        );
        for (line, label) in [
            ("ratio = Q / cp_water", "/"),
            ("valid = Q >= 0 kW and Q != 1 kW", "="),
            ("valid = Q >= 0 kW and Q != 1 kW", ">="),
            ("valid = Q >= 0 kW and Q != 1 kW", "!="),
            (
                "operator A: LinearOperator[RoomState -> Derivative[RoomState]]",
                "->",
            ),
            (
                "operator A: LinearOperator[RoomState -> Derivative[RoomState]]",
                "-",
            ),
        ] {
            assert_semantic_token_on_line_type(&snapshot, source, line, label, "operator");
        }

        for (line, label) in [
            ("specific =", "J/kg/K"),
            ("irradiance =", "W/m^2"),
            ("density =", "people/m2"),
            ("max_gap =", "min"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, "type", "unit",
            );
        }

        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "min_value =",
            "min",
            "function",
            "report",
        );
        for line in ["max_gap =", "operator A:"] {
            let line_index = source
                .lines()
                .position(|candidate| candidate.contains(line))
                .unwrap_or_else(|| panic!("source line `{line}` should be present"));
            assert!(
                !snapshot.semantic_tokens.tokens.iter().any(|token| {
                    token.line == line_index
                        && token.token_type == "function"
                        && source.lines().nth(token.line).is_some_and(|line| {
                            line.get(token.start..token.start + token.length) == Some("min")
                        })
                }),
                "unit token `min` on `{line}` must not also be marked as a builtin function"
            );
        }

        let unit_line = source
            .lines()
            .position(|line| line.contains("specific ="))
            .expect("unit line should be present");
        assert!(
            !snapshot.semantic_tokens.tokens.iter().any(|token| {
                token.line == unit_line
                    && token.token_type == "operator"
                    && source.lines().nth(token.line).is_some_and(|line| {
                        line.get(token.start..token.start + token.length) == Some("/")
                    })
            }),
            "semantic operator scan should not split slash-delimited unit tokens"
        );
    }

    #[test]
    fn string_tokens_split_around_utf16_interpolation_and_namespace_roles() {
        let source = concat!(
            "print \"😀 flow {args.sensor: .2 kW} done\"\r\n",
            "use \"thermal.eng\"\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("string_role_segments.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();

        let string_segments_on_line = |line_index: usize| {
            snapshot
                .semantic_tokens
                .tokens
                .iter()
                .filter(|token| token.line == line_index && token.token_type == "string")
                .filter_map(|token| semantic_token_source_text(source, token))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            string_segments_on_line(0),
            vec!["\"😀 flow {", ".", ": .", " ", "} done\""]
        );
        assert_eq!(string_segments_on_line(1), vec!["\"", "\""]);

        let assert_role =
            |line_index: usize, label: &str, token_type: &str, modifier: Option<&str>| {
                let byte_start = lines[line_index]
                    .find(label)
                    .unwrap_or_else(|| panic!("missing `{label}` on `{}`", lines[line_index]));
                let start = utf16_len(&lines[line_index][..byte_start]);
                assert!(
                    snapshot.semantic_tokens.tokens.iter().any(|token| {
                        token.line == line_index
                            && token.start == start
                            && token.length == utf16_len(label)
                            && token.token_type == token_type
                            && modifier.is_none_or(|expected| {
                                token.modifiers.iter().any(|actual| actual == expected)
                            })
                    }),
                    "`{label}` on `{}` should be {token_type} with {modifier:?}",
                    lines[line_index]
                );
            };
        assert_role(0, "args", "parameter", None);
        assert_role(0, "sensor", "property", None);
        assert_role(0, "2", "number", None);
        assert_role(0, "kW", "type", Some("unit"));
        assert_role(1, "thermal.eng", "namespace", Some("imported"));
        assert_no_semantic_token_overlaps(&snapshot, "string_role_segments.eng");
    }

    #[test]
    fn lexical_numbers_and_operators_do_not_split_atomic_semantic_tokens() {
        let source = concat!(
            "prefix = \"😀\"\r\n",
            "p95_Q_series: Ratio [1] = p95(Q_series)\r\n",
            "solver_mode = rk4\r\n",
            "expected_sha256: String = \"0123456789abcdef\"\r\n",
            "case_001: String = \"case\"\r\n",
            "sampling_mode = latin-hypercube\r\n",
            "scientific = 1.25e-3\r\n",
            "schema UnsupportedUnit {\r\n",
            "    flow: MassFlowRate [lb/s]\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("lexical_atomic_tokens.eng"), source);

        for (line, label, token_type) in [
            ("p95_Q_series:", "p95_Q_series", "variable"),
            ("p95_Q_series:", "p95", "function"),
            ("solver_mode =", "rk4", "keyword"),
            ("expected_sha256:", "expected_sha256", "variable"),
            ("case_001:", "case_001", "variable"),
            ("sampling_mode =", "latin-hypercube", "keyword"),
            ("scientific =", "1.25e-3", "number"),
            ("flow: MassFlowRate", "lb/s", "type"),
        ] {
            assert_semantic_token_on_line_type(&snapshot, source, line, label, token_type);
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "flow: MassFlowRate",
            "lb/s",
            "type",
            "unit",
        );

        for forbidden in ["95", "4", "256", "001"] {
            assert!(
                snapshot.semantic_tokens.tokens.iter().all(|token| {
                    token.token_type != "number"
                        || semantic_token_source_text(source, token) != Some(forbidden)
                }),
                "identifier or literal subrange `{forbidden}` must not be a number token"
            );
        }
        for (line_needle, operator) in [
            ("sampling_mode =", "-"),
            ("scientific =", "-"),
            ("flow: MassFlowRate", "/"),
        ] {
            assert_no_semantic_token_on_line_type(
                &snapshot,
                source,
                line_needle,
                operator,
                "operator",
            );
        }
    }

    #[test]
    fn snapshot_marks_dotted_args_paths_as_parameter_properties_without_keyword_overlay() {
        let source = r#"args {
    input: CsvFile = file("data/sensor.csv")
    output: Dir = dir("out")
}

notes_text = read text args.input
custom = calibrate(args.input, split=args.output)
"#;
        let snapshot = snapshot_for_source(Path::new("dotted_args_paths.eng"), source);

        for (line, label, token_type) in [
            ("notes_text = read text", "args", "parameter"),
            ("notes_text = read text", "input", "property"),
            ("custom = calibrate", "args", "parameter"),
            ("custom = calibrate", "input", "property"),
            ("custom = calibrate", "output", "property"),
        ] {
            assert_semantic_token_on_line_type(&snapshot, source, line, label, token_type);
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "notes_text = read text",
            "args",
            "parameter",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "notes_text = read text",
            "input",
            "property",
            "workflowStep",
        );

        for (line, label) in [
            ("notes_text = read text", "args"),
            ("notes_text = read text", "input"),
            ("custom = calibrate", "args"),
            ("custom = calibrate", "input"),
            ("custom = calibrate", "output"),
        ] {
            assert_no_semantic_token_on_line_type(&snapshot, source, line, label, "keyword");
        }
    }

    #[test]
    fn snapshot_exposes_quantity_args_units_and_native_expression_types() {
        let source = r#"args {
    power: HeatRate [kW] = 5 kW
    sigma: HeatRate [W] = 200 W
    samples: Count = 7
}

Q = args.power
Q_unc = normal(mean=args.power, std=args.sigma, samples=args.samples)
print "Q={args.power: .2 kW}"
"#;
        let snapshot = snapshot_for_source(Path::new("quantity_args.eng"), source);

        assert!(
            snapshot.diagnostics.is_empty(),
            "quantity Args should type-check in native expressions: {:?}",
            snapshot.diagnostics
        );
        for (line, unit) in [("power: HeatRate", "kW"), ("sigma: HeatRate", "W")] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, unit, "type", "unit",
            );
        }
        assert_semantic_token_on_line_type(
            &snapshot,
            source,
            "Q = args.power",
            "power",
            "property",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "print \"Q=",
            "kW",
            "type",
            "unit",
        );

        let args = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "Args" && symbol.detail == "args")
            .expect("Args Outline symbol");
        assert!(args
            .children
            .iter()
            .any(|field| field.name == "power" && field.detail == "HeatRate [kW]"));
        assert!(args
            .children
            .iter()
            .any(|field| field.name == "samples" && field.detail == "Count"));
    }

    #[test]
    fn dotted_semantic_paths_keep_segment_roles_without_overlaps() {
        let source = concat!(
            "prefix = \"😀\"\r\n",
            "use eng.stats\r\n",
            "use eng.system\r\n",
            "case_results = apply args.case_step over args.designs\r\n",
            "predictions = predict args.model_ref using study.designs\r\n",
            "split = train_test_split(study.designs, target=annual_electricity, features=[study.people_density], test=0.25, seed=7)\r\n",
            "energy = integrate(args.Q_series, over=axis.Time)\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("dotted_semantic_paths.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();

        let assert_segment = |line_index: usize,
                              label: &str,
                              occurrence: usize,
                              token_type: &str,
                              modifier: Option<&str>| {
            let line = lines[line_index];
            let byte_start = line
                .match_indices(label)
                .nth(occurrence)
                .map(|(start, _)| start)
                .unwrap_or_else(|| {
                    panic!("missing occurrence {occurrence} of `{label}` on `{line}`")
                });
            let start = utf16_len(&line[..byte_start]);
            assert!(
                snapshot.semantic_tokens.tokens.iter().any(|token| {
                    token.line == line_index
                        && token.start == start
                        && token.length == utf16_len(label)
                        && token.token_type == token_type
                        && modifier.is_none_or(|expected| {
                            token.modifiers.iter().any(|actual| actual == expected)
                        })
                }),
                "`{label}` occurrence {occurrence} on `{line}` should be {token_type} with {modifier:?}"
            );
        };

        assert_segment(1, "eng.stats", 0, "namespace", Some("imported"));
        assert_segment(2, "eng.system", 0, "namespace", Some("riskMedium"));
        assert_segment(3, "args", 0, "parameter", Some("workflowStep"));
        assert_segment(3, "case_step", 0, "function", Some("workflowStep"));
        assert_segment(4, "args", 0, "parameter", Some("model"));
        assert_segment(4, "model_ref", 0, "property", Some("model"));
        assert_segment(4, "study", 0, "variable", Some("model"));
        assert_segment(4, "designs", 0, "property", Some("model"));
        assert_segment(5, "study", 0, "variable", Some("model"));
        assert_segment(5, "designs", 0, "property", Some("model"));
        assert_segment(5, "study", 1, "variable", Some("model"));
        assert_segment(5, "people_density", 0, "property", Some("model"));
        assert_segment(6, "args", 0, "parameter", Some("solver"));
        assert_segment(6, "Q_series", 0, "property", Some("solver"));
        assert_segment(6, "axis", 0, "variable", Some("axis"));
        assert_segment(6, "Time", 0, "type", Some("axis"));

        for path in [
            "args.case_step",
            "args.model_ref",
            "study.designs",
            "study.people_density",
            "args.Q_series",
            "axis.Time",
        ] {
            assert!(
                snapshot
                    .semantic_tokens
                    .tokens
                    .iter()
                    .all(|token| semantic_token_source_text(source, token) != Some(path)),
                "dotted path `{path}` should be emitted as identifier segments"
            );
        }
        assert_no_semantic_token_overlaps(&snapshot, "dotted_semantic_paths.eng");
    }

    #[test]
    fn snapshot_does_not_repaint_identifier_labels_as_keywords() {
        let source = r#"args {
    input: CsvFile = file("data/sensor.csv")
    output: DirectoryPath = dir("outputs")
}

model = train regression designs
records = materialize cases designs
split = train_test_split(designs, test=0.25)
mode = replace
comparison = empty == missing
"#;
        let snapshot = snapshot_for_source(Path::new("identifier_labels.eng"), source);

        for (line, label) in [
            ("input: CsvFile", "input"),
            ("output: DirectoryPath", "output"),
            ("model = train", "model"),
            ("records = materialize", "records"),
            ("test=0.25", "test"),
            ("mode = replace", "mode"),
        ] {
            assert_no_semantic_token_on_line_type(&snapshot, source, line, label, "keyword");
        }
        assert_semantic_token_on_line_type(
            &snapshot,
            source,
            "records = materialize",
            "cases",
            "keyword",
        );
        assert_semantic_token_on_line_type(&snapshot, source, "comparison =", "empty", "keyword");
    }

    #[test]
    fn snapshot_keeps_structural_declarations_from_generic_variable_overlays() {
        let source = r#"schema SensorData {
    time: DateTime [iso8601]
    model_card: ModelCard
}
system RoomThermal {
    parameter C: HeatCapacity = 1200 kJ/K
}
domain Thermal package "eng.std.domains.thermal" version "0.1.0" {
    across T: AbsoluteTemperature [degC]
    through Q: HeatRate [kW]
    conservation sum(Q) = 0
}
component RoomBoundary {
    port heat: Thermal
}
component Coil {
    port heat: Thermal
    parameter UA: Conductance [W/K] = 500 W/K
}
component AmbientBoundary {
    port heat: Thermal
}
connect RoomBoundary.heat -> Coil.heat
connect Coil.heat -> AmbientBoundary.heat
"#;
        let snapshot = snapshot_for_source(Path::new("structural_declarations.eng"), source);

        for (line, label, token_type) in [
            ("    time: DateTime", "time", "property"),
            ("    model_card: ModelCard", "model_card", "property"),
            ("    parameter C:", "C", "parameter"),
            ("component RoomBoundary", "RoomBoundary", "class"),
        ] {
            assert_semantic_token_on_line_type(&snapshot, source, line, label, token_type);
            assert_no_semantic_token_on_line_type(&snapshot, source, line, label, "variable");
        }
    }

    #[test]
    fn snapshot_keeps_train_test_split_source_and_target_single_typed() {
        let source = r#"split = train_test_split(Q_coil, target=Q_coil, features=[T_supply], test=0.5, seed=7)
"#;
        let snapshot = snapshot_for_source(Path::new("train_test_split_target_tokens.eng"), source);

        assert_eq!(
            semantic_token_count(&snapshot, source, "Q_coil", "variable"),
            1,
            "the positional source operand should remain a variable token"
        );
        assert_eq!(
            semantic_token_count(&snapshot, source, "Q_coil", "property"),
            1,
            "the named target value should be a model property token"
        );
        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "train_test_split_target_tokens.eng",
        );
    }

    #[test]
    fn snapshot_keeps_dimensionless_unit_annotations_from_repainting_numbers() {
        let source = r#"x: DimensionlessNumber [1]
ratio = 1
normalized_ratio = 0.25 1
efficiency = 25%
"#;
        let snapshot = snapshot_for_source(Path::new("dimensionless_unit_annotations.eng"), source);

        assert_semantic_token_on_line_type(
            &snapshot,
            source,
            "DimensionlessNumber [1]",
            "1",
            "type",
        );
        assert_no_semantic_token_on_line_type(
            &snapshot,
            source,
            "DimensionlessNumber [1]",
            "1",
            "number",
        );
        assert_semantic_token_on_line_type(&snapshot, source, "ratio = 1", "1", "number");
        assert_no_semantic_token_on_line_type(&snapshot, source, "ratio = 1", "1", "type");
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "normalized_ratio =",
            "1",
            "type",
            "unit",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "efficiency =",
            "%",
            "type",
            "unit",
        );
        assert_semantic_token_on_line_type(&snapshot, source, "efficiency =", "25", "number");

        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "dimensionless_unit_annotations.eng",
        );
    }

    #[test]
    fn snapshot_marks_parenthesized_thermal_transmittance_units() {
        let source = r#"declared: ThermalTransmittance [W/(m2*K)] = 0.35 W/m2/K
parenthesized = 0.40 W/(m^2*K)
"#;
        let snapshot =
            snapshot_for_source(Path::new("parenthesized_thermal_transmittance.eng"), source);

        assert_semantic_token_on_line_type(
            &snapshot,
            source,
            "declared:",
            "ThermalTransmittance",
            "type",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "declared:",
            "W/(m2*K)",
            "type",
            "unit",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "parenthesized =",
            "W/(m^2*K)",
            "type",
            "unit",
        );
        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "parenthesized_thermal_transmittance.eng",
        );
    }

    #[test]
    fn workflow_sources_do_not_emit_conflicting_semantic_token_types() {
        let repo_root = repo_root_for_tests();
        for relative in [
            "examples/workflows/01_weather_api_to_standard_file/main.eng",
            "examples/workflows/02_native_surrogate_case_workflow/main.eng",
            "examples/workflows/03_uncertain_sensor_report/main.eng",
        ] {
            let path = repo_root.join(relative);
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let snapshot = snapshot_for_source(Path::new(relative), &source);
            assert_no_conflicting_semantic_token_types(&snapshot, &source, relative);
        }
    }

    #[test]
    fn example_sources_do_not_emit_generic_keyword_semantic_tokens() {
        let repo_root = repo_root_for_tests();
        let examples_root = repo_root.join("examples");
        let example_files = eng_files_under(&examples_root);
        assert!(
            !example_files.is_empty(),
            "example semantic keyword coverage should have fixtures"
        );

        let mut generic_keywords = Vec::new();
        for path in example_files {
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
            let snapshot = snapshot_for_source(&path, &source);
            let lines = source.lines().collect::<Vec<_>>();
            let relative = path.strip_prefix(&repo_root).unwrap_or(&path);
            for token in &snapshot.semantic_tokens.tokens {
                if token.token_type != "keyword" || !token.modifiers.is_empty() {
                    continue;
                }
                let token_text = lines
                    .get(token.line)
                    .and_then(|line| line.get(token.start..token.start + token.length))
                    .unwrap_or("<invalid range>");
                generic_keywords.push(format!(
                    "{}:{}:{} `{}`",
                    relative.display(),
                    token.line + 1,
                    token.start + 1,
                    token_text
                ));
            }
        }

        assert!(
            generic_keywords.is_empty(),
            "examples should not emit generic keyword semantic tokens without role modifiers:\n{}",
            generic_keywords.join("\n")
        );
    }

    #[test]
    fn snapshot_keeps_remaining_fixture_overlap_tokens_single_typed() {
        let source = r#"args {
    output: DirectoryPath = dir("outputs")
}
db = open sqlite file("outputs/results.sqlite")
persisted_runs = read sqlite db.table("runs") as ProcessResult
args_records_payload = promote json records args.records_payload as ProcessResult
write text join(args.output, "summary.txt"), "done"
designs = sample lhs
with {
    count = 2
    seed = 7
    people_density = uniform(0.03 person/m2, 0.12 person/m2)
    cooling_cop = uniform(2.5, 5.0)
}
nested_sample_preview = study.designs.row_preview
arg_sample_preview = args.designs.row_preview
derived = derive designs column annual_electricity = cooling_cop * 100 kWh
"#;
        let snapshot = snapshot_for_source(Path::new("remaining_overlap_tokens.eng"), source);
        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "remaining_overlap_tokens.eng",
        );

        assert_semantic_token_on_line_type(
            &snapshot,
            source,
            "persisted_runs = read sqlite",
            "table",
            "method",
        );
        assert_no_semantic_token_on_line_type(
            &snapshot,
            source,
            "persisted_runs = read sqlite",
            "table",
            "property",
        );
        for line in [
            "persisted_runs = read sqlite",
            "args_records_payload = promote",
        ] {
            assert_semantic_token_on_line_type(&snapshot, source, line, "ProcessResult", "class");
            assert_no_semantic_token_on_line_type(&snapshot, source, line, "ProcessResult", "type");
        }
        assert_semantic_token_on_line_type(&snapshot, source, "write text", "\"done\"", "string");
        assert_no_semantic_token_on_line_type(
            &snapshot,
            source,
            "write text",
            "\"done\"",
            "variable",
        );
        for line in ["nested_sample_preview", "arg_sample_preview"] {
            assert_semantic_token_on_line_type(&snapshot, source, line, "designs", "property");
            assert_no_semantic_token_on_line_type(&snapshot, source, line, "designs", "variable");
        }
        assert_semantic_token_on_line_type(&snapshot, source, "derived = derive", "kWh", "type");
        assert_no_semantic_token_on_line_type(
            &snapshot,
            source,
            "derived = derive",
            "kWh",
            "property",
        );
    }

    #[test]
    fn snapshot_marks_partial_db_table_targets_role_aware() {
        let source = r#"write rows to args.database.table("runs")
args_rows = read sqlite args.database.table("runs") as ProcessResult
copy file("data/template.txt") to file("outputs/template.txt")
"#;
        let snapshot = snapshot_for_source(Path::new("partial_db_table_targets.eng"), source);

        for (line, label, token_type, modifier) in [
            (
                "write rows to args.database.table",
                "write",
                "keyword",
                "db",
            ),
            (
                "write rows to args.database.table",
                "write",
                "keyword",
                "external",
            ),
            ("write rows to args.database.table", "to", "keyword", "db"),
            (
                "write rows to args.database.table",
                "args",
                "parameter",
                "db",
            ),
            (
                "write rows to args.database.table",
                "database",
                "property",
                "db",
            ),
            ("write rows to args.database.table", "table", "method", "db"),
            (
                "args_rows = read sqlite args.database.table",
                "read",
                "keyword",
                "db",
            ),
            (
                "args_rows = read sqlite args.database.table",
                "read",
                "keyword",
                "external",
            ),
            (
                "args_rows = read sqlite args.database.table",
                "as",
                "keyword",
                "db",
            ),
            (
                "args_rows = read sqlite args.database.table",
                "args",
                "parameter",
                "db",
            ),
            (
                "args_rows = read sqlite args.database.table",
                "database",
                "property",
                "db",
            ),
            (
                "args_rows = read sqlite args.database.table",
                "table",
                "method",
                "db",
            ),
            (
                "copy file(\"data/template.txt\") to file",
                "to",
                "keyword",
                "external",
            ),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, token_type, modifier,
            );
        }
        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "partial_db_table_targets.eng",
        );
    }

    #[test]
    fn snapshot_marks_connect_endpoints_as_solver_fallback() {
        let source = r#"connect zone.heat to ambient.heat
connect pump.supply to pipe.inlet
connect node.node to node.node
"#;
        let snapshot = snapshot_for_source(Path::new("connect_endpoints.eng"), source);

        for (line, label, token_type) in [
            ("connect zone.heat to ambient.heat", "to", "keyword"),
            ("connect zone.heat to ambient.heat", "zone", "variable"),
            ("connect zone.heat to ambient.heat", "heat", "property"),
            ("connect zone.heat to ambient.heat", "ambient", "variable"),
            ("connect pump.supply to pipe.inlet", "pump", "variable"),
            ("connect pump.supply to pipe.inlet", "supply", "property"),
            ("connect pump.supply to pipe.inlet", "pipe", "variable"),
            ("connect pump.supply to pipe.inlet", "inlet", "property"),
            ("connect node.node to node.node", "node", "variable"),
            ("connect node.node to node.node", "node", "property"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, token_type, "solver",
            );
        }
        assert_eq!(
            semantic_token_modifier_count(&snapshot, source, "node", "variable", "solver"),
            2
        );
        assert_eq!(
            semantic_token_modifier_count(&snapshot, source, "node", "property", "solver"),
            2
        );
        assert_no_conflicting_semantic_token_types(&snapshot, source, "connect_endpoints.eng");
    }

    #[test]
    fn snapshot_marks_equation_and_timeseries_operator_words_role_aware() {
        let source = r#"system RoomThermal {
    state T: AbsoluteTemperature = 20 degC
    equation balance:
        C * der(T) eq 0 K/s
}
Q_series: TimeSeries[Time] of HeatRate [kW] = 5 kW
"#;
        let snapshot =
            snapshot_for_source(Path::new("equation_timeseries_operator_words.eng"), source);

        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "C * der(T) eq",
            "eq",
            "keyword",
            "solver",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "TimeSeries[Time] of HeatRate",
            "of",
            "keyword",
            "timeseries",
        );
        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "equation_timeseries_operator_words.eng",
        );
    }
    #[test]
    fn snapshot_marks_validation_condition_keywords_role_aware() {
        let source = r#"schema WeatherApiRecord {
    time: DateTime index
    dry_bulb_degC: AbsoluteTemperature [degC]

    constraints {
        time is monotonic
        dry_bulb_degC between -50 degC and 60 degC
    }
}
candidates = filter stations
where {
    valid_to is none or valid_to >= date(args.year, 12, 31)
}
"#;
        let snapshot = snapshot_for_source(Path::new("validation_condition_keywords.eng"), source);

        for (line, label) in [
            ("time is monotonic", "is"),
            ("dry_bulb_degC between", "between"),
            ("dry_bulb_degC between", "and"),
            ("valid_to is none or", "is"),
            ("valid_to is none or", "none"),
            ("valid_to is none or", "or"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                label,
                "keyword",
                "validation",
            );
            assert_no_semantic_token_on_line_with_empty_modifiers(
                &snapshot, source, line, label, "keyword",
            );
        }
        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "validation_condition_keywords.eng",
        );
    }

    #[test]
    fn snapshot_marks_import_keywords_as_import_declarations() {
        let source = r#"use "thermal.eng"
import eng.table
use eng.stats
"#;
        let snapshot = snapshot_for_source(Path::new("import_keywords.eng"), source);

        for line in ["use \"thermal.eng\"", "import eng.table", "use eng.stats"] {
            let label = if line.starts_with("import") {
                "import"
            } else {
                "use"
            };
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                label,
                "keyword",
                "declaration",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, "keyword", "imported",
            );
            assert_no_semantic_token_on_line_with_empty_modifiers(
                &snapshot, source, line, label, "keyword",
            );
        }
        assert_no_conflicting_semantic_token_types(&snapshot, source, "import_keywords.eng");
    }

    #[test]
    fn import_and_const_editor_ranges_use_compiler_owned_spans() {
        let source = concat!(
            "use \"\u{1f600}/eng.stats.eng\"\r\n",
            "use eng.stats\r\n",
            "const repeated: Ratio [1] = repeated + 1\r\n",
            "const from_args: String = \"\u{1f600}\" + args.count\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("import_const_ranges.eng"), source);
        let import_target = "\u{1f600}/eng.stats.eng";
        let import_token = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .find(|token| {
                token.line == 0
                    && token.token_type == "namespace"
                    && semantic_token_source_text(source, token) == Some(import_target)
            })
            .expect("file import namespace token");
        assert_eq!(import_token.start, utf16_len("use \""));
        assert_eq!(import_token.length, utf16_len(import_target));
        assert!(import_token
            .modifiers
            .iter()
            .any(|modifier| modifier == "declaration"));

        let const_declaration = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .find(|token| {
                token.line == 2
                    && token.token_type == "variable"
                    && semantic_token_source_text(source, token) == Some("repeated")
                    && token
                        .modifiers
                        .iter()
                        .any(|modifier| modifier == "declaration")
            })
            .expect("const declaration token");
        assert_eq!(const_declaration.start, utf16_len("const "));
        for (label, modifier) in [("Ratio", "quantity"), ("1", "unit")] {
            assert!(snapshot.semantic_tokens.tokens.iter().any(|token| {
                token.line == 2
                    && token.token_type == "type"
                    && semantic_token_source_text(source, token) == Some(label)
                    && token
                        .modifiers
                        .iter()
                        .any(|candidate| candidate == modifier)
            }));
        }

        let import_symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == import_target)
            .expect("file import document symbol");
        assert_eq!(import_symbol.selection_line, 0);
        assert_eq!(import_symbol.selection_character, utf16_len("use \""));
        let const_symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "repeated")
            .expect("const document symbol");
        assert_eq!(const_symbol.selection_line, 2);
        assert_eq!(const_symbol.selection_character, utf16_len("const "));

        let import_diagnostic = snapshot
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "E-IMPORT-004")
            .expect("missing file import diagnostic");
        assert_eq!(import_diagnostic.line, 1);
        assert_eq!(import_diagnostic.start_character, utf16_len("use \""));
        assert_eq!(
            import_diagnostic.end_character,
            utf16_len("use \"") + utf16_len(import_target)
        );

        let const_diagnostic = snapshot
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "E-CONST-ARGS-001")
            .expect("const expression diagnostic");
        let const_line = source.lines().nth(3).expect("const diagnostic line");
        let expression_start = const_line.find('=').expect("const equals") + 1;
        let expression_start = expression_start
            + const_line[expression_start..]
                .find(|character: char| !character.is_whitespace())
                .expect("const expression start");
        assert_eq!(const_diagnostic.line, 4);
        assert_eq!(
            const_diagnostic.start_character,
            utf16_len(&const_line[..expression_start])
        );
        assert_eq!(const_diagnostic.end_character, utf16_len(const_line));
    }

    #[test]
    fn function_signature_editor_ranges_use_compiler_owned_spans() {
        let source = concat!(
            "fn repeated(meta: Object[\"\u{1f600}\"], repeated: Ratio [1]) -> Ratio [1] {\r\n",
            "    return repeated\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("function_signature_ranges.eng"), source);
        let signature = source.lines().next().expect("function signature");
        let parameter_prefix = "fn repeated(meta: Object[\"\u{1f600}\"], ";
        let parameter_token = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .find(|token| {
                token.line == 0
                    && token.token_type == "parameter"
                    && token.start == utf16_len(parameter_prefix)
                    && semantic_token_source_text(source, token) == Some("repeated")
            })
            .expect("repeated parameter declaration token");
        assert!(parameter_token
            .modifiers
            .iter()
            .any(|modifier| modifier == "declaration"));

        let ratio_starts = signature
            .match_indices("Ratio")
            .map(|(start, _)| utf16_len(&signature[..start]))
            .collect::<Vec<_>>();
        let emitted_ratio_starts = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .filter(|token| {
                token.line == 0
                    && token.token_type == "type"
                    && semantic_token_source_text(source, token) == Some("Ratio")
                    && token
                        .modifiers
                        .iter()
                        .any(|modifier| modifier == "quantity")
            })
            .map(|token| token.start)
            .collect::<Vec<_>>();
        assert_eq!(emitted_ratio_starts, ratio_starts);

        let unit_starts = signature
            .match_indices("[1]")
            .map(|(start, _)| utf16_len(&signature[..start + 1]))
            .collect::<Vec<_>>();
        let emitted_unit_starts = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .filter(|token| {
                token.line == 0
                    && token.token_type == "type"
                    && semantic_token_source_text(source, token) == Some("1")
                    && token.modifiers.iter().any(|modifier| modifier == "unit")
            })
            .map(|token| token.start)
            .collect::<Vec<_>>();
        assert_eq!(emitted_unit_starts, unit_starts);

        let function_symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "repeated")
            .expect("function document symbol");
        assert_eq!(function_symbol.selection_line, 0);
        assert_eq!(function_symbol.selection_character, utf16_len("fn "));
        let parameter_symbol = function_symbol
            .children
            .iter()
            .find(|symbol| symbol.name == "repeated")
            .expect("parameter document symbol");
        assert_eq!(parameter_symbol.selection_line, 0);
        assert_eq!(
            parameter_symbol.selection_character,
            utf16_len(parameter_prefix)
        );

        let invalid_source = concat!(
            "fn invalid(meta: Object[\"\u{1f600}\"], value: MissingParam [1]) -> MissingReturn [1] {\r\n",
            "    return value\r\n",
            "}\r\n",
        );
        let invalid_snapshot = snapshot_for_source(
            Path::new("invalid_function_signature_ranges.eng"),
            invalid_source,
        );
        let invalid_signature = invalid_source.lines().next().expect("invalid signature");
        for (code, label) in [
            ("E-FN-TYPE-001", "MissingReturn"),
            ("E-FN-TYPE-002", "MissingParam"),
        ] {
            let diagnostic = invalid_snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code} diagnostic"));
            let byte_start = invalid_signature.find(label).expect("diagnostic label");
            assert_eq!(diagnostic.line, 1);
            assert_eq!(
                diagnostic.start_character,
                utf16_len(&invalid_signature[..byte_start])
            );
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&invalid_signature[..byte_start + label.len()])
            );
        }
    }

    #[test]
    fn function_return_diagnostics_use_compiler_owned_expression_spans() {
        let source = concat!(
            "fn duplicate(value: Ratio [1]) -> Ratio [1] {\r\n",
            "    return value\r\n",
            "    return value + 1\r\n",
            "}\r\n",
            "fn unresolved(value: HeatRate [W]) -> HeatRate [W] {\r\n",
            "    return \"\u{1f600}\" + missing\r\n",
            "}\r\n",
            "fn mismatched(value: Ratio [1]) -> HeatRate [W] {\r\n",
            "    return value + 0\r\n",
            "}\r\n",
            "fn no_return(value: Ratio [1]) -> Ratio [1] {\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("function_return_ranges.eng"), source);
        for (code, line_fragment, label) in [
            ("E-FN-RETURN-001", "return value + 1", "value + 1"),
            ("E-FN-RETURN-002", "fn no_return(value:", "no_return"),
            (
                "E-FN-RETURN-003",
                "return \"\u{1f600}\" + missing",
                "\"\u{1f600}\" + missing",
            ),
            ("E-FN-RETURN-004", "return value + 0", "value + 0"),
        ] {
            let line_index = source
                .lines()
                .position(|line| line.contains(line_fragment))
                .unwrap_or_else(|| panic!("missing line for {code}"));
            let line = source.lines().nth(line_index).expect("diagnostic line");
            let byte_start = line.find(label).expect("diagnostic label");
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code} diagnostic"));
            assert_eq!(diagnostic.line, line_index + 1);
            assert_eq!(diagnostic.start_character, utf16_len(&line[..byte_start]));
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + label.len()])
            );
        }
    }

    #[test]
    fn snapshot_marks_contextual_constant_literals_role_aware() {
        let source = r#"Q_dist = distribution(kind=normal, mean=10 kW, std=1 kW)
Q_unc = propagate(Q_dist, method=linear)
reg_model = regression(split, algorithm=linear)
with {
    uncertainty = linear
}
"#;
        let snapshot = snapshot_for_source(Path::new("contextual_constant_literals.eng"), source);

        for (line, label, modifier) in [
            ("propagate(Q_dist, method=linear)", "linear", "uncertain"),
            ("regression(split, algorithm=linear)", "linear", "model"),
            ("uncertainty = linear", "linear", "uncertain"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, "keyword", modifier,
            );
        }
        for (line, label) in [
            ("propagate(Q_dist, method=linear)", "linear"),
            ("regression(split, algorithm=linear)", "linear"),
            ("uncertainty = linear", "linear"),
        ] {
            assert_no_semantic_token_on_line_with_empty_modifiers(
                &snapshot, source, line, label, "keyword",
            );
        }
        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "contextual_constant_literals.eng",
        );
    }

    #[test]
    fn snapshot_marks_time_alignment_options_role_aware() {
        let source = r#"aligned = resample measured.T_zone to simulated.T_zone
with {
    method = linear
    tolerance = 5 min
    target_step = 10 min
}
"#;
        let snapshot = snapshot_for_source(Path::new("time_alignment_options.eng"), source);

        for (line, label, token_type) in [
            ("with {", "with", "keyword"),
            ("method = linear", "method", "property"),
            ("method = linear", "linear", "keyword"),
            ("tolerance = 5 min", "tolerance", "property"),
            ("target_step = 10 min", "target_step", "property"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                label,
                token_type,
                "timeseries",
            );
        }
        assert_no_semantic_token_on_line_with_empty_modifiers(
            &snapshot,
            source,
            "method = linear",
            "linear",
            "keyword",
        );
        assert_no_conflicting_semantic_token_types(&snapshot, source, "time_alignment_options.eng");
    }

    #[test]
    fn inline_with_option_tokens_stay_inside_compiler_owned_spans() {
        let source = concat!(
            "cases = materialize cases designs\r\n",
            "rendered = apply case_template over cases\r\n",
            "with { template = file(\"😀output\"); output = join(args.output, \"template\"); values = cases }\r\n",
            "rows = collect results rendered\r\n",
            "db = open sqlite file(\"out.db\")\r\n",
            "write rows to db.table(\"records\")\r\n",
            "with { key = \"😀append\"; mode = append; transaction = commit }\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("inline_with_option_spans.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();
        let first_line_index = 2usize;
        let first_line = lines[first_line_index];
        let second_line_index = 6usize;
        let second_line = lines[second_line_index];

        let output_string_byte = first_line.find("output\"").expect("string output");
        let output_key_byte = first_line.find("; output =").expect("output option") + 2;
        let file_byte = first_line.find("file").expect("template file helper");
        let join_byte = first_line.find("join").expect("output join helper");
        let append_string_byte = second_line.find("append\"").expect("string append");
        let append_value_byte = second_line.rfind("append").expect("append value");
        let mode_key_byte = second_line.find("; mode =").expect("mode option") + 2;

        let token_at =
            |line_index: usize, line: &str, byte_start: usize, label: &str, token_type: &str| {
                let start = utf16_len(&line[..byte_start]);
                snapshot.semantic_tokens.tokens.iter().find(|token| {
                    token.line == line_index
                        && token.start == start
                        && token.length == utf16_len(label)
                        && token.token_type == token_type
                })
            };

        let output_key = token_at(
            first_line_index,
            first_line,
            output_key_byte,
            "output",
            "property",
        )
        .expect("output key token");
        assert!(output_key
            .modifiers
            .iter()
            .any(|modifier| modifier == "sideEffect"));
        assert!(output_key
            .modifiers
            .iter()
            .any(|modifier| modifier == "workflowStep"));
        assert!(
            token_at(
                first_line_index,
                first_line,
                output_string_byte,
                "output",
                "property",
            )
            .is_none(),
            "text inside the earlier string must not receive the later option-key token"
        );

        let file = token_at(first_line_index, first_line, file_byte, "file", "function")
            .expect("file helper token");
        assert!(file
            .modifiers
            .iter()
            .any(|modifier| modifier == "workflowStep"));
        assert!(
            !file
                .modifiers
                .iter()
                .any(|modifier| modifier == "sideEffect"),
            "the template helper must not inherit output-option side-effect modifiers"
        );
        let join = token_at(first_line_index, first_line, join_byte, "join", "function")
            .expect("join helper token");
        assert!(join
            .modifiers
            .iter()
            .any(|modifier| modifier == "sideEffect"));
        assert!(join
            .modifiers
            .iter()
            .any(|modifier| modifier == "workflowStep"));

        let append = token_at(
            second_line_index,
            second_line,
            append_value_byte,
            "append",
            "keyword",
        )
        .expect("append value token");
        assert!(append.modifiers.iter().any(|modifier| modifier == "db"));
        assert_ne!(
            append.start, append_value_byte,
            "the non-BMP prefix should require UTF-16 conversion"
        );
        assert!(
            token_at(
                second_line_index,
                second_line,
                append_string_byte,
                "append",
                "keyword",
            )
            .is_none(),
            "text inside the earlier string must not receive the later enum-value token"
        );
        let mode = token_at(
            second_line_index,
            second_line,
            mode_key_byte,
            "mode",
            "property",
        )
        .expect("mode key token");
        assert!(mode.modifiers.iter().any(|modifier| modifier == "db"));

        let output_symbol = snapshot
            .document_symbols
            .iter()
            .flat_map(|symbol| symbol.children.iter())
            .find(|symbol| symbol.name == "output")
            .expect("output option outline symbol");
        assert_eq!(output_symbol.selection_line, first_line_index);
        assert_eq!(
            output_symbol.selection_character,
            utf16_len(&first_line[..output_key_byte])
        );
        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "inline_with_option_spans.eng",
        );
    }

    #[test]
    fn write_sources_prefer_compiler_spans_over_keyword_fallbacks() {
        let source = concat!(
            "samples = sample lhs\r\n",
            "with { count = 1; seed = 7; x = uniform(0, 1) }\r\n",
            "records = materialize cases samples\r\n",
            "write text \"😀records.txt\", records\r\n",
            "db = open sqlite file(\"out.db\")\r\n",
            "write records to db.table(\"records\")\r\n",
            "with { mode = append; transaction = commit }\r\n",
            "promoted = promote json records payload.records as Row\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("write_source_spans.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();

        for (line_index, required_modifier) in [(3usize, "sideEffect"), (5usize, "db")] {
            let line = lines[line_index];
            let byte_start = if line_index == 3 {
                line.rfind("records").expect("text write source")
            } else {
                line.find("records").expect("DB write source")
            };
            let start = utf16_len(&line[..byte_start]);
            let tokens = snapshot
                .semantic_tokens
                .tokens
                .iter()
                .filter(|token| {
                    token.line == line_index
                        && token.start == start
                        && token.length == utf16_len("records")
                })
                .collect::<Vec<_>>();
            assert_eq!(
                tokens
                    .iter()
                    .filter(|token| token.token_type == "variable")
                    .count(),
                1,
                "write source on line {line_index} should have one variable token: {tokens:#?}"
            );
            let variable = tokens
                .iter()
                .find(|token| token.token_type == "variable")
                .expect("write source variable token");
            assert!(variable
                .modifiers
                .iter()
                .any(|modifier| modifier == required_modifier));
            assert!(variable
                .modifiers
                .iter()
                .any(|modifier| modifier == "workflowStep"));
            assert!(
                tokens.iter().all(|token| token.token_type != "keyword"),
                "lexical keyword fallback must yield to the exact write-source span"
            );
            if line_index == 3 {
                assert_ne!(
                    variable.start, byte_start,
                    "the non-BMP path prefix should require UTF-16 conversion"
                );
            }
        }

        let keyword_line_index = 7usize;
        let keyword_line = lines[keyword_line_index];
        let keyword_byte = keyword_line.find("records").expect("records keyword");
        let keyword_start = utf16_len(&keyword_line[..keyword_byte]);
        let keyword_tokens = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .filter(|token| {
                token.line == keyword_line_index
                    && token.start == keyword_start
                    && token.length == utf16_len("records")
            })
            .collect::<Vec<_>>();
        assert!(keyword_tokens.iter().any(|token| {
            token.token_type == "keyword"
                && token
                    .modifiers
                    .iter()
                    .any(|modifier| modifier == "workflowStep")
        }));
        assert!(keyword_tokens
            .iter()
            .all(|token| token.token_type != "variable"));
        assert_no_conflicting_semantic_token_types(&snapshot, source, "write_source_spans.eng");
    }

    #[test]
    fn soft_keyword_aliases_and_ml_sources_prefer_compiler_spans() {
        let source = concat!(
            "designs = sample lhs\r\n",
            "with { count = 1; seed = 7; x = uniform(0, 1) }\r\n",
            "records = materialize cases designs\r\n",
            "records_alias = records\r\n",
            "model = train regression records\r\n",
            "model_alias = model\r\n",
            "predictions = predict model using records\r\n",
            "promoted = promote json records payload.records as Row\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("soft_keyword_operand_spans.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();

        let cases: &[(usize, &str, &[&str])] = &[
            (3, "records", &["workflowStep"]),
            (4, "records", &["workflowStep", "model"]),
            (5, "model", &["model"]),
            (6, "records", &["workflowStep", "model"]),
        ];
        for &(line_index, label, required_modifiers) in cases {
            let line = lines[line_index];
            let byte_start = line.rfind(label).expect("soft-keyword operand");
            let start = utf16_len(&line[..byte_start]);
            let tokens = snapshot
                .semantic_tokens
                .tokens
                .iter()
                .filter(|token| {
                    token.line == line_index
                        && token.start == start
                        && token.length == utf16_len(label)
                })
                .collect::<Vec<_>>();
            assert_eq!(
                tokens
                    .iter()
                    .filter(|token| token.token_type == "variable")
                    .count(),
                1,
                "soft-keyword operand on line {line_index} should be one variable: {tokens:#?}"
            );
            assert!(tokens.iter().all(|token| token.token_type != "keyword"));
            let variable = tokens
                .iter()
                .find(|token| token.token_type == "variable")
                .expect("soft-keyword variable token");
            for &modifier in required_modifiers {
                assert!(
                    variable
                        .modifiers
                        .iter()
                        .any(|candidate| candidate == modifier),
                    "missing {modifier} on {variable:#?}"
                );
            }
        }

        let grammar_line_index = 7usize;
        let grammar_line = lines[grammar_line_index];
        let grammar_byte = grammar_line
            .find("records")
            .expect("records grammar keyword");
        let grammar_start = utf16_len(&grammar_line[..grammar_byte]);
        let grammar_tokens = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .filter(|token| {
                token.line == grammar_line_index
                    && token.start == grammar_start
                    && token.length == utf16_len("records")
            })
            .collect::<Vec<_>>();
        assert!(grammar_tokens.iter().any(|token| {
            token.token_type == "keyword"
                && token
                    .modifiers
                    .iter()
                    .any(|modifier| modifier == "workflowStep")
        }));
        assert!(grammar_tokens
            .iter()
            .all(|token| token.token_type != "variable"));
        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "soft_keyword_operand_spans.eng",
        );
    }

    #[test]
    fn ml_argument_tokens_do_not_repaint_repeated_binding_names() {
        let source = concat!(
            "note = \"😀 target algorithm annual_electricity people_density\"\r\n",
            "designs = sample lhs\r\n",
            "with { count = 1; seed = 7; x = uniform(0, 1) }\r\n",
            "target = train regression designs\r\n",
            "with {\r\n",
            "    target = annual_electricity # target\r\n",
            "    features = [people_density] // people_density\r\n",
            "    algorithm = linear\r\n",
            "    test = 0.25\r\n",
            "    seed = 7\r\n",
            "}\r\n",
            "algorithm = train regression designs\r\n",
            "with { y = annual_electricity; x = [people_density]; test = 0.25; seed = 9 }\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("ml_argument_token_spans.eng"), source);

        for (line_text, binding) in [
            ("target = train regression designs", "target"),
            ("algorithm = train regression designs", "algorithm"),
        ] {
            let line = source
                .lines()
                .position(|line| line == line_text)
                .expect("model binding line");
            let tokens = snapshot
                .semantic_tokens
                .tokens
                .iter()
                .filter(|token| {
                    token.line == line && token.start == 0 && token.length == utf16_len(binding)
                })
                .collect::<Vec<_>>();
            assert_eq!(
                tokens.len(),
                1,
                "binding token should be atomic: {tokens:#?}"
            );
            assert_eq!(tokens[0].token_type, "variable");
            assert!(tokens[0]
                .modifiers
                .iter()
                .any(|modifier| modifier == "declaration"));
            assert!(tokens[0]
                .modifiers
                .iter()
                .any(|modifier| modifier == "model"));
        }

        for (line, label) in [
            ("    target = annual_electricity # target", "target"),
            (
                "    features = [people_density] // people_density",
                "features",
            ),
            ("    algorithm = linear", "algorithm"),
            (
                "    target = annual_electricity # target",
                "annual_electricity",
            ),
            (
                "    features = [people_density] // people_density",
                "people_density",
            ),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, "property", "model",
            );
        }
        assert_no_semantic_token_overlaps(&snapshot, "ml_argument_token_spans.eng");
    }

    #[test]
    fn uncertainty_argument_tokens_do_not_repaint_repeated_binding_names() {
        let source = concat!(
            "note = \"😀 method kind Q_source quadratic triangular\"\r\n",
            "Q_source = normal(mean=4 kW, std=0.4 kW, samples=9)\r\n",
            "method = propagate(Q_source, method=quadratic, scale=args.scale)\r\n",
            "kind = distribution(kind=triangular, mean=args.cooling_mean, std=args.cooling_std)\r\n",
        );
        let snapshot =
            snapshot_for_source(Path::new("uncertainty_argument_token_spans.eng"), source);

        for (line_text, binding) in [
            (
                "method = propagate(Q_source, method=quadratic, scale=args.scale)",
                "method",
            ),
            (
                "kind = distribution(kind=triangular, mean=args.cooling_mean, std=args.cooling_std)",
                "kind",
            ),
        ] {
            let line = source
                .lines()
                .position(|line| line == line_text)
                .expect("uncertainty binding line");
            let tokens = snapshot
                .semantic_tokens
                .tokens
                .iter()
                .filter(|token| {
                    token.line == line && token.start == 0 && token.length == utf16_len(binding)
                })
                .collect::<Vec<_>>();
            assert_eq!(
                tokens.len(),
                1,
                "binding token should be atomic: {tokens:#?}"
            );
            assert_eq!(tokens[0].token_type, "variable");
            assert!(tokens[0]
                .modifiers
                .iter()
                .any(|modifier| modifier == "declaration"));
            assert!(tokens[0]
                .modifiers
                .iter()
                .any(|modifier| modifier == "uncertain"));
        }

        for (line_text, label) in [
            (
                "method = propagate(Q_source, method=quadratic, scale=args.scale)",
                "method",
            ),
            (
                "kind = distribution(kind=triangular, mean=args.cooling_mean, std=args.cooling_std)",
                "kind",
            ),
        ] {
            let line_index = source
                .lines()
                .position(|line| line == line_text)
                .expect("uncertainty argument line");
            let byte_start = line_text.rfind(label).expect("repeated argument key");
            let start = utf16_len(&line_text[..byte_start]);
            let token = snapshot
                .semantic_tokens
                .tokens
                .iter()
                .find(|token| {
                    token.line == line_index
                        && token.start == start
                        && token.length == utf16_len(label)
                })
                .expect("exact uncertainty argument key token");
            assert_eq!(token.token_type, "property");
            assert!(token
                .modifiers
                .iter()
                .any(|modifier| modifier == "uncertain"));
        }

        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "method = propagate",
            "Q_source",
            "variable",
            "uncertain",
        );
        for (line, value) in [
            ("method = propagate", "quadratic"),
            ("kind = distribution", "triangular"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                value,
                "keyword",
                "uncertain",
            );
        }
        assert_no_semantic_token_overlaps(&snapshot, "uncertainty_argument_token_spans.eng");
    }

    #[test]
    fn snapshot_marks_domain_conservation_shared_keyword_role_aware() {
        let source = r#"domain PositionOnly {
    across x: Length [m]
    conservation x is shared at connected ports
}
"#;
        let snapshot = snapshot_for_source(Path::new("domain_conservation_shared.eng"), source);
        let line = "conservation x is shared at connected ports";

        assert_semantic_token_on_line_with_modifier(
            &snapshot, source, line, "is", "keyword", "solver",
        );
        assert_no_semantic_token_on_line_with_empty_modifiers(
            &snapshot, source, line, "is", "keyword",
        );
    }

    #[test]
    fn snapshot_marks_declaration_keywords_as_declarations() {
        let source = r#"domain Thermal package "eng.std.domains.thermal" version "0.1.0" {
}
schema SensorData {
}
class Zone {
    method label() -> String = self.name
}
fn heat() -> HeatRate [kW] {
    return 1 kW
}
component RoomBoundary {
}
system RoomThermal {
}
"#;
        let snapshot = snapshot_for_source(Path::new("declaration_keywords.eng"), source);

        for (line, label) in [
            ("domain Thermal package", "domain"),
            ("domain Thermal package", "package"),
            ("domain Thermal package", "version"),
            ("schema SensorData", "schema"),
            ("class Zone", "class"),
            ("method label", "method"),
            ("fn heat", "fn"),
            ("component RoomBoundary", "component"),
            ("system RoomThermal", "system"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                label,
                "keyword",
                "declaration",
            );
        }
    }
    #[test]
    fn snapshot_marks_partial_clause_keywords_role_aware() {
        let source = r#"sorted = sort args.designs by cooling_cop desc
joined = join study.designs with model.predictions
summarize Q_total_unc by [mean, time_weighted_mean, p90, p95]
plot sim.x and sim.y and sim.z and sim.total over Time
show rmse_T as K
Q_total as kWh with ".2"
"#;
        let snapshot = snapshot_for_source(Path::new("partial_clause_keywords.eng"), source);

        for (line, label, modifier) in [
            ("sorted = sort args.designs by", "by", "workflowStep"),
            ("joined = join study.designs with", "with", "workflowStep"),
            ("summarize Q_total_unc by", "by", "report"),
            ("plot sim.x and sim.y", "and", "report"),
            ("show rmse_T as K", "as", "report"),
            ("Q_total as kWh with", "as", "report"),
            ("Q_total as kWh with", "with", "report"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, "keyword", modifier,
            );
        }
        assert_eq!(
            semantic_token_modifier_count(&snapshot, source, "and", "keyword", "report"),
            3,
            "every plot `and` connector should keep report coloring"
        );
        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "partial_clause_keywords.eng",
        );
    }
    #[test]
    fn snapshot_keeps_export_summary_and_plot_and_as_keywords_not_variables() {
        let source = r#"Q: HeatRate [kW] = 1 kW
export summary to csv "summary.csv" {
    Q as kW with ".1"
}
Q_series: TimeSeries[Time] of HeatRate [kW] = 1 kW
Q_total_unc: TimeSeries[Time] of HeatRate [kW] = 2 kW
report {
    plot Q_series and Q_total_unc over Time
}
"#;
        let snapshot = snapshot_for_source(Path::new("keyword_connectors.eng"), source);

        for (line, label) in [
            ("export summary to csv", "summary"),
            ("    Q as kW with \".1\"", "as"),
            ("    Q as kW with \".1\"", "with"),
            ("    plot Q_series and Q_total_unc over Time", "and"),
        ] {
            assert_semantic_token_on_line_type(&snapshot, source, line, label, "keyword");
            assert_no_semantic_token_on_line_type(&snapshot, source, line, label, "variable");
        }
        for label in ["as", "with"] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                "    Q as kW with \".1\"",
                label,
                "keyword",
                "report",
            );
        }
    }

    #[test]
    fn snapshot_keeps_model_operands_as_variables_not_keywords() {
        let source = r#"model = train regression designs
metrics = evaluate(model)
card = model_card(model)
predictions = predict model using designs
catalog_probe = model
"#;
        let snapshot = snapshot_for_source(Path::new("model_operands.eng"), source);

        for line in [
            "metrics = evaluate(model)",
            "card = model_card(model)",
            "predictions = predict model using designs",
            "catalog_probe = model",
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, "model", "variable", "model",
            );
            assert_no_semantic_token_on_line_type(&snapshot, source, line, "model", "keyword");
        }
    }

    #[test]
    fn snapshot_keeps_write_formats_as_keywords_not_functions() {
        let source = r#"Q: HeatRate [kW] = 1 kW
write text file("outputs/summary.txt"), Q
"#;
        let snapshot = snapshot_for_source(Path::new("write_format_keywords.eng"), source);

        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "write text",
            "text",
            "keyword",
            "sideEffect",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "write text",
            "text",
            "keyword",
            "workflowStep",
        );
        assert_no_semantic_token_on_line_type(&snapshot, source, "write text", "text", "function");
    }

    #[test]
    fn snapshot_marks_scalar_math_and_predictor_calls_as_builtins() {
        let source = r#"signal = 1
sqrt_value = sqrt(4)
exp_value = exp(1)
ln_value = ln(1)
sin_value = sin(0)
cos_value = cos(0)
tan_value = tan(0)
asin_value = asin(0)
acos_value = acos(1)
atan_value = atan(1)
predictor_value = predictor(signal)
predict_alias_value = predict(signal)
"#;
        let snapshot = snapshot_for_source(Path::new("math_predictor_builtins.eng"), source);

        for &label in DIMENSIONLESS_MATH_FUNCTIONS {
            assert_semantic_token_type(&snapshot, source, label, "function");
            assert_semantic_token_modifier(&snapshot, source, label, "defaultLibrary");
            let completion = snapshot
                .completions
                .iter()
                .find(|completion| completion.label == label)
                .unwrap_or_else(|| panic!("missing math completion `{label}`"));
            assert_eq!(completion.kind, "function");
        }
        for name in [
            "sqrt_value",
            "exp_value",
            "ln_value",
            "sin_value",
            "cos_value",
            "tan_value",
            "asin_value",
            "acos_value",
            "atan_value",
        ] {
            let hover = snapshot
                .hovers
                .iter()
                .find(|hover| hover.name == name)
                .unwrap_or_else(|| panic!("missing typed math hover `{name}`"));
            assert_eq!(hover.quantity_kind, "DimensionlessNumber");
            assert_eq!(hover.display_unit, "1");
        }
        let sqrt_completion = snapshot
            .completions
            .iter()
            .find(|completion| completion.label == "sqrt")
            .expect("sqrt completion");
        assert!(sqrt_completion
            .detail
            .contains("sqrt(value: DimensionlessNumber [1]) -> DimensionlessNumber [1]"));
        for (line, label) in [
            ("predictor_value", "predictor"),
            ("predict_alias_value", "predict"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, "function", "solver",
            );
            assert_no_semantic_token_on_line_type(&snapshot, source, line, label, "keyword");
        }
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "predictor" && completion.kind == "function"));
    }

    #[test]
    fn dimensionless_math_diagnostics_use_exact_utf16_ranges() {
        let source = concat!(
            "length = 1 m\r\n",
            "bad_dimension = sqrt(length)\r\n",
            "bad_arity = exp(0, 1)\r\n",
            "bad_argument = cos(\"\u{1f527}\" + missing)\r\n",
            "bad_result: HeatRate [W] = sin(0)\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("dimensionless_math_diagnostics.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();

        for (line_index, code, expected) in [
            (1, "E-MATH-DIM-001", "length"),
            (2, "E-MATH-CALL-001", "exp"),
            (3, "E-MATH-ARG-001", "\"\u{1f527}\" + missing"),
            (4, "E-MATH-RESULT-001", "sin(0)"),
        ] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.line == line_index + 1 && diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:#?}", snapshot.diagnostics));
            let line = lines[line_index];
            let byte_start = line
                .find(expected)
                .unwrap_or_else(|| panic!("missing `{expected}` in `{line}`"));
            assert_eq!(
                diagnostic.start_character,
                utf16_len(&line[..byte_start]),
                "{code} start"
            );
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + expected.len()]),
                "{code} end"
            );
        }
        for name in ["bad_dimension", "bad_arity", "bad_argument"] {
            assert!(
                snapshot.hovers.iter().all(|hover| hover.name != name),
                "invalid math binding `{name}` must not expose a typed hover"
            );
        }
    }

    #[test]
    fn native_date_diagnostics_use_exact_utf16_ranges() {
        let source = concat!(
            "bad_arity = date(2026, 1)\r\n",
            "bad_argument = date(\"\u{1f527}\" + missing, 1, 1)\r\n",
            "bad_month = date(2026, 13, 1)\r\n",
            "bad_day = date(1900, 2, 29)\r\n",
            "bad_result: String = date(2026, 1, 1)\r\n",
            "print \"bad={date(2026, 2, 29)}\"\r\n",
            "filtered = filter rows\r\n",
            "where {\r\n",
            "    valid_from <= date(2026, 4, 31)\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("native_date_diagnostics.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();

        for (line_index, code, expected) in [
            (0, "E-DATE-CALL-001", "date"),
            (1, "E-DATE-ARG-001", "\"\u{1f527}\" + missing"),
            (2, "E-DATE-VALUE-001", "13"),
            (3, "E-DATE-VALUE-001", "29"),
            (4, "E-DATE-RESULT-001", "date(2026, 1, 1)"),
            (5, "E-DATE-VALUE-001", "29"),
            (8, "E-DATE-VALUE-001", "31"),
        ] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.line == line_index + 1 && diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:#?}", snapshot.diagnostics));
            let line = lines[line_index];
            let byte_start = line
                .find(expected)
                .unwrap_or_else(|| panic!("missing `{expected}` in `{line}`"));
            assert_eq!(
                diagnostic.start_character,
                utf16_len(&line[..byte_start]),
                "{code} start"
            );
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + expected.len()]),
                "{code} end"
            );
        }
        for name in ["bad_arity", "bad_argument", "bad_month", "bad_day"] {
            assert!(
                snapshot.hovers.iter().all(|hover| hover.name != name),
                "invalid Date binding `{name}` must not expose a typed hover"
            );
        }
    }

    #[test]
    fn invalid_table_temporal_literals_use_exact_utf16_rhs_ranges() {
        let root = std::env::temp_dir().join(format!(
            "englang-lsp-table-temporal-values-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("data")).expect("data dir");
        std::fs::write(
            root.join("data").join("rows.csv"),
            "label,day,timestamp\ndemo,2024-02-29,2024-02-29T00:00:00Z\n",
        )
        .expect("temporal rows csv");
        let path = root.join("main.eng");
        let source = concat!(
            "schema TemporalRow {\r\n",
            "    label: String\r\n",
            "    day: Date\r\n",
            "    timestamp: DateTime\r\n",
            "}\r\n\r\n",
            "args {\r\n",
            "    rows_path: CsvFile = file(\"data/rows.csv\")\r\n",
            "}\r\n\r\n",
            "rows = promote csv args.rows_path as TemporalRow\r\n",
            "invalid = filter rows\r\n",
            "where {\r\n",
            "    label == \"🔧\" or day >= \"2024-02-30\"\r\n",
            "    timestamp < \"2024-01-01T00:00:00\"\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(&path, source);
        let lines = source.lines().collect::<Vec<_>>();

        for (line_index, expected) in [(13, "\"2024-02-30\""), (14, "\"2024-01-01T00:00:00\"")] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| {
                    diagnostic.line == line_index + 1
                        && diagnostic.code == "E-TABLE-PREDICATE-VALUE"
                })
                .unwrap_or_else(|| {
                    panic!(
                        "missing temporal value diagnostic: {:#?}",
                        snapshot.diagnostics
                    )
                });
            let line = lines[line_index];
            let byte_start = line.find(expected).expect("temporal literal on line");
            assert_eq!(
                diagnostic.start_character,
                utf16_len(&line[..byte_start]),
                "diagnostic start"
            );
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + expected.len()]),
                "diagnostic end"
            );
        }
    }

    #[test]
    fn invalid_table_join_keys_use_compiler_owned_utf16_ranges() {
        let root = std::env::temp_dir().join(format!(
            "englang-lsp-table-join-ranges-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("data")).expect("data dir");
        std::fs::write(root.join("data").join("left.csv"), "id\ndemo\n").expect("left csv");
        std::fs::write(root.join("data").join("right.csv"), "id\ntrue\n").expect("right csv");
        let path = root.join("main.eng");
        let source = concat!(
            "schema LeftRow {\r\n",
            "    id: String\r\n",
            "}\r\n",
            "schema RightRow {\r\n",
            "    id: Bool\r\n",
            "}\r\n",
            "left = promote csv file(\"data/left.csv\") as LeftRow\r\n",
            "right = promote csv file(\"data/right.csv\") as RightRow\r\n",
            "joined = join left with right\r\n",
            "on {\r\n",
            "    left.id == right.id\r\n",
            "    left.id == \"🔧\"\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(&path, source);
        let lines = source.lines().collect::<Vec<_>>();

        for (code, line_text, expected) in [
            (
                "E-TABLE-SCHEMA-MISMATCH",
                "    left.id == right.id",
                "right.id",
            ),
            (
                "E-TABLE-JOIN-KEY-MISMATCH",
                "    left.id == \"🔧\"",
                "left.id == \"🔧\"",
            ),
        ] {
            let line_index = lines
                .iter()
                .position(|line| *line == line_text)
                .expect("join diagnostic line");
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.line == line_index + 1 && diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:#?}", snapshot.diagnostics));
            let byte_start = line_text.find(expected).expect("expected join range");
            assert_eq!(
                diagnostic.start_character,
                utf16_len(&line_text[..byte_start]),
                "{code} start"
            );
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line_text[..byte_start + expected.len()]),
                "{code} end"
            );
        }
    }

    #[test]
    fn snapshot_marks_only_bounded_numeric_percentiles_as_timeseries_builtins() {
        let source = r#"signal = 1
p05_value = p05(signal)
p50_value = p50(signal)
p100_value = p100(signal)
p0_value = p0(signal)
p101_value = p101(signal)
p50 = 1
"#;
        let snapshot = snapshot_for_source(Path::new("numeric_percentile_builtins.eng"), source);

        for label in ["p05", "p50", "p100"] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                label,
                label,
                "function",
                "defaultLibrary",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, label, label, "function", "report",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                label,
                label,
                "function",
                "timeseries",
            );
        }
        for label in ["p0", "p101"] {
            assert!(
                snapshot.semantic_tokens.tokens.iter().all(|token| {
                    source.lines().nth(token.line).is_none_or(|line| {
                        line.get(token.start..token.start + token.length) != Some(label)
                            || !token
                                .modifiers
                                .iter()
                                .any(|modifier| modifier == "defaultLibrary")
                    })
                }),
                "invalid percentile `{label}` must not be colored as a built-in"
            );
        }
        assert_semantic_token_on_line_without_modifier(
            &snapshot,
            source,
            "p50 = 1",
            "p50",
            "variable",
            "defaultLibrary",
        );
    }

    #[test]
    fn snapshot_keeps_call_style_helpers_as_functions_not_keywords() {
        let source = r#"E_call = integrate(Q_series, over=Time)
E_cmd = integrate Q_series over Time
neural_model = mlp(split, hidden=[8], epochs=20)
report {
    plot histogram(Q_series)
    plot line(Q_series)
    plot residuals(reg_eval)
}
"#;
        let snapshot = snapshot_for_source(Path::new("call_style_helpers.eng"), source);

        for (line, label) in [
            ("E_call = integrate", "integrate"),
            ("neural_model = mlp", "mlp"),
            ("    plot histogram", "histogram"),
            ("    plot line", "line"),
            ("    plot residuals", "residuals"),
        ] {
            assert_semantic_token_on_line_type(&snapshot, source, line, label, "function");
            assert_no_semantic_token_on_line_type(&snapshot, source, line, label, "keyword");
        }
        assert_semantic_token_on_line_type(
            &snapshot,
            source,
            "E_cmd = integrate",
            "integrate",
            "keyword",
        );
    }

    #[test]
    fn snapshot_assigns_external_path_and_temporal_roles_to_supported_helpers() {
        let source = r#"source_file = file("data/input.csv")
output_dir = dir("outputs")
endpoint = url("https://example.org/data")
mode = env("ENGLANG_TEST_B1068_UNSET", "offline")
api_key = secret env("API_KEY")
output_exists = exists(output_dir)
output_file = join(output_dir, "result.csv")
output_parent = parent(output_file)
output_stem = stem(output_file)
output_extension = extension(output_file)
deadline = date(2026, 12, 31)
joined_rows = join left_rows with right_rows
"#;
        let snapshot = snapshot_for_source(Path::new("builtin_roles.eng"), source);

        assert!(snapshot
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code != "E-FN-CALL-001"));
        for (line, label) in [
            ("source_file = file", "file"),
            ("output_dir = dir", "dir"),
            ("endpoint = url", "url"),
            ("mode = env", "env"),
            ("api_key = secret", "secret"),
            ("api_key = secret", "env"),
            ("output_exists = exists", "exists"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, "function", "external",
            );
        }
        for (line, label) in [
            ("output_file = join", "join"),
            ("output_parent = parent", "parent"),
            ("output_stem = stem", "stem"),
            ("output_extension = extension", "extension"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, "function", "path",
            );
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "deadline = date",
            "date",
            "function",
            "temporal",
        );
        let deadline_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.name == "deadline")
            .expect("typed Date hover");
        assert_eq!(deadline_hover.quantity_kind, "Date");
        assert_eq!(deadline_hover.display_unit, "");
        let date_completion = snapshot
            .completions
            .iter()
            .find(|completion| completion.label == "date")
            .expect("date completion");
        assert!(date_completion
            .detail
            .contains("date(year: Int, month: Int, day: Int) -> Date"));
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "joined_rows = join",
            "join",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_without_modifier(
            &snapshot,
            source,
            "joined_rows = join",
            "join",
            "keyword",
            "path",
        );
    }

    #[test]
    fn snapshot_keeps_command_style_verbs_as_keywords_not_functions() {
        let source = r#"E_call = integrate(Q_series, over=Time)
E_cmd = integrate Q_series over Time
report {
    show Q_series
    plot Q_series over Time
}
coverage = check coverage measured.T_zone
filled_zone = fill missing measured.T_zone
"#;
        let snapshot = snapshot_for_source(Path::new("command_style_verbs.eng"), source);

        assert_semantic_token_on_line_type(
            &snapshot,
            source,
            "E_call = integrate",
            "integrate",
            "function",
        );
        for (line, label) in [
            ("E_cmd = integrate", "integrate"),
            ("    show Q_series", "show"),
            ("    plot Q_series", "plot"),
            ("coverage = check", "check"),
            ("filled_zone = fill", "fill"),
        ] {
            assert_semantic_token_on_line_type(&snapshot, source, line, label, "keyword");
            assert_no_semantic_token_on_line_type(&snapshot, source, line, label, "function");
        }
    }

    #[test]
    fn snapshot_marks_check_coverage_keyword_at_command_phrase() {
        let source = "coverage = check coverage measured.T_zone\n";
        let snapshot = snapshot_for_source(Path::new("check_coverage_keyword.eng"), source);
        let line = source
            .lines()
            .next()
            .expect("source should contain one line");
        let first_coverage_start = line.find("coverage").expect("first coverage should exist");
        let second_coverage_start = line[first_coverage_start + 1..]
            .find("coverage")
            .map(|offset| first_coverage_start + 1 + offset)
            .expect("second coverage should exist");

        assert!(
            snapshot.semantic_tokens.tokens.iter().any(|token| {
                token.line == 0
                    && token.start == first_coverage_start
                    && token.token_type == "variable"
            }),
            "left-hand coverage should remain a variable token"
        );
        assert!(
            !snapshot.semantic_tokens.tokens.iter().any(|token| {
                token.line == 0
                    && token.start == first_coverage_start
                    && token.token_type == "keyword"
            }),
            "left-hand coverage must not receive the command keyword token"
        );
        assert!(
            snapshot.semantic_tokens.tokens.iter().any(|token| {
                token.line == 0
                    && token.start == second_coverage_start
                    && token.token_type == "keyword"
                    && token
                        .modifiers
                        .iter()
                        .any(|modifier| modifier == "validation")
            }),
            "check coverage command keyword should be attached to the command phrase"
        );
    }

    #[test]
    fn snapshot_semantic_tokens_cover_generated_syntax_catalog_literals() {
        let metadata = editor_metadata_json();
        let catalog = &metadata["syntax_catalog"];
        let mut keyword_labels = BTreeSet::<String>::new();
        let keyword_groups = catalog["keyword_groups"]
            .as_object()
            .expect("syntax catalog keyword groups should be an object");
        for labels in keyword_groups.values() {
            for label in labels
                .as_array()
                .expect("keyword group should contain labels")
            {
                keyword_labels.insert(
                    label
                        .as_str()
                        .expect("keyword group label should be a string")
                        .to_owned(),
                );
            }
        }
        for label in catalog["operator_words"]
            .as_array()
            .expect("syntax catalog operator words should be an array")
        {
            keyword_labels.insert(
                label
                    .as_str()
                    .expect("operator word label should be a string")
                    .to_owned(),
            );
        }

        let constant_labels = catalog["constants"]
            .as_array()
            .expect("syntax catalog constants should be an array")
            .iter()
            .map(|label| {
                label
                    .as_str()
                    .expect("constant label should be a string")
                    .to_owned()
            })
            .collect::<BTreeSet<_>>();

        let mut rows = Vec::<(String, String)>::new();
        for label in keyword_labels {
            rows.push((format!("catalog_keyword_{} = {}", rows.len(), label), label));
        }
        for label in constant_labels {
            rows.push((
                format!("catalog_constant_{} = {}", rows.len(), label),
                label,
            ));
        }
        let source = rows
            .iter()
            .map(|(line, _)| line.as_str())
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let snapshot =
            snapshot_for_source(Path::new("syntax_catalog_semantic_tokens.eng"), &source);

        for (line, label) in rows {
            assert!(
                snapshot.semantic_tokens.tokens.iter().any(|token| {
                    source
                        .lines()
                        .nth(token.line)
                        .is_some_and(|candidate| {
                            candidate.contains(&line)
                                && candidate.get(token.start..token.start + token.length)
                                    == Some(label.as_str())
                        })
                }),
                "generated syntax catalog label `{label}` should produce a semantic token on `{line}`"
            );
            assert_semantic_token_on_line_type(&snapshot, &source, &line, &label, "keyword");
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            &source,
            " = empty",
            "empty",
            "keyword",
            "workflowStep",
        );
    }

    #[test]
    fn snapshot_marks_distribution_kind_literals_as_uncertain_semantic_tokens() {
        let source = r#"Q_direct = normal(mean=5 kW, std=0.8 kW, samples=31)
Q_dist = distribution(kind=normal, mean=5 kW, std=0.8 kW, samples=31)
Q_range = distribution(kind=uniform, lower=1 kW, upper=8 kW, samples=11)
Q_alias = distribution(distribution=normal, mu=5 kW, sigma=0.8 kW, n=31)
Q_interval_alias = interval(min=1 kW, max=8 kW, n=11)
Q_propagated_alias = propagate(Q_direct, gain=1.1, bias=0.2 kW, n=13)
T_measured_alias = measured(12 degC, uncertainty=0.2 K, error=1 %, n=16)
designs = sample uniform
with {
    count = 2
    seed = 7
    load = uniform(1 kW, 2 kW)
}
"#;
        let snapshot = snapshot_for_source(Path::new("distribution_kind_literals.eng"), source);

        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "Q_direct = normal",
            "normal",
            "function",
            "uncertain",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "kind=normal",
            "normal",
            "keyword",
            "uncertain",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "kind=uniform",
            "uniform",
            "keyword",
            "uncertain",
        );
        assert_semantic_token_on_line_without_modifier(
            &snapshot,
            source,
            "kind=uniform",
            "uniform",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "designs = sample uniform",
            "uniform",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "designs = sample uniform",
            "uniform",
            "keyword",
            "deprecated",
        );
        assert_semantic_token_on_line_without_modifier(
            &snapshot,
            source,
            "load = uniform",
            "uniform",
            "function",
            "deprecated",
        );
        for (line, alias) in [
            ("Q_alias = distribution", "distribution"),
            ("Q_alias = distribution", "mu"),
            ("Q_alias = distribution", "sigma"),
            ("Q_alias = distribution", "n"),
            ("Q_interval_alias =", "min"),
            ("Q_interval_alias =", "max"),
            ("Q_interval_alias =", "n"),
            ("Q_propagated_alias =", "gain"),
            ("Q_propagated_alias =", "bias"),
            ("Q_propagated_alias =", "n"),
            ("T_measured_alias =", "uncertainty"),
            ("T_measured_alias =", "error"),
            ("T_measured_alias =", "n"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                alias,
                "property",
                "deprecated",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                alias,
                "property",
                "uncertain",
            );
        }
        for (line, canonical) in [
            ("Q_direct = normal", "mean"),
            ("Q_direct = normal", "std"),
            ("Q_direct = normal", "samples"),
            ("Q_dist = distribution", "kind"),
            ("Q_range = distribution", "lower"),
            ("Q_range = distribution", "upper"),
        ] {
            assert_semantic_token_on_line_without_modifier(
                &snapshot,
                source,
                line,
                canonical,
                "property",
                "deprecated",
            );
        }
    }

    #[test]
    fn snapshot_exposes_state_space_type_declarations_as_ide_symbols() {
        let source = concat!(
            "states RoomState {\r\n",
            "    AbsoluteTemperature: AbsoluteTemperature [degC]\r\n",
            "}\r\n",
            "inputs RoomInput {\r\n",
            "    HeatRate: HeatRate [kW]\r\n",
            "}\r\n",
            "outputs RoomOutput {\r\n",
            "    Ratio: Ratio [1]\r\n",
            "}\r\n",
            "system StateSpaceFixture {\r\n",
            "    state x: StateVector[RoomState] = [22 degC]\r\n",
            "    input u: InputVector[RoomInput] = [1 kW]\r\n",
            "    output y: OutputVector[RoomOutput]\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("state_space_type_symbols.eng"), source);
        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "state_space_type_symbols.eng",
        );
        assert_no_semantic_token_overlaps(&snapshot, "state_space_type_symbols.eng");

        let assert_occurrence = |line_needle: &str,
                                 label: &str,
                                 occurrence: usize,
                                 token_type: &str,
                                 modifier: Option<&str>| {
            let (line_index, line) = source
                .lines()
                .enumerate()
                .find(|(_, line)| line.contains(line_needle))
                .expect("fixture line");
            let start = line
                .match_indices(label)
                .nth(occurrence)
                .map(|(start, _)| start)
                .expect("fixture occurrence");
            assert!(
                snapshot.semantic_tokens.tokens.iter().any(|token| {
                    token.line == line_index
                        && token.start == start
                        && token.length == label.len()
                        && token.token_type == token_type
                        && modifier.is_none_or(|expected| {
                            token.modifiers.iter().any(|actual| actual == expected)
                        })
                }),
                "occurrence {occurrence} of `{label}` on `{line}` should be `{token_type}` with modifier {modifier:?}"
            );
        };

        for (line, name, role) in [
            ("states RoomState", "RoomState", "state"),
            ("inputs RoomInput", "RoomInput", "input"),
            ("outputs RoomOutput", "RoomOutput", "output"),
        ] {
            assert_occurrence(line, name, 0, "class", Some("declaration"));
            assert_occurrence(line, name, 0, "class", Some(role));
            assert_occurrence(line, name, 0, "class", Some("solver"));
        }
        for (line, label, role, unit) in [
            (
                "AbsoluteTemperature: AbsoluteTemperature",
                "AbsoluteTemperature",
                "state",
                "degC",
            ),
            ("HeatRate: HeatRate", "HeatRate", "input", "kW"),
            ("Ratio: Ratio", "Ratio", "output", "1"),
        ] {
            assert_occurrence(line, label, 0, "property", Some("declaration"));
            assert_occurrence(line, label, 0, "property", Some(role));
            assert_occurrence(line, label, 1, "type", Some("quantity"));
            assert_occurrence(line, unit, 0, "type", Some("unit"));
        }
        for (line, name) in [
            ("StateVector[RoomState]", "RoomState"),
            ("InputVector[RoomInput]", "RoomInput"),
            ("OutputVector[RoomOutput]", "RoomOutput"),
        ] {
            assert_occurrence(line, name, 0, "type", None);
        }

        for (name, detail) in [
            ("RoomState", "state vector type with 1 member(s)"),
            (
                "RoomState.AbsoluteTemperature",
                "state member AbsoluteTemperature: AbsoluteTemperature [degC]",
            ),
            ("RoomInput", "input vector type with 1 member(s)"),
            ("RoomOutput", "output vector type with 1 member(s)"),
        ] {
            assert!(snapshot
                .hovers
                .iter()
                .any(|hover| hover.name == name && hover.detail.contains(detail)));
        }
        for (label, detail) in [
            ("RoomState", "state vector type"),
            ("RoomState.AbsoluteTemperature", "state member"),
            ("RoomInput.HeatRate", "input member"),
            ("RoomOutput.Ratio", "output member"),
        ] {
            assert!(snapshot
                .completions
                .iter()
                .any(|completion| completion.label == label && completion.detail.contains(detail)));
        }
        for (name, detail, child) in [
            ("RoomState", "state vector type", "AbsoluteTemperature"),
            ("RoomInput", "input vector type", "HeatRate"),
            ("RoomOutput", "output vector type", "Ratio"),
        ] {
            let symbol = snapshot
                .document_symbols
                .iter()
                .find(|symbol| symbol.name == name && symbol.detail == detail)
                .expect("state-space document symbol");
            assert!(symbol.children.iter().any(|symbol| symbol.name == child));
        }
    }

    #[test]
    fn snapshot_marks_state_space_type_arguments_as_semantic_tokens() {
        let source = r#"states RoomState {
    T_air: AbsoluteTemperature [degC]
}

inputs RoomInput {
    T_out: AbsoluteTemperature [degC]
}

outputs RoomOutput {
    T_zone: AbsoluteTemperature [degC]
}

system StateSpaceFixture {
    state x: StateVector[RoomState] = [22 degC]
    input u: InputVector[RoomInput] = [8 degC]
    parameter gain: Ratio [1] = 1
    output y: OutputVector[RoomOutput]
    operator A: LinearOperator[RoomState -> Derivative[RoomState]] = [[-0.012 1/min]]
}

sim = simulate StateSpaceFixture
with {
    timestep = 1 s
    duration = 2 s
    solver = fixed_step
}
"#;
        let snapshot = snapshot_for_source(Path::new("state_space_types.eng"), source);

        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "system StateSpaceFixture",
            "StateSpaceFixture",
            "class",
            "solver",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "simulate StateSpaceFixture",
            "StateSpaceFixture",
            "class",
            "solver",
        );
        for label in ["states", "inputs", "outputs", "operator"] {
            assert_semantic_token_modifier(&snapshot, source, label, "solver");
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot, source, "state x:", "state", "keyword", "state",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot, source, "input u:", "input", "keyword", "input",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "parameter gain:",
            "parameter",
            "keyword",
            "declaration",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "output y:",
            "output",
            "keyword",
            "output",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot, source, "state x:", "x", "variable", "state",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot, source, "input u:", "u", "variable", "input",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "parameter gain:",
            "gain",
            "parameter",
            "readonly",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "output y:",
            "y",
            "variable",
            "output",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "operator A:",
            "A",
            "variable",
            "solver",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "operator A:",
            "A",
            "variable",
            "declaration",
        );
        for (line, label) in [
            ("state x: StateVector[RoomState]", "StateVector"),
            ("state x: StateVector[RoomState]", "RoomState"),
            ("input u: InputVector[RoomInput]", "InputVector"),
            ("output y: OutputVector[RoomOutput]", "OutputVector"),
            ("operator A: LinearOperator", "LinearOperator"),
            ("operator A: LinearOperator", "RoomState"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, "type", "solver",
            );
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "parameter gain: Ratio [1]",
            "Ratio",
            "type",
            "quantity",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "parameter gain: Ratio [1]",
            "1",
            "type",
            "unit",
        );

        for label in [
            "StateVector",
            "InputVector",
            "OutputVector",
            "LinearOperator",
            "Derivative",
            "Ratio",
            "RoomState",
            "RoomInput",
            "RoomOutput",
        ] {
            assert_semantic_token_type(&snapshot, source, label, "type");
        }
    }

    #[test]
    fn state_space_diagnostics_use_compiler_owned_type_and_expression_spans() {
        assert_first_diagnostic_underlines_after(
            "system Missing {\n    state x: StateVector[MissingState] = [20 degC]\n}\n",
            "E-STATE-SPACE-VECTOR-TYPE-001",
            "StateVector[",
            "MissingState",
        );
        assert_first_diagnostic_underlines_after(
            "states OneState {\n    T: AbsoluteTemperature [degC]\n}\nsystem BadInitial {\n    state x: StateVector[OneState] = [20 degC, 21 degC]\n}\n",
            "E-STATE-SPACE-VECTOR-INIT-001",
            "=",
            "[20 degC, 21 degC]",
        );
        assert_first_diagnostic_underlines_after(
            "system BadOperator {\n    state T: AbsoluteTemperature = 20 degC\n    states x = [T]\n    operator A: LinearOperator[StateVector -> Derivative[StateVector]] = [[bad]]\n}\n",
            "E-STATE-SPACE-OP-ENTRY-VALUE-001",
            "=",
            "[[bad]]",
        );
        assert_first_diagnostic_underlines_after(
            "system BadMember {\n    states x = [missing]\n}\n",
            "E-STATE-SPACE-VECTOR-MEMBER-001",
            "=",
            "[missing]",
        );
    }

    #[test]
    fn snapshot_marks_native_workflow_builtins_as_semantic_tokens() {
        let source = r#"designs = sample lhs
with {
    count = 2
    seed = 7
    people_density = uniform(0.03 person/m2, 0.12 person/m2)
}

alias_designs = sample uniform
with {
    count = 2
    seed = 11
    cooling_cop = uniform(2.5, 5.0)
}

latin_designs = sample latin_hypercube
with {
    count = 2
    seed = 13
    cooling_cop = uniform(2.5, 5.0)
}

latin_hyphen_designs = sample latin-hypercube
with {
    count = 2
    seed = 17
    cooling_cop = uniform(2.5, 5.0)
}

case_row = require_one designs
surrogate = train regression designs
with {
    target = annual_electricity
    features = [people_density]
    test = 0.25
    seed = 7
}
model = train regression from designs
with {
    y = annual_electricity
    x = [people_density]
    test_fraction = 0.25
    seed = 9
}
model_on = train regression on designs
legacy_table_model = regression_table(designs, target=annual_electricity, features=[people_density])
legacy_train_model = train_regression(designs, target=annual_electricity, features=[people_density])
ann_model = ann(split_alias, hidden=[8], epochs=10)
metrics = evaluate(surrogate)
card = model_card(surrogate)
predictions = predict surrogate using designs
filtered = filter designs
selected = select designs columns people_density, cooling_cop
sorted = sort designs by cooling_cop desc
sorted_asc = sort designs by people_density asc
joined = join designs with predictions
derived = derive designs column annual_electricity = people_density * 1 kWh
derived_many = derive designs columns annual_cooling = cooling_cop * 1 kWh
cases = materialize cases designs
case_results = apply run_case over designs
case_inputs = apply case_input_template over cases
collected = collect results case_results
coverage = check coverage designs.cooling_cop
with {
    expected_step = 1 h
    year = 2024
    start = 0 h
    end = 8760 h
    max_gap = 3 h
    missing = error
}
filled = fill missing designs.cooling_cop
aligned = align designs.cooling_cop with predictions.cooling_cop
resampled = resample designs.cooling_cop to predictions.cooling_cop
resampled_by = resample designs.cooling_cop by 30 min
legacy_station = select_first_row(stations, return_column="station_id")
"#;
        let snapshot = snapshot_for_source(Path::new("native_workflow_builtins.eng"), source);

        assert!(
            !snapshot
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "E-WITH-OPTION-001"),
            "coverage with-block options should match LSP completion labels"
        );
        for label in [
            "sample",
            "lhs",
            "uniform",
            "latin_hypercube",
            "latin-hypercube",
            "filter",
            "select",
            "sort",
            "join",
            "require_one",
            "materialize",
            "apply",
            "collect",
            "train",
            "regression",
            "predict",
            "derive",
            "check",
            "coverage",
            "fill",
            "align",
            "resample",
        ] {
            assert_semantic_token_type(&snapshot, source, label, "keyword");
            assert_semantic_token_modifier(&snapshot, source, label, "defaultLibrary");
        }
        for label in [
            "uniform",
            "ann",
            "evaluate",
            "model_card",
            "regression_table",
            "train_regression",
            "select_first_row",
        ] {
            assert_semantic_token_type(&snapshot, source, label, "function");
            assert_semantic_token_modifier(&snapshot, source, label, "defaultLibrary");
        }
        for label in ["run_case", "case_input_template"] {
            assert_semantic_token_type(&snapshot, source, label, "function");
            assert_semantic_token_modifier(&snapshot, source, label, "workflowStep");
        }
        for label in [
            "train",
            "regression",
            "regression_table",
            "train_regression",
            "ann",
            "evaluate",
            "model_card",
            "predict",
        ] {
            assert_semantic_token_modifier(&snapshot, source, label, "model");
        }
        for label in ["regression_table", "train_regression", "ann"] {
            assert_semantic_token_modifier(&snapshot, source, label, "deprecated");
        }
        for (line, label) in [
            ("alias_designs = sample uniform", "uniform"),
            ("latin_designs = sample latin_hypercube", "latin_hypercube"),
            (
                "latin_hyphen_designs = sample latin-hypercube",
                "latin-hypercube",
            ),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                label,
                "keyword",
                "deprecated",
            );
        }
        assert_semantic_token_on_line_without_modifier(
            &snapshot,
            source,
            "designs = sample lhs",
            "lhs",
            "keyword",
            "deprecated",
        );
        assert_semantic_token_on_line_without_modifier(
            &snapshot,
            source,
            "people_density = uniform",
            "uniform",
            "function",
            "deprecated",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "model = train regression from designs",
            "model",
            "variable",
            "model",
        );
        assert_semantic_token_after_line_with_modifier(
            &snapshot,
            source,
            "model = train regression from designs",
            "with {",
            "with",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_after_line_with_modifier(
            &snapshot,
            source,
            "model = train regression from designs",
            "with {",
            "with",
            "keyword",
            "model",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "model = train regression from designs",
            "from",
            "keyword",
            "model",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "model = train regression from designs",
            "from",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "model_on = train regression on designs",
            "on",
            "keyword",
            "model",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "model_on = train regression on designs",
            "on",
            "keyword",
            "workflowStep",
        );
        for (line, label) in [
            ("    y = annual_electricity", "y"),
            ("    x = [people_density]", "x"),
            ("    test_fraction = 0.25", "test_fraction"),
            ("    seed = 9", "seed"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, "property", "model",
            );
        }
        for (line, label) in [
            ("    y = annual_electricity", "annual_electricity"),
            ("    x = [people_density]", "people_density"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, "property", "model",
            );
        }
        for (line, label) in [
            ("    target = annual_electricity", "target"),
            ("    features = [people_density]", "features"),
            ("    test = 0.25", "test"),
            ("    y = annual_electricity", "y"),
            ("    x = [people_density]", "x"),
            ("    test_fraction = 0.25", "test_fraction"),
            ("    seed = 9", "seed"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                label,
                "property",
                "workflowStep",
            );
        }
        for (line, label) in [
            ("    target = annual_electricity", "annual_electricity"),
            ("    features = [people_density]", "people_density"),
            ("    y = annual_electricity", "annual_electricity"),
            ("    x = [people_density]", "people_density"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                label,
                "property",
                "workflowStep",
            );
        }
        assert_semantic_token_modifier(&snapshot, source, "using", "model");
        assert_semantic_token_modifier(&snapshot, source, "using", "workflowStep");
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "sorted = sort designs by cooling_cop desc",
            "by",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "joined = join designs with predictions",
            "with",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "case_results = apply run_case over designs",
            "over",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "aligned = align designs.cooling_cop with predictions.cooling_cop",
            "with",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "resampled = resample designs.cooling_cop to predictions.cooling_cop",
            "to",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "resampled_by = resample designs.cooling_cop by 30 min",
            "by",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "resampled_by = resample designs.cooling_cop by 30 min",
            "by",
            "keyword",
            "timeseries",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "resampled_by = resample designs.cooling_cop by 30 min",
            "by",
            "keyword",
            "validation",
        );
        let resampled_by_line = source
            .lines()
            .position(|line| line.contains("resampled_by = resample designs.cooling_cop by 30 min"))
            .expect("resampled_by source line should be present");
        for modifier in ["validation", "workflowStep", "timeseries"] {
            assert!(
                !snapshot.semantic_tokens.tokens.iter().any(|token| {
                    token.line == resampled_by_line
                        && source.lines().nth(token.line).is_some_and(|line| {
                            line.get(token.start..token.start + token.length) == Some("min")
                                && token.modifiers.iter().any(|item| item == modifier)
                        })
                }),
                "duration unit `min` should not inherit command modifier `{modifier}`"
            );
        }
        assert_eq!(
            semantic_token_modifier_count(&snapshot, source, "surrogate", "variable", "model"),
            4,
            "model declaration plus evaluate/model_card/predict references should be model tokens"
        );
        assert_eq!(
            semantic_token_modifier_count(&snapshot, source, "designs", "variable", "model"),
            6,
            "preferred, legacy, and prediction table operands should be model tokens"
        );
        for label in ["annual_electricity", "people_density"] {
            assert_semantic_token_modifier(&snapshot, source, label, "model");
        }
        for label in [
            "sample",
            "lhs",
            "uniform",
            "latin_hypercube",
            "latin-hypercube",
            "asc",
            "desc",
            "filter",
            "select",
            "sort",
            "join",
            "require_one",
            "materialize",
            "apply",
            "collect",
            "train",
            "regression",
            "predict",
            "derive",
            "check",
            "coverage",
            "fill",
            "align",
            "resample",
        ] {
            assert_semantic_token_modifier(&snapshot, source, label, "workflowStep");
        }
        assert_semantic_token_modifier(&snapshot, source, "fill", "validation");
        assert_semantic_token_modifier(&snapshot, source, "check", "validation");
        assert_semantic_token_modifier(&snapshot, source, "coverage", "validation");
        assert_semantic_token_modifier(&snapshot, source, "missing", "validation");
        for label in ["check", "coverage", "fill", "align", "resample"] {
            assert_semantic_token_modifier(&snapshot, source, label, "timeseries");
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "filled = fill missing designs.cooling_cop",
            "missing",
            "keyword",
            "workflowStep",
        );
        for label in ["asc", "desc"] {
            assert_semantic_token_type(&snapshot, source, label, "keyword");
        }
        for label in ["designs", "case_row", "derived", "derived_many", "coverage"] {
            assert_semantic_token_modifier(&snapshot, source, label, "workflowStep");
        }
        assert_eq!(
            semantic_token_modifier_count(&snapshot, source, "cases", "variable", "workflowStep"),
            2,
            "materialized case table binding and apply operand should be workflow-step semantic tokens"
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "case_inputs = apply case_input_template over cases",
            "cases",
            "variable",
            "workflowStep",
        );
        assert_eq!(
            semantic_token_modifier_count(
                &snapshot,
                source,
                "case_inputs",
                "variable",
                "workflowStep"
            ),
            1,
            "case apply output binding should be a workflow-step semantic token"
        );
        for label in ["column", "columns", "results"] {
            assert_semantic_token_modifier(&snapshot, source, label, "workflowStep");
        }
        for line in [
            "coverage = check coverage designs.cooling_cop",
            "filled = fill missing designs.cooling_cop",
            "aligned = align designs.cooling_cop with predictions.cooling_cop",
            "resampled = resample designs.cooling_cop to predictions.cooling_cop",
            "resampled_by = resample designs.cooling_cop by 30 min",
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                "designs",
                "variable",
                "workflowStep",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                "cooling_cop",
                "property",
                "workflowStep",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                "cooling_cop",
                "property",
                "validation",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                "cooling_cop",
                "property",
                "timeseries",
            );
        }
        for (line, label) in [
            ("    expected_step = 1 h", "expected_step"),
            ("    year = 2024", "year"),
            ("    start = 0 h", "start"),
            ("    end = 8760 h", "end"),
            ("    max_gap = 3 h", "max_gap"),
            ("    missing = error", "missing"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                label,
                "property",
                "validation",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                label,
                "property",
                "workflowStep",
            );
        }
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "    missing = error",
            "error",
            "keyword",
            "validation",
        );
        for line in [
            "aligned = align designs.cooling_cop with predictions.cooling_cop",
            "resampled = resample designs.cooling_cop to predictions.cooling_cop",
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                "predictions",
                "variable",
                "workflowStep",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                "predictions",
                "variable",
                "timeseries",
            );
        }
        for label in [
            "annual_electricity",
            "annual_cooling",
            "people_density",
            "cooling_cop",
        ] {
            assert_semantic_token_modifier(&snapshot, source, label, "workflowStep");
        }
        assert_semantic_token_modifier(&snapshot, source, "uniform", "uncertain");
        assert_semantic_token_type(&snapshot, source, "column", "keyword");
        assert_semantic_token_type(&snapshot, source, "columns", "keyword");
        assert_semantic_token_modifier(&snapshot, source, "select_first_row", "deprecated");
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "column"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "columns"));
        assert!(!snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "select_first_row"));
    }

    #[test]
    fn snapshot_marks_json_records_promotion_as_workflow_metadata() {
        let source = r#"schema WeatherApiRecord {
    time: DateTime index
    value: Float
}

schema WeatherApiPayload {
    records: Array[WeatherApiRecord]
}

payload = read json file("data/weather.json")
api_contract = promote json payload as WeatherApiPayload
weather = promote json records payload.records as WeatherApiRecord
rows = promote csv file("data/weather.csv") as WeatherApiRecord
"#;
        let snapshot = snapshot_for_source(Path::new("json_records.eng"), source);

        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "promote json records"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "records"));
        assert_semantic_token_type(&snapshot, source, "records", "keyword");
        assert_semantic_token_modifier(&snapshot, source, "records", "workflowStep");
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "api_contract = promote json payload as WeatherApiPayload",
            "as",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "api_contract = promote json payload as WeatherApiPayload",
            "payload",
            "variable",
            "external",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "weather = promote json records payload.records as WeatherApiRecord",
            "as",
            "keyword",
            "workflowStep",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "weather = promote json records payload.records as WeatherApiRecord",
            "payload",
            "variable",
            "external",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "weather = promote json records payload.records as WeatherApiRecord",
            "records",
            "property",
            "external",
        );
        assert_semantic_token_on_line_with_modifier(
            &snapshot,
            source,
            "rows = promote csv file(\"data/weather.csv\") as WeatherApiRecord",
            "file",
            "function",
            "external",
        );
        assert_semantic_token_type(&snapshot, source, "weather", "variable");
        let weather_symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "weather")
            .expect("weather document symbol");
        assert_eq!(weather_symbol.detail, "json_records as WeatherApiRecord");
    }

    #[test]
    fn snapshot_exposes_http_response_member_fields() {
        let source = "response = http get url(\"https://api.example.org/hourly\")\nwith {\n    offline_response = file(\"data/response.json\")\n}\n\nresponse_text = response.body\n";
        let snapshot = snapshot_for_source(Path::new("net.eng"), source);

        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "response.body"));
        let line = source
            .lines()
            .position(|line| line.contains("response_text"))
            .expect("response_text line");
        let member_completions = completion_items_for_source_position(
            Path::new("net.eng"),
            source,
            line,
            "response_text = response.".len(),
        );
        let body_completion = member_completions
            .iter()
            .find(|completion| completion.label == "body")
            .expect("HTTP response member completion should include body");
        assert_eq!(
            body_completion.detail,
            "HTTP response body text from live, cached, or pinned response"
        );
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "response_source"));
        assert!(!member_completions
            .iter()
            .any(|completion| completion.label == "status"));
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "status_code"));
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "method"));
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "query_string"));
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "url_with_query"));
        assert!(!member_completions
            .iter()
            .any(|completion| completion.label == "hash"));
        let response_text_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.name == "response_text")
            .expect("HTTP response string binding should have hover detail");
        let response_text_markdown = hover_json(response_text_hover)["contents"]["value"]
            .as_str()
            .expect("HTTP response string hover should render markdown")
            .to_owned();
        assert!(response_text_markdown.contains("Quantity: `String`"));
        assert!(!response_text_markdown.contains("Display unit: ``"));
        assert!(!response_text_markdown.contains("Display unit: `-`"));
        assert!(snapshot.semantic_tokens.tokens.iter().any(|token| {
            token.token_type == "property"
                && source
                    .lines()
                    .nth(token.line)
                    .is_some_and(|line| &line[token.start..token.start + token.length] == "body")
        }));
    }

    #[test]
    fn snapshot_exposes_generic_table_member_fields() {
        let source = r#"schema WeatherApiRecord {
    time: DateTime index
}

weather = promote csv file("data/weather.csv") as WeatherApiRecord
weather_rows = weather.rows
weather_row_count = weather.row_count
"#;
        let snapshot = snapshot_for_source(Path::new("table_members.eng"), source);

        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "weather.rows"));
        let line = source
            .lines()
            .position(|line| line.contains("weather_rows ="))
            .expect("weather_rows line");
        let member_completions = completion_items_for_source_position(
            Path::new("table_members.eng"),
            source,
            line,
            "weather_rows = weather.".len(),
        );
        let rows_completion = member_completions
            .iter()
            .find(|completion| completion.label == "rows")
            .expect("generic table member completion should include rows");
        assert_eq!(rows_completion.detail, "table row count");
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "row_count"));
        let rows_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.name == "weather.rows")
            .expect("generic table field should expose exact hover metadata");
        assert_eq!(rows_hover.kind, "table_field");
        assert_eq!(rows_hover.quantity_kind, "Int");
        assert!(rows_hover.detail.contains("table row count"));
        assert_semantic_token_on_line(
            &snapshot,
            source,
            "weather_rows =",
            "rows",
            "property",
            "workflowStep",
        );
    }

    #[test]
    fn snapshot_exposes_coverage_result_member_fields() {
        let source = "coverage = check coverage weather.time
actual = coverage.actual_count
missing = coverage.missing_count
gap = coverage.max_gap_hours
";
        let snapshot = snapshot_for_source(Path::new("coverage_members.eng"), source);

        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "coverage.actual_count"));
        let line = source
            .lines()
            .position(|line| line.contains("actual ="))
            .expect("actual line");
        let member_completions = completion_items_for_source_position(
            Path::new("coverage_members.eng"),
            source,
            line,
            "actual = coverage.".len(),
        );
        let actual_count_completion = member_completions
            .iter()
            .find(|completion| completion.label == "actual_count")
            .expect("coverage result member completion should include actual_count");
        assert_eq!(
            actual_count_completion.detail,
            "observed TimeSeries row count"
        );
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "missing_count"));
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "max_gap_hours"));
        let coverage_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.name == "coverage.actual_count")
            .expect("coverage result field should expose exact hover metadata");
        assert_eq!(coverage_hover.kind, "coverage_result_field");
        assert_eq!(coverage_hover.quantity_kind, "Count");
        assert!(coverage_hover
            .detail
            .contains("observed TimeSeries row count"));
        assert_semantic_token_on_line(
            &snapshot,
            source,
            "actual =",
            "actual_count",
            "property",
            "timeseries",
        );
    }

    #[test]
    fn snapshot_exposes_time_alignment_result_member_fields() {
        let source = "aligned = align measured.T_zone with simulated.T_zone\ncount = aligned.output_count\nstatus = aligned.materialization_status\n";
        let snapshot = snapshot_for_source(Path::new("alignment_members.eng"), source);

        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "aligned.output_count"));
        let line = source
            .lines()
            .position(|line| line.contains("count ="))
            .expect("count line");
        let member_completions = completion_items_for_source_position(
            Path::new("alignment_members.eng"),
            source,
            line,
            "count = aligned.".len(),
        );
        let output_count = member_completions
            .iter()
            .find(|completion| completion.label == "output_count")
            .expect("alignment result completion should include output_count");
        assert_eq!(
            output_count.detail,
            "materialized output TimeSeries point count"
        );
        for field in [
            "materialized",
            "complete",
            "materialization_status",
            "materialization_reason",
            "alignment_status",
            "source_count",
            "target_count",
            "resample_step",
        ] {
            assert!(
                member_completions
                    .iter()
                    .any(|completion| completion.label == field),
                "missing alignment result completion {field}"
            );
        }
        assert!(!member_completions
            .iter()
            .any(|completion| completion.label == "status"));
        let count_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.name == "aligned.output_count")
            .expect("alignment result field should expose exact hover metadata");
        assert_eq!(count_hover.kind, "time_alignment_result_field");
        assert_eq!(count_hover.quantity_kind, "Count");
        assert!(count_hover
            .detail
            .contains("materialized output TimeSeries point count"));
        assert_semantic_token_on_line(
            &snapshot,
            source,
            "count =",
            "output_count",
            "property",
            "timeseries",
        );
    }

    #[test]
    fn sample_method_completion_only_advertises_canonical_methods() {
        let source = "designs = sample ";
        let completions = completion_items_for_source_position(
            Path::new("sample_method_completion.eng"),
            source,
            0,
            source.len(),
        );
        assert_eq!(
            completions
                .iter()
                .map(|completion| completion.label.as_str())
                .collect::<Vec<_>>(),
            vec!["grid", "random", "lhs"]
        );

        let prefixed = "designs = sample r";
        let completions = completion_items_for_source_position(
            Path::new("sample_method_completion.eng"),
            prefixed,
            0,
            prefixed.len(),
        );
        assert_eq!(completions.len(), 1);
        assert_eq!(completions[0].label, "random");
        assert_eq!(completions[0].kind, "keyword");
    }

    #[test]
    fn snapshot_exposes_sample_table_member_fields() {
        let source = "samples = sample lhs\nwith {\n    count = 4\n    seed = 42\n    cooling_cop = uniform(2.5, 5.0)\n}\n\nsample_count = samples.sample_count\nrow_preview = samples.row_preview\nnested_row_preview = study.samples.row_preview\n";
        let snapshot = snapshot_for_source(Path::new("sample_members.eng"), source);

        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "samples.sample_count"));
        let line = source
            .lines()
            .position(|line| line.contains("sample_count ="))
            .expect("sample_count line");
        let member_completions = completion_items_for_source_position(
            Path::new("sample_members.eng"),
            source,
            line,
            "sample_count = samples.".len(),
        );
        let count_completion = member_completions
            .iter()
            .find(|completion| completion.label == "sample_count")
            .expect("sample table member completion should include sample_count");
        assert_eq!(count_completion.detail, "generated sample row count");
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "method"));
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "seed"));
        let row_preview_completion = member_completions
            .iter()
            .find(|completion| completion.label == "row_preview")
            .expect("sample table member completion should include row_preview");
        assert_eq!(row_preview_completion.detail, "sample row preview summary");
        let nested_line = source
            .lines()
            .position(|line| line.contains("nested_row_preview"))
            .expect("nested_row_preview line");
        let nested_member_completions = completion_items_for_source_position(
            Path::new("sample_members.eng"),
            source,
            nested_line,
            "nested_row_preview = study.samples.".len(),
        );
        assert!(nested_member_completions
            .iter()
            .any(|completion| completion.label == "row_preview"));
        let nested_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.name == "study.samples.row_preview")
            .expect("nested sample member field should expose exact hover metadata");
        assert_eq!(nested_hover.kind, "sample_table_field");
        assert_eq!(nested_hover.quantity_kind, "String");
        assert!(nested_hover.detail.contains("sample row preview summary"));
        assert_semantic_token_on_line(
            &snapshot,
            source,
            "sample_count =",
            "sample_count",
            "property",
            "workflowStep",
        );
        assert_semantic_token_on_line(
            &snapshot,
            source,
            "row_preview =",
            "row_preview",
            "property",
            "workflowStep",
        );
        assert_semantic_token_on_line(
            &snapshot,
            source,
            "nested_row_preview =",
            "row_preview",
            "property",
            "workflowStep",
        );
    }

    #[test]
    fn snapshot_exposes_db_connection_member_fields() {
        let source = "db = open sqlite file(\"outputs/results.sqlite\")\ndb_summary = db.summary\ndb_tables = db.tables_written\ndb_count = db.table_count\n";
        let snapshot = snapshot_for_source(Path::new("db_members.eng"), source);

        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "db.summary"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "db.tables_written"));
        let line = source
            .lines()
            .position(|line| line.contains("db_tables ="))
            .expect("db_tables line");
        let member_completions = completion_items_for_source_position(
            Path::new("db_members.eng"),
            source,
            line,
            "db_tables = db.".len(),
        );
        let tables_completion = member_completions
            .iter()
            .find(|completion| completion.label == "tables_written")
            .expect("DB connection member completion should include tables_written");
        assert_eq!(
            tables_completion.detail,
            "written SQLite tables with row counts"
        );
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "table_count"));
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "row_count"));
        let tables_written_token = snapshot
            .semantic_tokens
            .tokens
            .iter()
            .find(|token| {
                token.token_type == "property"
                    && source.lines().nth(token.line).is_some_and(|line| {
                        &line[token.start..token.start + token.length] == "tables_written"
                    })
            })
            .expect("DB connection field token should be semantic-highlighted");
        assert!(tables_written_token
            .modifiers
            .iter()
            .any(|modifier| modifier == "db"));
        assert!(tables_written_token
            .modifiers
            .iter()
            .any(|modifier| modifier == "workflowStep"));
    }

    #[test]
    fn snapshot_exposes_case_table_member_fields() {
        let source = "samples = sample lhs\nwith {\n    count = 2\n    seed = 42\n    cooling_cop = uniform(2.5, 5.0)\n}\n\ncases = materialize cases samples\ncase_inputs = apply case_input_template over cases\nwith {\n    template = file(\"model/native_case_template.txt\")\n    output = \"{case_dir}/input.txt\"\n}\ncase_results = collect results case_inputs\n\npending = cases.pending_count\nexpected = case_inputs.expected_count\nrendered = case_inputs.rendered_count\ncollected = case_results.collected_count\n";
        let snapshot = snapshot_for_source(Path::new("case_members.eng"), source);

        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "cases.pending_count"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "case_inputs.expected_count"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "case_inputs.rendered_count"));
        assert!(!snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "case_inputs.planned_count"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "case_results.collected_count"));
        let case_line = source
            .lines()
            .position(|line| line.contains("pending ="))
            .expect("pending line");
        let case_completions = completion_items_for_source_position(
            Path::new("case_members.eng"),
            source,
            case_line,
            "pending = cases.".len(),
        );
        assert!(case_completions
            .iter()
            .any(|completion| completion.label == "pending_count"));
        let expected_line = source
            .lines()
            .position(|line| line.contains("expected ="))
            .expect("expected line");
        let expected_completions = completion_items_for_source_position(
            Path::new("case_members.eng"),
            source,
            expected_line,
            "expected = case_inputs.".len(),
        );
        assert!(expected_completions
            .iter()
            .any(|completion| completion.label == "expected_count"));
        let output_line = source
            .lines()
            .position(|line| line.contains("rendered ="))
            .expect("rendered line");
        let output_completions = completion_items_for_source_position(
            Path::new("case_members.eng"),
            source,
            output_line,
            "rendered = case_inputs.".len(),
        );
        assert!(output_completions
            .iter()
            .any(|completion| completion.label == "rendered_count"));
        assert!(!output_completions
            .iter()
            .any(|completion| completion.label == "planned_count"));
        let collection_line = source
            .lines()
            .position(|line| line.contains("collected ="))
            .expect("collected line");
        let collection_completions = completion_items_for_source_position(
            Path::new("case_members.eng"),
            source,
            collection_line,
            "collected = case_results.".len(),
        );
        assert!(collection_completions
            .iter()
            .any(|completion| completion.label == "collected_count"));
        assert!(snapshot.semantic_tokens.tokens.iter().any(|token| {
            token.token_type == "property"
                && source.lines().nth(token.line).is_some_and(|line| {
                    &line[token.start..token.start + token.length] == "pending_count"
                })
        }));
    }

    #[test]
    fn snapshot_exposes_native_case_run_members_and_roles() {
        let source = r#"samples = sample lhs
with {
    count = 2
    seed = 42
    cooling_cop = uniform(2.5, 5.0)
}

cases = materialize cases samples
case_inputs = apply case_input_template over cases
with {
    template = file("model/native_case_template.txt")
    output = "{case_dir}/input.txt"
    overwrite = true
}
case_runs = apply run_case over case_inputs
with {
    results = {
        annual_energy = 1000 kWh + cooling_cop * 100 kWh
    }
    result = "{case_dir}/result.json"
    manifest = "{case_dir}/case_run_manifest.json"
    on_error = fail
    resume = true
    overwrite = true
    scheduler = parallel
    workers = 2
}

succeeded = case_runs.succeeded_count
waiting = case_runs.waiting_count
configured_workers = case_runs.worker_count
run_scheduler = case_runs.scheduler
"#;
        let snapshot = snapshot_for_source(Path::new("case_run_members.eng"), source);

        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "case_runs.succeeded_count"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "case_runs.waiting_count"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "case_runs.worker_count"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "case_runs.scheduler"));
        let succeeded_line = source
            .lines()
            .position(|line| line.contains("succeeded ="))
            .expect("succeeded line");
        let member_completions = completion_items_for_source_position(
            Path::new("case_run_members.eng"),
            source,
            succeeded_line,
            "succeeded = case_runs.".len(),
        );
        let succeeded_completion = member_completions
            .iter()
            .find(|completion| completion.label == "succeeded_count")
            .expect("native case run member completion");
        assert_eq!(
            succeeded_completion.detail,
            "succeeded native case run count"
        );
        assert!(snapshot.hovers.iter().any(|hover| {
            hover.name == "case_runs.succeeded_count" && hover.kind == "case_run_result_table_field"
        }));

        for (line, label, token_type, modifier) in [
            (
                "case_runs = apply run_case over case_inputs",
                "case_runs",
                "variable",
                "workflowStep",
            ),
            ("    results = {", "results", "property", "workflowStep"),
            (
                "        annual_energy =",
                "annual_energy",
                "property",
                "workflowStep",
            ),
            (
                "        annual_energy =",
                "cooling_cop",
                "property",
                "workflowStep",
            ),
            ("    result =", "result", "property", "workflowStep"),
            ("    result =", "result", "property", "sideEffect"),
            ("    manifest =", "manifest", "property", "workflowStep"),
            ("    manifest =", "manifest", "property", "sideEffect"),
            ("    on_error =", "on_error", "property", "workflowStep"),
            ("    on_error =", "fail", "keyword", "workflowStep"),
            ("    resume =", "resume", "property", "workflowStep"),
            (
                "    scheduler = parallel",
                "scheduler",
                "property",
                "workflowStep",
            ),
            (
                "    scheduler = parallel",
                "parallel",
                "keyword",
                "workflowStep",
            ),
            ("    workers = 2", "workers", "property", "workflowStep"),
            (
                "succeeded = case_runs.succeeded_count",
                "succeeded_count",
                "property",
                "workflowStep",
            ),
            (
                "configured_workers = case_runs.worker_count",
                "worker_count",
                "property",
                "workflowStep",
            ),
            (
                "run_scheduler = case_runs.scheduler",
                "scheduler",
                "property",
                "workflowStep",
            ),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, token_type, modifier,
            );
        }
        for modifier in ["workflowStep", "sideEffect"] {
            assert_semantic_token_after_line_with_modifier(
                &snapshot,
                source,
                "case_runs = apply run_case over case_inputs",
                "    overwrite =",
                "overwrite",
                "property",
                modifier,
            );
        }
    }

    #[test]
    fn table_row_member_completion_uses_require_one_schema() {
        let source = "schema StationMap {\n    region: String\n    station_id: String\n    latitude: DimensionlessNumber [1]\n}\n\nstations = promote csv file(\"data/stations.csv\") as StationMap\ncandidates = filter stations\nwhere {\n    region == \"demo\"\n}\nstation = require_one candidates\nselected_station_id: String = station.\n";
        let snapshot = snapshot_for_source(Path::new("table_row.eng"), source);

        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "station.station_id"));
        let line = source
            .lines()
            .position(|line| line.contains("selected_station_id"))
            .expect("selected_station_id line");
        let member_completions = completion_items_for_source_position(
            Path::new("table_row.eng"),
            source,
            line,
            "selected_station_id: String = station.".len(),
        );
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "station_id"));
        assert!(member_completions
            .iter()
            .any(|completion| completion.label == "latitude"));
    }

    #[test]
    fn snapshot_exposes_domain_component_hover_and_completion() {
        let source = "domain Thermal package \"eng.std.domains.thermal\" version \"0.1.0\" {\n    across T: AbsoluteTemperature [degC]\n    through Q: HeatRate [kW]\n    conservation sum(Q) = 0\n}\n\ndomain Fluid[Medium M] {\n    across height: Length [m]\n    through m_dot: MassFlowRate [kg/s]\n    conservation sum(m_dot) = 0\n}\n\ncomponent RoomBoundary {\n    port heat: Thermal\n}\n\ncomponent AmbientBoundary {\n    port heat: Thermal\n}\n\ncomponent SupplyPipe {\n    port inlet: Fluid[Water]\n    port outlet: Fluid[Water]\n}\n\nconnect RoomBoundary.heat -> AmbientBoundary.heat\nconnect SupplyPipe.inlet -> SupplyPipe.outlet\n";
        let snapshot = snapshot_for_source(Path::new("domain.eng"), source);

        assert_semantic_token_type(&snapshot, source, "eng.std.domains.thermal", "namespace");
        assert_semantic_token_modifier(
            &snapshot,
            source,
            "eng.std.domains.thermal",
            "defaultLibrary",
        );
        assert_semantic_token_modifier(&snapshot, source, "eng.std.domains.thermal", "internal");
        assert!(snapshot
            .hovers
            .iter()
            .any(|hover| hover.kind == "domain" && hover.name == "Thermal"));
        assert!(snapshot.hovers.iter().any(|hover| {
            hover.kind == "domain_variable"
                && hover.name == "Thermal.T"
                && hover.quantity_kind == "AbsoluteTemperature"
                && hover.display_unit == "degC"
        }));
        assert!(snapshot.hovers.iter().any(|hover| {
            hover.kind == "component_port"
                && hover.name == "RoomBoundary.heat"
                && hover.status.as_deref() == Some("domain_resolved")
        }));
        assert!(snapshot.hovers.iter().any(|hover| {
            hover.kind == "component_port"
                && hover.name == "SupplyPipe.inlet"
                && hover.detail.contains("type Fluid[Water]")
                && hover.detail.contains("domain Fluid")
                && hover.detail.contains("medium Water")
        }));
        assert!(snapshot.hovers.iter().any(|hover| {
            hover.kind == "connection" && hover.status.as_deref() == Some("domain_compatible")
        }));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "Thermal"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "RoomBoundary.heat"));

        let json = snapshot_json(&snapshot);
        let hovers = json["hovers"].as_array().unwrap();
        let connection_hover = hovers
            .iter()
            .find(|hover| hover["kind"] == "connection" && hover["status"] == "domain_compatible")
            .expect("connection hover should retain raw kind/status metadata");
        let connection_markdown = connection_hover["contents"]["value"]
            .as_str()
            .expect("connection hover should render markdown");
        assert!(connection_markdown.contains("Kind: Connection"));
        assert!(connection_markdown.contains("Status: Domain compatible"));
        assert!(!connection_markdown.contains("Status: `domain_compatible`"));
        assert!(snapshot.document_symbols.iter().any(|symbol| {
            symbol.name == "Thermal"
                && symbol.children.iter().any(|child| {
                    child.name == "T"
                        && child.kind == SYMBOL_KIND_PROPERTY
                        && child.line == 1
                        && child.end_line == 1
                })
        }));
        assert!(snapshot
            .folding_ranges
            .iter()
            .any(|range| range.start_line == 0 && range.end_line == 4));
        assert!(json["folding_ranges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|range| range["startLine"] == 0 && range["endLine"] == 4));
    }

    #[test]
    fn domain_component_editor_features_use_compiler_owned_spans() {
        let source = concat!(
            "note = \"\u{1f600} Fluid Medium M Pressure Pa Pipe inlet outlet dp command\"\r\n",
            "domain Fluid[Medium M] {\r\n",
            "    across pressure: Pressure [Pa]\r\n",
            "    through flow: MassFlowRate [kg/s]\r\n",
            "    conservation sum(flow) = 0\r\n",
            "}\r\n",
            "component Pipe {\r\n",
            "    port inlet: Fluid[Water]\r\n",
            "    port outlet: Fluid[Water]\r\n",
            "    parameter dp: Pressure [Pa] = 1 Pa\r\n",
            "    input command: Pressure [Pa]\r\n",
            "    outlet.pressure + dp eq inlet.pressure\r\n",
            "}\r\n",
            "system Network {\r\n",
            "    first = Pipe()\r\n",
            "    second = Pipe()\r\n",
            "    connect first.outlet -> second.inlet\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("domain_component_spans.eng"), source);

        for (line, label, token_type, modifier) in [
            ("domain Fluid", "Medium", "type", "model"),
            ("domain Fluid", "M", "parameter", "declaration"),
            ("across pressure", "Pressure", "type", "quantity"),
            ("across pressure", "Pa", "type", "unit"),
            ("parameter dp", "Pressure", "type", "quantity"),
            ("parameter dp", "Pa", "type", "unit"),
            ("connect first", "first", "variable", "model"),
            ("connect first", "outlet", "property", "model"),
            ("connect first", "second", "variable", "model"),
            ("connect first", "inlet", "property", "model"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, label, token_type, modifier,
            );
        }

        let domain = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "Fluid" && symbol.detail == "domain")
            .expect("domain Outline symbol");
        assert_eq!(domain.selection_line, 1);
        assert_eq!(domain.selection_character, utf16_len("domain "));
        let medium_parameter = domain
            .children
            .iter()
            .find(|symbol| symbol.name == "M" && symbol.kind == SYMBOL_KIND_TYPE_PARAMETER)
            .expect("domain type parameter Outline symbol");
        assert_eq!(medium_parameter.selection_line, 1);
        assert_eq!(
            medium_parameter.selection_character,
            utf16_len("domain Fluid[Medium ")
        );
        let pressure = domain
            .children
            .iter()
            .find(|symbol| symbol.name == "pressure")
            .expect("domain variable Outline symbol");
        assert_eq!(pressure.selection_line, 2);
        assert_eq!(pressure.selection_character, utf16_len("    across "));
        let conservation = domain
            .children
            .iter()
            .find(|symbol| symbol.name == "conservation")
            .expect("conservation Outline symbol");
        assert_eq!(conservation.selection_line, 4);
        assert_eq!(conservation.selection_character, utf16_len("    "));

        let component = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "Pipe" && symbol.detail == "component template")
            .expect("component Outline symbol");
        assert_eq!(component.selection_line, 6);
        assert_eq!(component.selection_character, utf16_len("component "));
        let parameter = component
            .children
            .iter()
            .find(|symbol| symbol.name == "dp")
            .expect("component parameter Outline symbol");
        assert_eq!(parameter.selection_line, 9);
        assert_eq!(parameter.selection_character, utf16_len("    parameter "));
        let equation = component
            .children
            .iter()
            .find(|symbol| symbol.name == "equation_1")
            .expect("component equation Outline symbol");
        assert_eq!(equation.selection_line, 11);
        assert_eq!(equation.selection_character, utf16_len("    "));

        let connection = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "first.outlet -> second.inlet")
            .expect("connection Outline symbol");
        assert_eq!(connection.selection_line, 16);
        assert_eq!(connection.selection_character, utf16_len("    connect "));
    }

    #[test]
    fn component_diagnostics_use_exact_utf16_source_ranges() {
        let source = concat!(
            "domain Fluid {\r\n",
            "    across height: Length [m]\r\n",
            "    through m_dot: MassFlowRate [kg/s]\r\n",
            "    conservation sum(m_dot) = 0\r\n",
            "}\r\n",
            "component Supply {\r\n",
            "    port outlet: Fluid\r\n",
            "    pressure_seed = delay(\"\u{1f600}\", 5 kg) // repeated \"\u{1f600}\" 5 kg\r\n",
            "}\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("component_diagnostic_utf16.eng"), source);
        let (line_index, line) = source
            .lines()
            .enumerate()
            .find(|(_, line)| line.contains("pressure_seed"))
            .expect("behavior diagnostic line");

        for (code, expected) in [
            ("E-DELAY-SIGNAL-001", "\"\u{1f600}\""),
            ("E-DELAY-DURATION-001", "5 kg"),
        ] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:?}", snapshot.diagnostics));
            let byte_start = line
                .find(expected)
                .unwrap_or_else(|| panic!("missing `{expected}` in `{line}`"));
            assert_eq!(diagnostic.line, line_index + 1);
            assert_eq!(
                diagnostic.start_character,
                utf16_len(&line[..byte_start]),
                "{code} start"
            );
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + expected.len()]),
                "{code} end"
            );
        }
    }

    #[test]
    fn promotion_editor_features_use_compiler_owned_spans() {
        let source = concat!(
            "schema Collision {\r\n",
            "    value: Float\r\n",
            "}\r\n",
            "schema JsonSchema {\r\n",
            "    value: Float\r\n",
            "}\r\n",
            "Collision = promote csv Collision as Collision\r\n",
            "json = promote json json as JsonSchema\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("promotion_editor_spans.eng"), source);
        let (line_index, line) = source
            .lines()
            .enumerate()
            .find(|(_, line)| line.contains("promote csv"))
            .expect("promotion line");
        let assert_occurrence = |occurrence: usize, token_type: &str, expected_modifier: &str| {
            let start = line
                .match_indices("Collision")
                .nth(occurrence)
                .map(|(start, _)| start)
                .expect("Collision occurrence");
            assert!(
                snapshot.semantic_tokens.tokens.iter().any(|token| {
                    token.line == line_index
                        && token.start == utf16_len(&line[..start])
                        && token.length == utf16_len("Collision")
                        && token.token_type == token_type
                        && token
                            .modifiers
                            .iter()
                            .any(|modifier| modifier == expected_modifier)
                }),
                "Collision occurrence {occurrence} should be {token_type}.{expected_modifier}"
            );
        };

        assert_occurrence(0, "variable", "declaration");
        assert_occurrence(1, "variable", "external");
        assert_occurrence(2, "class", "defaultLibrary");

        let (json_line_index, json_line) = source
            .lines()
            .enumerate()
            .find(|(_, line)| line.starts_with("json ="))
            .expect("JSON promotion line");
        let assert_json_occurrence =
            |occurrence: usize, token_type: &str, expected_modifier: &str| {
                let start = json_line
                    .match_indices("json")
                    .nth(occurrence)
                    .map(|(start, _)| start)
                    .expect("json occurrence");
                assert!(
                    snapshot.semantic_tokens.tokens.iter().any(|token| {
                        token.line == json_line_index
                            && token.start == utf16_len(&json_line[..start])
                            && token.length == utf16_len("json")
                            && token.token_type == token_type
                            && token
                                .modifiers
                                .iter()
                                .any(|modifier| modifier == expected_modifier)
                    }),
                    "json occurrence {occurrence} should be {token_type}.{expected_modifier}"
                );
            };
        assert_json_occurrence(0, "variable", "declaration");
        assert_json_occurrence(1, "keyword", "workflowStep");
        assert_json_occurrence(2, "variable", "external");
        assert_no_conflicting_semantic_token_types(&snapshot, source, "promotion_editor_spans.eng");
        assert_no_semantic_token_overlaps(&snapshot, "promotion_editor_spans.eng");

        let symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "Collision" && symbol.detail == "csv as Collision")
            .expect("promotion Outline symbol");
        assert_eq!(symbol.selection_line, line_index);
        assert_eq!(symbol.selection_character, 0);

        let config_symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "json" && symbol.detail == "config as JsonSchema")
            .expect("config promotion Outline symbol");
        assert_eq!(config_symbol.selection_line, json_line_index);
        assert_eq!(config_symbol.selection_character, 0);
    }

    #[test]
    fn promotion_diagnostics_use_exact_utf16_source_ranges() {
        let source = "rows = promote   csv   file(\"\u{1f600}-missing.csv\")   as   MissingSchema // \u{1f600} MissingSchema\r\n";
        let snapshot = snapshot_for_source(Path::new("promotion_diagnostic_utf16.eng"), source);
        let line = source.lines().next().expect("promotion line");

        for (code, expected) in [
            ("E-SCHEMA-CSV-001", "file(\"\u{1f600}-missing.csv\")"),
            ("E-SCHEMA-PROMOTE-001", "MissingSchema"),
        ] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:?}", snapshot.diagnostics));
            let byte_start = line
                .find(expected)
                .unwrap_or_else(|| panic!("missing `{expected}` in `{line}`"));
            assert_eq!(diagnostic.line, 1);
            assert_eq!(
                diagnostic.start_character,
                utf16_len(&line[..byte_start]),
                "{code} start"
            );
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + expected.len()]),
                "{code} end"
            );
        }
        assert!(snapshot
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code != "E-SCHEMA-CSV-002"));
    }

    #[test]
    fn side_effect_diagnostics_use_exact_utf16_source_ranges() {
        let source = concat!(
            "database = open sqlite file(\"outputs/db.sqlite\")\r\n",
            "process_result = run command args.simulator\r\n",
            "readback = read sqlite database.table(\"\u{1f600}-rows\") as MissingSchema // MissingSchema\r\n",
            "write json \"\u{1f600}-out.json\", MissingValue // MissingValue\r\n",
            "print \"\u{1f600} total = {MissingField}\" // MissingField\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("side_effect_diagnostic_utf16.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();

        for (line_index, code, expected) in [
            (1, "E-PROCESS-CMD-001", "args.simulator"),
            (2, "E-DB-SCHEMA-MISMATCH", "MissingSchema"),
            (3, "E-WRITE-003", "MissingValue"),
            (4, "E-PRINT-FMT-004", "MissingField"),
        ] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.line == line_index + 1 && diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:?}", snapshot.diagnostics));
            let line = lines[line_index];
            let byte_start = line
                .find(expected)
                .unwrap_or_else(|| panic!("missing `{expected}` in `{line}`"));
            assert_eq!(
                diagnostic.start_character,
                utf16_len(&line[..byte_start]),
                "{code} start"
            );
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + expected.len()]),
                "{code} end"
            );
        }
    }

    #[test]
    fn expression_type_diagnostics_use_exact_utf16_source_ranges() {
        let source = concat!(
            "note = \"😀 kW calibrate\"\r\n",
            "power = 10 kW // kW\r\n",
            "length = 1 m + 20 // +\r\n",
            "Q: HeatRate [kW] = 2 kW - 1\r\n",
            "Q_series: TimeSeries[Time] of HeatRate [kW] = 1 kW\r\n",
            "E_bad = sum(Q_series, over=Time) // sum\r\n",
            "call = calibrate(calibrate, 1 kW) // calibrate\r\n",
            "fn heat_loss(UA: Conductance [W/K], dT: TemperatureDelta [K]) -> HeatRate [W] = UA * dT\r\n",
            "bad_call = heat_loss(1 m, \"😀\" + missing_arg) // 1 m missing_arg\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("expression_diagnostic_utf16.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();

        for (line_index, code, expected) in [
            (1, "W-QTY-AMBIG-001", "kW"),
            (2, "E-DIM-ADD-001", "+"),
            (3, "E-DIM-ADD-002", "-"),
            (5, "W-STATS-SUM-001", "sum"),
            (6, "E-FN-CALL-001", "calibrate"),
            (8, "E-FN-CALL-004", "1 m"),
            (8, "E-FN-CALL-003", "\"😀\" + missing_arg"),
        ] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.line == line_index + 1 && diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:?}", snapshot.diagnostics));
            let line = lines[line_index];
            let byte_start = line
                .find(expected)
                .unwrap_or_else(|| panic!("missing `{expected}` in `{line}`"));
            assert_eq!(
                diagnostic.start_character,
                utf16_len(&line[..byte_start]),
                "{code} start"
            );
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + expected.len()]),
                "{code} end"
            );
        }
        assert_eq!(
            snapshot
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.code == "W-QTY-AMBIG-001")
                .count(),
            1,
            "string contents and function arguments must not trigger quantity ambiguity"
        );
    }

    #[test]
    fn quoted_process_env_delimiters_do_not_create_lsp_diagnostics() {
        let source = r#"process_result = run command "cmd"
with {
    env = { MESSAGE = "left,right"; FORMULA = "a;b" }
}
"#;
        let snapshot = snapshot_for_source(Path::new("quoted-process-env.eng"), source);

        assert!(
            snapshot.diagnostics.is_empty(),
            "quoted env delimiters should remain inert: {:#?}",
            snapshot.diagnostics
        );
    }

    #[test]
    fn nested_function_diagnostics_use_innermost_utf16_ranges() {
        let source = concat!(
            "fn add_lengths(left: Length [m], right: Length [m]) -> Length [m] {\r\n",
            "    return left + right\r\n",
            "}\r\n",
            "base = 2 m\r\n",
            "factor = 0.5\r\n",
            "wrong_dimension = add_lengths(add_lengths(add_lengths(base, factor), base), base) // factor\r\n",
            "unknown_nested = add_lengths(add_lengths(missing_length(base), base), base) // missing_length\r\n",
            "wrong_arithmetic = add_lengths(base + (add_lengths(base, factor) * 0.5), base) // factor\r\n",
            "unknown_arithmetic = add_lengths(base + (missing_length(base) * 0.5), base) // missing_length\r\n",
            "unknown_builtin = add_lengths(base + sqrt(missing_length(base)), base) // missing_length\r\n",
            r#"string_like = add_lengths("missing_length(base)" + base, base) // generic"#,
            "\r\n",
            "unknown_p_prefix = add_lengths(base + phantom(base), base) // phantom\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("nested_function_diagnostic.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();

        for (line_index, code, expected) in [
            (5, "E-FN-CALL-004", "factor"),
            (6, "E-FN-CALL-001", "missing_length"),
            (7, "E-FN-CALL-004", "factor"),
            (8, "E-FN-CALL-001", "missing_length"),
            (9, "E-FN-CALL-001", "missing_length"),
            (10, "E-FN-CALL-003", r#""missing_length(base)" + base"#),
            (11, "E-FN-CALL-001", "phantom"),
        ] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.line == line_index + 1 && diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:?}", snapshot.diagnostics));
            let line = lines[line_index];
            let byte_start = line
                .find(expected)
                .unwrap_or_else(|| panic!("missing `{expected}` in `{line}`"));
            assert_eq!(
                diagnostic.start_character,
                utf16_len(&line[..byte_start]),
                "{code} start"
            );
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + expected.len()]),
                "{code} end"
            );
        }
        assert_eq!(
            snapshot
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.code == "E-FN-CALL-003")
                .count(),
            1
        );
        assert!(snapshot
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code != "E-FN-CALL-001" || diagnostic.line != 11));
    }

    #[test]
    fn render_function_call_diagnostic_points_to_command_misuse() {
        let source = concat!(
            r#"input_file = render(file("model/base_template.txt"))"#,
            "\r\n"
        );
        let snapshot = snapshot_for_source(Path::new("render_call.eng"), source);
        let diagnostic = snapshot
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "E-RENDER-CALL-001")
            .expect("render call diagnostic");
        let line = source.lines().next().expect("source line");
        let start = line.find("render").expect("render call");

        assert_eq!(diagnostic.start_character, utf16_len(&line[..start]));
        assert_eq!(diagnostic.end_character, utf16_len(&line[..start + 6]));
        assert!(diagnostic.message.contains("command syntax"));
        assert!(diagnostic
            .help
            .as_deref()
            .is_some_and(|help| help.contains("render template")));
    }

    #[test]
    fn value_constructor_diagnostics_use_compiler_owned_ranges() {
        let source = r#"args {
    arg_env: String = env(name),
    arg_url: Url = url(),
}

bad_env = env(name)
bad_url = url()
"#;
        let snapshot = snapshot_for_source(Path::new("constructor_calls.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();

        for (line_index, code, expected) in [
            (1, "E-ENV-CALL-001", "name"),
            (2, "E-URL-CALL-001", "url"),
            (5, "E-ENV-CALL-001", "name"),
            (6, "E-URL-CALL-001", "url"),
        ] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.line == line_index + 1 && diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:?}", snapshot.diagnostics));
            let line = lines[line_index];
            let byte_start = line.rfind(expected).expect("diagnostic source text");
            assert_eq!(diagnostic.start_character, utf16_len(&line[..byte_start]));
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + expected.len()])
            );
        }
        assert!(snapshot
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code != "E-FN-CALL-001"));
    }

    #[test]
    fn rmse_diagnostics_use_compiler_owned_call_and_command_ranges() {
        let source = concat!(
            "bad_call = rmse(measured.T_zone + offset, simulated.T_zone)\r\n",
            "bad_command = rmse measured.T_zone\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("bad_rmse.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();

        for (line_index, expected) in [(0, "measured.T_zone + offset"), (1, "rmse")] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| {
                    diagnostic.line == line_index + 1 && diagnostic.code == "E-RMSE-CALL-001"
                })
                .unwrap_or_else(|| panic!("missing RMSE diagnostic: {:?}", snapshot.diagnostics));
            let line = lines[line_index];
            let byte_start = line.find(expected).expect("diagnostic source text");
            assert_eq!(diagnostic.start_character, utf16_len(&line[..byte_start]));
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + expected.len()])
            );
        }
    }

    #[test]
    fn duration_above_diagnostics_use_compiler_owned_utf16_ranges() {
        let source = concat!(
            "Q: TimeSeries[Time] of HeatRate [kW] = 5 kW\r\n",
            "bad_unit = duration_above(Q, 2 m)\r\n",
            "bad_explicit: Duration [s] = duration_above(Q, 3 m)\r\n",
            "bad_arity = duration_above(Q)\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("bad_duration_above.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();

        for (line_index, code, expected) in [
            (1, "E-STATS-DURATION-UNIT-001", "2 m"),
            (2, "E-STATS-DURATION-UNIT-001", "3 m"),
            (3, "E-STATS-DURATION-CALL-001", "duration_above"),
        ] {
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.line == line_index + 1 && diagnostic.code == code)
                .unwrap_or_else(|| panic!("missing {code}: {:?}", snapshot.diagnostics));
            let line = lines[line_index];
            let byte_start = line.find(expected).expect("diagnostic source text");
            assert_eq!(diagnostic.start_character, utf16_len(&line[..byte_start]));
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + expected.len()])
            );
        }
    }

    #[test]
    fn side_effect_editor_features_use_compiler_owned_spans() {
        let source = concat!(
            "schema Row {\r\n",
            "    value: Float\r\n",
            "}\r\n",
            "database = open sqlite file(\"outputs/db.sqlite\")\r\n",
            "rows = promote csv \"missing.csv\" as Row\r\n",
            "command = run command \"command\"\r\n",
            "export summary to csv join(summary, \"summary.csv\") {\r\n",
            "    args.summary as 1 with \".2\"\r\n",
            "}\r\n",
            "write rows to database.table(\"rows\")\r\n",
            "table = read sqlite database.table(\"table\") as Row\r\n",
            "move file(\"move\") to file(\"move\")\r\n",
            "with { confirm = true }\r\n",
            "print \"command = {command}\"\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("side_effect_editor_spans.eng"), source);
        let lines = source.lines().collect::<Vec<_>>();
        let token_at = |line_index: usize, byte_start: usize, label: &str, token_type: &str| {
            snapshot.semantic_tokens.tokens.iter().find(|token| {
                token.line == line_index
                    && token.start == utf16_len(&lines[line_index][..byte_start])
                    && token.length == utf16_len(label)
                    && token.token_type == token_type
            })
        };

        let process_line = lines[5];
        let command_occurrences = process_line
            .match_indices("command")
            .map(|(start, _)| start)
            .collect::<Vec<_>>();
        let binding_token = token_at(5, command_occurrences[0], "command", "variable")
            .expect("process binding token");
        assert!(binding_token
            .modifiers
            .iter()
            .any(|modifier| modifier == "declaration"));
        let keyword_token = token_at(5, command_occurrences[1], "command", "keyword")
            .expect("process command keyword token");
        assert!(keyword_token
            .modifiers
            .iter()
            .any(|modifier| modifier == "sideEffect"));

        let read_line = lines[10];
        let table_occurrences = read_line
            .match_indices("table")
            .map(|(start, _)| start)
            .collect::<Vec<_>>();
        assert!(token_at(10, table_occurrences[0], "table", "variable").is_some());
        let table_method =
            token_at(10, table_occurrences[1], "table", "method").expect("DB table method token");
        assert!(table_method
            .modifiers
            .iter()
            .any(|modifier| modifier == "db"));

        let write_line = lines[9];
        let rows_start = write_line.find("rows").expect("write source");
        let rows_token =
            token_at(9, rows_start, "rows", "variable").expect("write source variable token");
        assert!(rows_token
            .modifiers
            .iter()
            .any(|modifier| modifier == "sideEffect"));

        assert_no_conflicting_semantic_token_types(
            &snapshot,
            source,
            "side_effect_editor_spans.eng",
        );
        assert_no_semantic_token_overlaps(&snapshot, "side_effect_editor_spans.eng");

        let process_symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "command" && symbol.detail == "run command")
            .expect("process Outline symbol");
        assert_eq!(process_symbol.selection_line, 5);
        assert_eq!(process_symbol.selection_character, 0);

        let export_symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "summary" && symbol.detail == "export csv")
            .expect("export Outline symbol");
        assert_eq!(export_symbol.selection_line, 6);
        assert_eq!(export_symbol.selection_character, utf16_len("export "));
    }

    #[test]
    fn member_completion_uses_csv_promotion_schema_columns() {
        let source = r#"schema SensorData {
    time: DateTime index
    T_supply: AbsoluteTemperature [degC]
    T_return: AbsoluteTemperature [degC]
    m_dot: MassFlowRate [kg/s]
}

sensor = promote csv "missing.csv" as SensorData
Q = sensor.T
"#;
        let line = source
            .lines()
            .position(|line| line.contains("sensor.T"))
            .unwrap();
        let character =
            source.lines().nth(line).unwrap().find("sensor.T").unwrap() + "sensor.T".len();
        let report = check_source(
            Path::new("completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        assert!(completions
            .iter()
            .any(|completion| completion.label == "T_supply"));
        assert!(completions
            .iter()
            .any(|completion| completion.label == "T_return"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "schema"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "m_dot"));
    }

    #[test]
    fn with_block_completion_uses_owner_context() {
        let source = r#"response = http post url("https://api.example.org/hourly")
with {
    
}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("network_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        assert!(completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));
        assert!(completions
            .iter()
            .any(|completion| completion.label == "body_size_limit"));
        assert!(completions
            .iter()
            .any(|completion| completion.label == "cache_key"));
        assert!(completions
            .iter()
            .any(|completion| completion.label == "body"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "response_hash"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "recursive"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "HeatRate"));
    }

    #[test]
    fn with_block_completion_skips_existing_options() {
        let source = r#"delete dir("old")
with {
    confirm = true
    
}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("delete_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        assert!(completions
            .iter()
            .any(|completion| completion.label == "recursive"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "confirm"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));
    }

    #[test]
    fn signature_help_uses_typed_function_parameters_and_utf16_positions() {
        let source = r#"fn annotate(label: String, value: Length [m]) -> Length [m] {
    return value
}

result = annotate("🧪", 2 m)
"#;
        let line = source
            .lines()
            .position(|line| line.contains("result ="))
            .expect("call line");
        let line_text = source.lines().nth(line).expect("call source");
        let value_start = line_text.find("2 m").expect("second argument");
        let character = line_text[..value_start].encode_utf16().count();
        let report = check_source(
            Path::new("function_signature_help.eng"),
            source,
            &CheckOptions::default(),
        );

        let help = signature_help_at(&report, source, line, character)
            .expect("function call should expose signature help");
        assert_eq!(help.active_signature, 0);
        assert_eq!(help.active_parameter, 1);
        assert_eq!(
            help.signatures[0].label,
            "annotate(label: String [-], value: Length [m]) -> Length [m]"
        );
        assert_eq!(help.signatures[0].parameters[1].label, "value: Length [m]");
        assert!(help.signatures[0].parameters[1]
            .documentation
            .contains("display unit: `m`"));
        let json = signature_help_lsp_json(&help);
        assert_eq!(json["activeParameter"], 1);
        assert_eq!(
            json["signatures"][0]["parameters"][1]["label"],
            "value: Length [m]"
        );
    }

    #[test]
    fn signature_help_selects_the_innermost_multiline_call_and_ignores_comments() {
        let source = r#"fn scale(value: Length [m], factor: Ratio [1]) -> Length [m] {
    return value * factor
}
fn add(left: Length [m], right: Length [m]) -> Length [m] {
    return left + right
}

# ignored(fake_call(
result = add(
    scale(1 m, 2),
    3 m
)
"#;
        let report = check_source(
            Path::new("nested_signature_help.eng"),
            source,
            &CheckOptions::default(),
        );
        let scale_line = source
            .lines()
            .position(|line| line.contains("scale(1 m"))
            .expect("nested call line");
        let scale_text = source.lines().nth(scale_line).expect("nested call source");
        let scale_character = scale_text[..scale_text.find('2').expect("scale factor")]
            .encode_utf16()
            .count();
        let inner = signature_help_at(&report, source, scale_line, scale_character)
            .expect("inner call signature");
        assert!(inner.signatures[0].label.starts_with("scale("));
        assert_eq!(inner.active_parameter, 1);

        let add_line = source
            .lines()
            .position(|line| line.trim() == "3 m")
            .expect("outer second argument line");
        let outer = signature_help_at(&report, source, add_line, 4).expect("outer call signature");
        assert!(outer.signatures[0].label.starts_with("add("));
        assert_eq!(outer.active_parameter, 1);

        assert!(signature_help_context("fn incomplete(", 0, "fn incomplete(".len()).is_none());
        assert!(signature_help_context(
            "value = add(1 m, # comment",
            0,
            "value = add(1 m, # comment".len()
        )
        .is_none());
    }

    #[test]
    fn signature_help_resolves_zero_argument_class_object_methods() {
        let source = r#"class Construction {
    name: String
    method summary() -> String = self.name
}

wall = Construction {
    name = "south_wall"
}

summary = wall.summary()
"#;
        let line = source
            .lines()
            .position(|line| line.contains("summary ="))
            .expect("method call line");
        let line_text = source.lines().nth(line).expect("method call source");
        let character =
            line_text.find("wall.summary(").expect("method call") + "wall.summary(".len();
        let report = check_source(
            Path::new("class_method_signature_help.eng"),
            source,
            &CheckOptions::default(),
        );

        let help = signature_help_at(&report, source, line, character)
            .expect("class object method should expose signature help");
        assert_eq!(help.active_parameter, 0);
        assert_eq!(help.signatures[0].label, "wall.summary() -> String [-]");
        assert!(help.signatures[0].parameters.is_empty());
        assert!(help.signatures[0]
            .documentation
            .contains("from `Construction`"));
    }

    #[test]
    fn signature_help_uses_compiler_owned_builtin_overloads_and_percentiles() {
        let source = r#"profile = env("ENG_PROFILE", "dev")
sensor = measured(12 degC, relative_error=1 %)
range = uniform(1 kW, 2 kW)
uncertain = uniform(1 kW, 2 kW, samples=11)
tail = p05(Q, axis=Time)
"#;
        let report = check_source(
            Path::new("builtin_signature_help.eng"),
            source,
            &CheckOptions::default(),
        );

        let env_line = source
            .lines()
            .position(|line| line.contains("profile ="))
            .expect("env call line");
        let env_text = source.lines().nth(env_line).expect("env call source");
        let env_character = env_text.find("\"dev\"").expect("env fallback");
        let env_help = signature_help_at(&report, source, env_line, env_character)
            .expect("env should expose a typed signature");
        assert_eq!(env_help.active_parameter, 1);
        assert_eq!(
            env_help.signatures[0].label,
            "env(name: String, fallback?: String) -> String"
        );
        assert!(env_help.signatures[0].parameters[1]
            .documentation
            .starts_with("Optional parameter"));

        let measured_line = source
            .lines()
            .position(|line| line.contains("sensor ="))
            .expect("measured call line");
        let measured_text = source
            .lines()
            .nth(measured_line)
            .expect("measured call source");
        let measured_character = measured_text
            .find("relative_error")
            .expect("measured second argument");
        let measured_help = signature_help_at(&report, source, measured_line, measured_character)
            .expect("measured should expose both supported overloads");
        assert_eq!(measured_help.active_parameter, 1);
        assert_eq!(measured_help.signatures.len(), 2);
        assert!(measured_help
            .signatures
            .iter()
            .any(|signature| signature.label.contains("relative_error: Ratio")));

        let range_line = source
            .lines()
            .position(|line| line.contains("range ="))
            .expect("sample range call line");
        let range_text = source
            .lines()
            .nth(range_line)
            .expect("sample range call source");
        let range_character = range_text.find("2 kW").expect("sample range upper bound");
        let range_help = signature_help_at(&report, source, range_line, range_character)
            .expect("uniform should expose sampling and uncertainty overloads");
        assert_eq!(range_help.active_parameter, 1);
        assert_eq!(range_help.active_signature, 0);
        assert_eq!(range_help.signatures.len(), 2);
        assert_eq!(
            range_help.signatures[0].label,
            "uniform(lower: Quantity, upper: Quantity) -> SampleDistribution"
        );

        let uncertain_line = source
            .lines()
            .position(|line| line.contains("uncertain ="))
            .expect("uncertainty uniform call line");
        let uncertain_text = source
            .lines()
            .nth(uncertain_line)
            .expect("uncertainty uniform call source");
        let uncertain_character = uncertain_text.find("samples=").expect("samples argument");
        let uncertain_help =
            signature_help_at(&report, source, uncertain_line, uncertain_character)
                .expect("third uniform argument should select uncertainty overload");
        assert_eq!(uncertain_help.active_parameter, 2);
        assert_eq!(uncertain_help.active_signature, 1);
        assert!(uncertain_help.signatures[1].label.contains("samples?: Int"));

        let percentile_line = source
            .lines()
            .position(|line| line.contains("tail ="))
            .expect("percentile call line");
        let percentile_text = source
            .lines()
            .nth(percentile_line)
            .expect("percentile call source");
        let percentile_character = percentile_text.find("axis=").expect("percentile axis");
        let percentile_help =
            signature_help_at(&report, source, percentile_line, percentile_character)
                .expect("valid numeric percentile should expose a materialized signature");
        assert_eq!(percentile_help.active_parameter, 1);
        assert!(percentile_help.signatures[0].label.starts_with("p05("));
    }

    #[test]
    fn user_function_signature_takes_precedence_over_builtin_catalog() {
        let source = r#"fn mean(value: Number) -> Number {
    return value
}

result = mean(1)
"#;
        let line = source
            .lines()
            .position(|line| line.contains("result ="))
            .expect("call line");
        let line_text = source.lines().nth(line).expect("call source");
        let character = line_text.find('1').expect("call argument");
        let report = check_source(
            Path::new("builtin_shadow_signature_help.eng"),
            source,
            &CheckOptions::default(),
        );

        let help = signature_help_at(&report, source, line, character)
            .expect("shadowing user function should expose signature");
        assert_eq!(
            help.signatures[0].label,
            "mean(value: Number [-]) -> Number [-]"
        );
        assert!(help.signatures[0]
            .documentation
            .starts_with("User-defined function"));
    }

    #[test]
    fn function_argument_completion_uses_uncertainty_context() {
        let source = "Q = distribution(kind=normal, st";
        let line = 0;
        let character = source.len();
        let report = check_source(
            Path::new("uncertainty_arg_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        let std = completions
            .iter()
            .find(|completion| completion.label == "std")
            .expect("distribution argument completion should include std");
        assert_eq!(std.kind, "property");
        assert_eq!(std.detail, "uncertainty standard deviation option");
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "kind"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "target"));

        let source = "Q = distribution(";
        let report = check_source(
            Path::new("distribution_arg_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, source.len());
        for label in ["kind", "mean", "std", "lower", "upper", "samples"] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label && completion.kind == "property"),
                "distribution argument completion should include property {label}"
            );
        }
        for alias in [
            "distribution",
            "mu",
            "sigma",
            "min",
            "max",
            "n",
            "gain",
            "bias",
            "uncertainty",
            "error",
        ] {
            assert!(
                !completions
                    .iter()
                    .any(|completion| completion.label == alias),
                "uncertainty argument completion should hide alias {alias}"
            );
        }
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "cache_key"));

        let source = r#"Q = distribution(
    kind=normal,
    st"#;
        let line = 2;
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("multiline_distribution_arg_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);
        assert!(completions
            .iter()
            .any(|completion| completion.label == "std" && completion.kind == "property"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "kind"));
    }

    #[test]
    fn snapshot_exposes_model_and_prediction_member_fields() {
        let source = concat!(
            "designs = sample lhs\n",
            "with {\n",
            "    count = 4\n",
            "    seed = 5\n",
            "    cooling_cop = uniform(2.5, 5.0)\n",
            "}\n",
            "results = derive designs column annual_electricity = 10000 kWh - cooling_cop * 500 kWh\n",
            "model = train regression results\n",
            "with {\n",
            "    target = annual_electricity\n",
            "    features = [cooling_cop]\n",
            "    test = 0.25\n",
            "    seed = 7\n",
            "}\n",
            "predictions = predict model using designs\n",
            "metrics = evaluate(model)\n",
            "model_status = model.status\n",
            "model_error = model.rmse\n",
            "evaluation_status = metrics.status\n",
            "evaluation_hash = metrics.evaluation_data_hash\n",
            "prediction_cases = predictions.case_count\n",
            "prediction_output = predictions.output_column\n",
        );
        let snapshot = snapshot_for_source(Path::new("model_prediction_members.eng"), source);

        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "model.rmse"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "metrics.evaluation_data_hash"));
        assert!(snapshot
            .completions
            .iter()
            .any(|completion| completion.label == "predictions.output_column"));
        let model_line = source
            .lines()
            .position(|line| line.contains("model_status ="))
            .expect("model status line");
        let model_member_completions = completion_items_for_source_position(
            Path::new("model_prediction_members.eng"),
            source,
            model_line,
            "model_status = model.".len(),
        );
        let rmse_completion = model_member_completions
            .iter()
            .find(|completion| completion.label == "rmse")
            .expect("model member completion should include rmse");
        assert_eq!(rmse_completion.detail, "model root-mean-square error");
        assert!(model_member_completions
            .iter()
            .any(|completion| completion.label == "train_count"));
        let metrics_line = source
            .lines()
            .position(|line| line.contains("evaluation_hash ="))
            .expect("evaluation hash line");
        let metrics_member_completions = completion_items_for_source_position(
            Path::new("model_prediction_members.eng"),
            source,
            metrics_line,
            "evaluation_hash = metrics.".len(),
        );
        assert!(metrics_member_completions
            .iter()
            .any(|completion| completion.label == "evaluation_data_hash"));
        assert!(metrics_member_completions
            .iter()
            .any(|completion| completion.label == "test_count"));
        let prediction_line = source
            .lines()
            .position(|line| line.contains("prediction_output ="))
            .expect("prediction output line");
        let prediction_member_completions = completion_items_for_source_position(
            Path::new("model_prediction_members.eng"),
            source,
            prediction_line,
            "prediction_output = predictions.".len(),
        );
        let output_completion = prediction_member_completions
            .iter()
            .find(|completion| completion.label == "output_column")
            .expect("prediction member completion should include output_column");
        assert_eq!(output_completion.detail, "prediction output column name");
        assert!(prediction_member_completions
            .iter()
            .any(|completion| completion.label == "error_estimate_column"));
        assert!(prediction_member_completions
            .iter()
            .any(|completion| completion.label == "error_estimate_method"));
        assert!(!prediction_member_completions
            .iter()
            .any(|completion| completion.label == "confidence_column"));
        let rmse_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.name == "model.rmse")
            .expect("model member field should expose hover metadata");
        assert_eq!(rmse_hover.kind, "model_field");
        assert_eq!(rmse_hover.quantity_kind, "DimensionlessNumber");
        let rmse_markdown = hover_json(rmse_hover)["contents"]["value"]
            .as_str()
            .expect("model member hover should render markdown")
            .to_owned();
        assert!(rmse_markdown.contains("Kind: Model field"));
        assert!(!rmse_markdown.contains("Kind: `model_field`"));
        let output_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.name == "predictions.output_column")
            .expect("prediction member field should expose hover metadata");
        assert_eq!(output_hover.kind, "prediction_table_field");
        assert_semantic_token_on_line(
            &snapshot,
            source,
            "model_error =",
            "rmse",
            "property",
            "model",
        );
        assert_semantic_token_on_line(
            &snapshot,
            source,
            "prediction_output =",
            "output_column",
            "property",
            "model",
        );
    }

    #[test]
    fn function_argument_completion_uses_model_context() {
        let source = "model = regression(split, fe";
        let line = 0;
        let character = source.len();
        let report = check_source(
            Path::new("model_arg_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        let features = completions
            .iter()
            .find(|completion| completion.label == "features")
            .expect("regression argument completion should include features");
        assert_eq!(features.kind, "property");
        assert_eq!(features.detail, "model feature columns");
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "sigma"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "cache_key"));

        let source = "model = regression(split, ";
        let completions = completion_items_for_source_position(
            Path::new("model_arg_completion.eng"),
            source,
            0,
            source.len(),
        );
        for label in ["features", "target", "test"] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label),
                "regression argument completion should include canonical option {label}"
            );
        }
        for alias in ["x", "y", "test_fraction", "layers"] {
            assert!(
                !completions
                    .iter()
                    .any(|completion| completion.label == alias),
                "regression argument completion should hide alias {alias}"
            );
        }

        let source = r#"model = regression(
    split,
    fe"#;
        let line = 2;
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("multiline_model_arg_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);
        assert!(completions
            .iter()
            .any(|completion| completion.label == "features" && completion.kind == "property"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "sigma"));
    }

    #[test]
    fn with_block_completion_uses_plot_context() {
        let source = r#"plot Q_sensor over Time
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("plot_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        assert!(completions
            .iter()
            .any(|completion| completion.label == "confidence_band"));
        assert!(completions
            .iter()
            .any(|completion| completion.label == "unit y"));
        assert!(completions
            .iter()
            .any(|completion| completion.label == "unit x"));
        assert!(completions
            .iter()
            .any(|completion| completion.label == "title"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "unit"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));

        let source = r#"plot Q_sensor over Time
with {
    unit y = kW

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("plot_with_existing_unit_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        assert!(completions
            .iter()
            .any(|completion| completion.label == "unit x"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "unit y"));
    }

    #[test]
    fn with_block_completion_uses_require_one_context() {
        let source = r#"selected = require_one rows
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("require_one_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        assert!(completions
            .iter()
            .any(|completion| completion.label == "on_none"));
        assert!(completions
            .iter()
            .any(|completion| completion.label == "on_many"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));
    }

    #[test]
    fn with_block_completion_uses_timeseries_context() {
        let source = r#"Q_series: TimeSeries[Time] of HeatRate [kW] = 5 kW
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("timeseries_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        assert!(completions
            .iter()
            .any(|completion| completion.label == "sensor_std"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));
    }

    #[test]
    fn with_block_completion_uses_write_context() {
        let source = r#"write text "out.txt", "ok"
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("write_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        assert!(completions
            .iter()
            .any(|completion| completion.label == "overwrite"));
        assert!(completions
            .iter()
            .any(|completion| completion.label == "mode"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "transaction"));
    }

    #[test]
    fn with_block_completion_uses_db_write_context() {
        let source = r#"write sensor to db.table("sensor")
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("db_write_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        for label in ["mode", "key", "transaction", "overwrite"] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label),
                "DB write with-block completion should include {label}"
            );
        }
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));
    }

    #[test]
    fn with_block_completion_uses_process_cache_context() {
        let source = r#"process_result = run command "tool"
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("process_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        for label in [
            "expected_outputs",
            "tool_version",
            "allow_failure",
            "cache_ttl",
        ] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label),
                "process with-block completion should include {label}"
            );
        }
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "transaction"));
    }

    #[test]
    fn with_block_completion_uses_http_cache_context() {
        let source = r#"response = http get url("https://api.example.org/weather")
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("http_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        for label in [
            "query",
            "headers",
            "expected_sha256",
            "body_size_limit",
            "cache_ttl",
            "status_code",
        ] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label),
                "HTTP with-block completion should include {label}"
            );
        }
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "transaction"));
    }

    #[test]
    fn with_block_completion_uses_download_cache_context() {
        let source = r#"download url("https://example.org/file.csv") to file("outputs/file.csv")
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("download_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        for label in [
            "offline_response",
            "expected_sha256",
            "response_body_limit",
            "cache_ttl",
        ] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label),
                "download with-block completion should include {label}"
            );
        }
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "body_size_limit"));
    }

    #[test]
    fn with_block_completion_uses_render_template_context() {
        let source = r#"render template file("model/base.txt")
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("render_template_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        for label in ["values", "output", "missing", "overwrite", "artifact_kind"] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label),
                "render template with-block completion should include {label}"
            );
        }
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));
    }

    #[test]
    fn with_block_completion_uses_apply_template_context() {
        let source = r#"case_inputs = apply case_input_template over cases
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("apply_template_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        for label in [
            "template",
            "values",
            "output",
            "missing",
            "overwrite",
            "artifact_kind",
        ] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label),
                "apply with-block completion should include {label}"
            );
        }
        let template_completion = completions
            .iter()
            .find(|completion| completion.label == "template")
            .expect("apply with-block completion should include template");
        assert_eq!(template_completion.kind, "property");
        assert_eq!(template_completion.detail, "template source file");
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));
    }

    #[test]
    fn with_block_completion_uses_native_case_run_context() {
        let source = r#"case_runs = apply run_case over case_inputs
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("run_case_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        for label in [
            "results",
            "result",
            "manifest",
            "on_error",
            "resume",
            "overwrite",
            "scheduler",
            "workers",
        ] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label),
                "run_case with-block completion should include {label}"
            );
        }
        for unrelated in ["template", "artifact_kind", "cache", "cache_key"] {
            assert!(
                !completions
                    .iter()
                    .any(|completion| completion.label == unrelated),
                "run_case with-block completion should exclude {unrelated}"
            );
        }
    }

    #[test]
    fn with_block_completion_uses_model_training_context() {
        let source = r#"model = mlp(split)
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("model_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        for label in [
            "algorithm",
            "features",
            "target",
            "test",
            "hidden",
            "epochs",
            "cache_key",
        ] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label),
                "model training with-block completion should include {label}"
            );
        }
        for alias in ["x", "y", "test_fraction", "layers"] {
            assert!(
                !completions
                    .iter()
                    .any(|completion| completion.label == alias),
                "model training with-block completion should hide alias {alias}"
            );
        }
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));
    }

    #[test]
    fn with_block_completion_uses_model_evaluation_context() {
        let source = r#"metrics = evaluate(model)
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("model_evaluation_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        for label in ["split", "cache_key"] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label),
                "model evaluation with-block completion should include {label}"
            );
        }
        let split_completion = completions
            .iter()
            .find(|completion| completion.label == "split")
            .expect("model evaluation with-block completion should include split");
        assert_eq!(split_completion.kind, "property");
        assert_eq!(
            split_completion.detail,
            "Train/test split to evaluate or lint"
        );
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));
    }

    #[test]
    fn with_block_completion_uses_simulate_context() {
        let source = r#"simulate RoomThermal
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("simulate_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        for label in [
            "timestep",
            "duration",
            "solver",
            "tolerance",
            "inputs",
            "initial",
        ] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label),
                "simulate with-block completion should include {label}"
            );
        }
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));
    }

    #[test]
    fn with_block_completion_uses_solve_context() {
        let source = r#"solve component_graph
with {

}
"#;
        let line = source
            .lines()
            .position(|line| line.trim().is_empty())
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("solve_with_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        for label in [
            "initial",
            "initial_derivative",
            "initial_algebraic",
            "algebraic_initialization",
            "inputs",
            "jacobian",
            "mass_matrix",
            "max_iter",
            "finite_difference_step",
            "damping",
            "line_search_steps",
            "relaxation",
            "residual_scale",
            "residual_scales",
            "consistency_tolerance",
            "variable_scale",
            "variable_scales",
        ] {
            assert!(
                completions
                    .iter()
                    .any(|completion| completion.label == label),
                "solve with-block completion should include {label}"
            );
        }
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "expected_sha256"));
    }

    #[test]
    fn snapshot_exposes_function_signature_hover_and_completion() {
        let source = r#"fn heat_loss(UA: Conductance [W/K], dT: TemperatureDelta [K]) -> HeatRate [W] {
    UA_local = UA
    dT_local = dT
    unresolved_local = missing_name
    return UA_local * dT_local
}

Q = heat_loss(150 W/K, 8 K)
"#;
        let snapshot = snapshot_for_source(Path::new("functions.eng"), source);

        let function_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.kind == "function" && hover.name == "heat_loss")
            .expect("function signature hover should be present");
        assert!(function_hover
            .detail
            .contains("fn heat_loss(UA: Conductance [W/K], dT: TemperatureDelta [K])"));
        assert!(function_hover.detail.contains("-> HeatRate [W]"));
        assert!(function_hover.detail.contains("locals UA_local, dT_local"));
        let local_hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.kind == "function_local" && hover.name == "heat_loss.UA_local")
            .expect("typed function-local hover should be present");
        assert_eq!(local_hover.quantity_kind, "Conductance");
        assert_eq!(local_hover.display_unit, "W/K");
        assert_eq!(local_hover.status.as_deref(), Some("typed"));
        assert!(snapshot.inlay_hints.iter().any(|hint| {
            hint.line == 1 && hint.name == "UA_local" && hint.label == ": Conductance [W/K]"
        }));
        assert!(snapshot.inlay_hints.iter().any(|hint| {
            hint.line == 2 && hint.name == "dT_local" && hint.label == ": TemperatureDelta [K]"
        }));
        assert!(!snapshot
            .inlay_hints
            .iter()
            .any(|hint| hint.name == "unresolved_local"));
        let function_symbol = snapshot
            .document_symbols
            .iter()
            .find(|symbol| symbol.name == "heat_loss")
            .expect("function outline symbol should be present");
        assert!(function_symbol
            .children
            .iter()
            .any(|symbol| symbol.name == "UA_local" && symbol.detail == "local Conductance [W/K]"));
        assert!(snapshot.completions.iter().any(|completion| {
            completion.label == "heat_loss"
                && completion.kind == "function"
                && completion.detail.contains("-> HeatRate [W]")
        }));
    }

    #[test]
    fn snapshot_exposes_where_local_hover() {
        let source = r#"Q_coil = 5 kW
E_coil = integrate Q_for_energy over Time
where {
    Q_for_energy = Q_coil
}
"#;
        let snapshot = snapshot_for_source(Path::new("where.eng"), source);

        let hover = snapshot
            .hovers
            .iter()
            .find(|hover| hover.kind == "where_local" && hover.name == "where.Q_for_energy")
            .expect("where local hover should be present");
        assert_eq!(hover.quantity_kind, "HeatRate");
        assert_eq!(hover.display_unit, "W");
        assert!(hover.detail.contains("owner line 2"));
        assert!(hover.detail.contains("Q_for_energy"));
        assert!(hover.detail.contains("= Q_coil"));
        assert!(snapshot.inlay_hints.iter().any(|hint| {
            hint.line == 3
                && hint.name == "Q_for_energy"
                && hint.label == ": HeatRate [W]"
                && hint.tooltip.contains("`where` block for line 2")
        }));
    }

    #[test]
    fn snapshot_marks_object_copy_with_semantic_modifiers() {
        let source = r#"class Construction {
    conductance: Conductance [W/K]
}

wall = Construction {
    conductance = 120 W/K
}

better_wall = wall with {
    conductance = 100 W/K
}

copy_missing = nope with {
    conductance = 90 W/K
}
"#;
        let snapshot = snapshot_for_source(Path::new("object_copy_with_modifiers.eng"), source);

        for (line, source_object) in [
            ("better_wall = wall with", "wall"),
            ("copy_missing = nope with", "nope"),
        ] {
            assert_semantic_token_on_line_with_modifier(
                &snapshot,
                source,
                line,
                source_object,
                "variable",
                "model",
            );
            assert_semantic_token_on_line_with_modifier(
                &snapshot, source, line, "with", "keyword", "model",
            );
            assert_no_semantic_token_on_line_with_empty_modifiers(
                &snapshot, source, line, "with", "keyword",
            );
        }
    }

    #[test]
    fn class_diagnostics_use_exact_utf16_source_ranges() {
        let source = concat!(
            "prefix = \"\u{1f600}\"\r\n",
            "class BadClass {\r\n",
            "    distance: Length [m] = \"\u{1f600}\" // repeated \"\u{1f600}\"\r\n",
            "    bad_type: MissingType\r\n",
            "    name: String\r\n",
            "    validate { name } // repeated name\r\n",
            "    method bad() -> Length [m] = self.name // repeated self.name\r\n",
            "}\r\n",
            "wall = BadClass {\r\n",
            "    name = \"wall\"\r\n",
            "    extra = 1\r\n",
            "}\r\n",
            "class Limit {\r\n",
            "    amount: Conductance [W/K]\r\n",
            "    validate { amount > 0 W/K }\r\n",
            "}\r\n",
            "failed = Limit {\r\n",
            "    amount = 0 W/K // repeated 0 W/K\r\n",
            "}\r\n",
            "empty_limit = Limit {\r\n",
            "}\r\n",
            "missing_class = MissingClass {\r\n",
            "    value = 1\r\n",
            "}\r\n",
            "copy_missing = nope with {\r\n",
            "    distance = 1 m\r\n",
            "}\r\n",
            "bad_call = wall.missing()\r\n",
            "unknown_call = ghost.missing(\"\u{1f600}\") // repeated ghost missing \"\u{1f600}\"\r\n",
            "class Zone {\r\n",
            "    name: String\r\n",
            "    method summary() -> String = self.name\r\n",
            "}\r\n",
            "class Building {\r\n",
            "    zone: Zone\r\n",
            "    name: String\r\n",
            "}\r\n",
            "zone = Zone {\r\n",
            "    name = \"office\"\r\n",
            "}\r\n",
            "building = Building {\r\n",
            "    zone = zone\r\n",
            "    name = \"Lab\"\r\n",
            "}\r\n",
            "bad_nested_field = building.unknown.summary()\r\n",
            "bad_nested_type = building.name.summary()\r\n",
            "bad_field_access = building.zone.unknown\r\n",
            "bad_non_object_access = building.name.length\r\n",
        );
        let snapshot = snapshot_for_source(Path::new("class_diagnostic_utf16_ranges.eng"), source);
        let assert_range = |code: &str, line_needle: &str, expected: &str| {
            let (line_index, line) = source
                .lines()
                .enumerate()
                .find(|(_, line)| line.contains(line_needle))
                .unwrap_or_else(|| panic!("missing source line `{line_needle}`"));
            let diagnostic = snapshot
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == code && diagnostic.line == line_index + 1)
                .unwrap_or_else(|| {
                    panic!(
                        "missing {code} on `{line_needle}`: {:?}",
                        snapshot.diagnostics
                    )
                });
            let byte_start = line
                .find(expected)
                .unwrap_or_else(|| panic!("missing `{expected}` on `{line}`"));
            assert_eq!(
                diagnostic.start_character,
                utf16_len(&line[..byte_start]),
                "{code} start"
            );
            assert_eq!(
                diagnostic.end_character,
                utf16_len(&line[..byte_start + expected.len()]),
                "{code} end"
            );
        };

        for (code, line, expected) in [
            (
                "E-CLASS-FIELD-TYPE-001",
                "distance: Length",
                "\"\u{1f600}\"",
            ),
            ("E-CLASS-FIELD-TYPE-002", "bad_type:", "MissingType"),
            ("E-CLASS-VALIDATION-001", "validate { name }", "name"),
            ("E-CLASS-METHOD-RETURN-001", "method bad()", "self.name"),
            ("E-CLASS-FIELD-UNKNOWN-001", "extra =", "extra"),
            ("E-CLASS-VALIDATION-002", "amount = 0", "0 W/K"),
            (
                "E-CLASS-FIELD-MISSING-001",
                "empty_limit = Limit",
                "empty_limit",
            ),
            ("E-CLASS-OBJECT-001", "missing_class =", "MissingClass"),
            ("E-CLASS-COPY-001", "copy_missing =", "nope"),
            ("E-CLASS-OBJECT-002", "distance = 1", "distance"),
            ("E-CLASS-METHOD-CALL-002", "bad_call =", "missing"),
            ("E-CLASS-METHOD-CALL-003", "unknown_call =", "\"\u{1f600}\""),
            ("E-CLASS-METHOD-CALL-001", "unknown_call =", "ghost"),
            ("E-CLASS-METHOD-CALL-004", "bad_nested_field =", "unknown"),
            ("E-CLASS-METHOD-CALL-005", "bad_nested_type =", "name"),
            ("E-CLASS-FIELD-ACCESS-001", "bad_field_access =", "unknown"),
            (
                "E-CLASS-FIELD-ACCESS-002",
                "bad_non_object_access =",
                "name",
            ),
        ] {
            assert_range(code, line, expected);
        }
    }

    #[test]
    fn explicit_class_member_diagnostic_uses_exact_utf16_source_range() {
        let source = concat!(
            "prefix = \"😀\"\r\n",
            "class Zone {\r\n",
            "    capacity: HeatCapacity [J/K]\r\n",
            "}\r\n",
            "office = Zone {\r\n",
            "    capacity = 120000 J/K\r\n",
            "}\r\n",
            "capacity_label: String = office.capacity // repeated office.capacity 😀\r\n",
        );
        let snapshot = snapshot_for_source(
            Path::new("explicit_class_member_diagnostic_utf16.eng"),
            source,
        );
        let line_index = source
            .lines()
            .position(|line| line.contains("capacity_label:"))
            .expect("explicit class member declaration line");
        let line = source.lines().nth(line_index).expect("source line");
        let expected = "office.capacity";
        let byte_start = line.find(expected).expect("class member expression");
        let diagnostic = snapshot
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "E-CLASS-MEMBER-TYPE-001")
            .unwrap_or_else(|| {
                panic!(
                    "missing class member diagnostic: {:?}",
                    snapshot.diagnostics
                )
            });

        assert_eq!(diagnostic.line, line_index + 1);
        assert_eq!(diagnostic.start_character, utf16_len(&line[..byte_start]));
        assert_eq!(
            diagnostic.end_character,
            utf16_len(&line[..byte_start + expected.len()])
        );
    }

    #[test]
    fn object_literal_completion_marks_required_and_default_fields() {
        let source = r#"class Construction {
    name: String
    conductance: Conductance [W/K]
    thickness: Length [m] = 0.2 m
}

wall = Construction {

}
"#;
        let object_start_line = source
            .lines()
            .position(|line| line.contains("wall = Construction {"))
            .unwrap();
        let line = object_start_line + 1;
        let character = 0;
        let report = check_source(
            Path::new("class_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        let name = completions
            .iter()
            .find(|completion| completion.label == "name")
            .expect("object literal completion should include required name field");
        assert!(name
            .detail
            .contains("required String [-] from Construction"));
        let thickness = completions
            .iter()
            .find(|completion| completion.label == "thickness")
            .expect("object literal completion should include defaulted thickness field");
        assert!(thickness
            .detail
            .contains("default = 0.2 m Length [m] from Construction"));
        assert!(!completions
            .iter()
            .any(|completion| completion.label == "schema"));
    }

    #[test]
    fn building_module_completion_exposes_imported_native_class_fields() {
        let source = r#"use eng.building

building = Construction {

}
"#;
        let object_start_line = source
            .lines()
            .position(|line| line.contains("building = Construction {"))
            .expect("Construction object literal");
        let line = object_start_line + 1;
        let report = check_source(
            Path::new("building_module_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, 0);

        assert!(report
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code != "W-STDLIB-MODULE-PLANNED"));
        assert!(completions.iter().any(|completion| {
            completion.label == "name"
                && completion
                    .detail
                    .contains("required String [-] from Construction")
        }));
        assert!(completions.iter().any(|completion| {
            completion.label == "u_value"
                && completion
                    .detail
                    .contains("required ThermalTransmittance [W/m2/K] from Construction")
        }));
        assert!(completions.iter().any(|completion| {
            completion.label == "thickness"
                && completion
                    .detail
                    .contains("default = 0.2 m Length [m] from Construction")
        }));
        let snapshot = snapshot_from_report_with_source(&report, Some(source));
        assert_no_semantic_token_overlaps(&snapshot, "building_module_completion.eng");
        assert!(snapshot.semantic_tokens.tokens.iter().any(|token| {
            token.line == 0
                && token.token_type == "namespace"
                && semantic_token_source_text(source, token) == Some("eng.building")
        }));
        assert!(!snapshot.semantic_tokens.tokens.iter().any(|token| {
            token.line == 0
                && token.token_type == "variable"
                && semantic_token_source_text(source, token) == Some("building")
        }));
    }

    #[test]
    fn member_completion_marks_class_field_requirements() {
        let source = r#"class Construction {
    name: String
    thickness: Length [m] = 0.2 m
    method summary() -> String = self.name
}

wall = Construction {
    name = "south_wall"
}

wall_value = wall.
"#;
        let line = source
            .lines()
            .position(|line| line.contains("wall_value"))
            .unwrap();
        let character = source.lines().nth(line).unwrap().len();
        let report = check_source(
            Path::new("class_member_completion.eng"),
            source,
            &CheckOptions::default(),
        );
        let completions = completion_items_at(&report, source, line, character);

        assert!(completions.iter().any(|completion| {
            completion.label == "name"
                && completion
                    .detail
                    .contains("required String [-] from Construction")
        }));
        assert!(completions.iter().any(|completion| {
            completion.label == "thickness"
                && completion
                    .detail
                    .contains("default = 0.2 m Length [m] from Construction")
        }));
        assert!(completions.iter().any(|completion| {
            completion.label == "summary()"
                && completion.detail.contains("String [-] from Construction")
        }));
    }

    #[test]
    fn snapshot_exposes_normalized_object_validation_results() {
        let source = r#"class Construction {
    conductance: Conductance [W/K]
    validate {
        conductance > 0 W/K
    }
}

good = Construction {
    conductance = 10 W/K
}

bad = Construction {
    conductance = 0 W/K
}
"#;
        let snapshot = snapshot_for_source(Path::new("class_validation_snapshot.eng"), source);
        let json = snapshot_json(&snapshot);
        let validations = json["validations"]
            .as_array()
            .expect("snapshot validation records");

        assert_eq!(validations.len(), 3);
        let good = validations
            .iter()
            .find(|validation| validation["target"] == "good")
            .expect("passing object validation");
        assert_eq!(good["kind"].as_str(), Some("class_object_validation"));
        assert_eq!(good["status"].as_str(), Some("pass"));
        assert_eq!(good["source_span"]["line"].as_u64(), Some(8));
        assert_eq!(good["rule_source_span"]["line"].as_u64(), Some(4));

        let bad = validations
            .iter()
            .find(|validation| validation["target"] == "bad")
            .expect("failing object validation");
        assert_eq!(bad["status"].as_str(), Some("fail"));
        assert_eq!(bad["source_span"]["line"].as_u64(), Some(12));
        assert_eq!(bad["left_value"].as_str(), Some("0 W/K"));
        assert_eq!(bad["right_value"].as_str(), Some("0 W/K"));
    }
}
