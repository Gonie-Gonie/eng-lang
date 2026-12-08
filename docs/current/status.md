# Current Project Status

This page is the authoritative short-form status layer for contributors and LLM
agents. It describes the public package first. Internal implementation tracks
are summarized separately in [main_internal_status.md](main_internal_status.md).

## Release State

| Field | Value |
|---|---|
| Current package line | `v0.2.0` |
| Active target | `v0.2.0` consolidated research package |
| Workspace package version | `0.2.0` |
| Release channel | consolidated research package; publication state tracked separately |

EngLang `v0.2.0` is the current package version. The GitHub Release
page and attached assets are audited in
[release-state.md](../release/release-state.md).

EngLang is a semantic engineering workflow language. It is not a complete
engineering simulation solver. Advanced solver-centered implementation tracks remain
outside the stable public scope even when present in the package source.

## Product Statement

EngLang helps engineers and LLM-generated code preserve units, quantities,
schemas, axes, provenance, plots, and review artifacts across typed data
analysis and simulation-result validation.

System simulation is a supporting capability when it produces typed TimeSeries
and reviewable residual/convergence artifacts. It is not the primary product
identity.

## Public Package Features

Public package behavior is documented, tested, usable through the package
workflow, and covered by the breaking-change policy.

### Core Language And Data Boundary

- Top-level file execution without `script main`.
- Root `args { ... }` for String/path/CsvFile/DirectoryPath, primitive
  Bool/Int/Count/Float values, exact Gregorian Date and zoned DateTime values,
  and registry quantity values with optional display-unit annotations.
  Quantity defaults and CLI overrides normalize into the declared display unit
  for native scalar, formatting, and uncertainty paths; temporal values
  normalize into their exact table-predicate and formatting representation.
- Fast `=` bindings, explicit quantity declarations, and `:=` rejection.
- Native Gregorian `date(year, month, day)` values for Int literals,
  Int bindings, and Args Int fields, with leap-year/month-length diagnostics,
  Date aliases, print reuse, `typed_payload.temporal_values[]`, and scalar
  object-store temporal values.
- Top-level importable `const`, pure scalar `fn`, checked return dimensions,
  relative file imports, and no imported executable-body side effects.
- Built-in quantity/unit registry with `degC` as the canonical ASCII
  temperature spelling.
- Typed CSV promotion and JSON-record table promotion for schema/data boundaries.
- DateTime-indexed table metadata, row-level promoted-table runtime pages, source hash
  provenance, `typed_payload.table_diagnostics[]` summaries for promoted data,
  `typed_payload.table_selections[]` records for deterministic promoted-table row
  selection, `typed_payload.table_transforms[]` records for filter/select/derive/sort/require_one/join
  row counts, compiler-planned nested predicate execution with schema-typed
  operands, canonical-unit numeric comparison, null-safe Bool/Date/DateTime
  behavior, compiler/runtime-shared temporal validation with exact RHS
  diagnostics, selected columns, derived columns, sort keys, predicate evidence,
  typed canonical join-key comparison, content-hashed filter/select/derive/sort/join
  object-store tables materialized after their promoted/generated, case, or
  prediction source stage and consumable by later transforms, standard-text and
  DB writes, model inputs, and other table consumers, join pair counts, and
  row-level diagnostics,
  `typed_payload.timeseries_coverage[]` records for DateTime-indexed
  promoted-table coverage, native `method = interpolate` fill outputs plus
  explicit non-mutating `record_only` policies in
  `typed_payload.timeseries_fill[]`, `typed_payload.timeseries_quality[]`
  coverage/fill summaries, filled TimeSeries outputs consumable by native
  statistics and HeatRate integration, compiler-planned native
  `typed_payload.expectation_suites[]` results over promoted and native
  materialized transform tables with duration and bound-unit conversion,
  `typed_payload.quality_results[]` common quality records for
  TimeSeries, validation, schema-constraint, and expectation-suite results,
  row/field failure details, report-facing `report_spec.quality_report`, HTML
  Quality Report tables, and IDE Quality inspector payloads,
  `typed_payload.time_alignments[]` RMSE-referenced comparison metadata plus
  native exact/nearest/linear alignment and resampling outputs, without
  unrelated table-column pair expansion,
  `typed_payload.component_solutions[].input_sources[]` records for actual
  component/DAE TimeSeries-to-input lineage and sampling policy,
  `typed_payload.sample_tables[]` summaries and row previews for generated
  and promoted sample/case tables, `typed_payload.case_tables[]` case summary rows with
  pending/succeeded/failed/skipped counts, collection status, scheduler hooks,
  and cache hit/miss counts,
  `typed_payload.case_manifests[]` case row manifests with sample row hashes and
  process-output enrichment, and `typed_payload.case_diagnostics[]` duplicate,
  output, step, directory, and cache-skip diagnostics.

### TimeSeries, Plot, Report, And Review

- Unit-aware TimeSeries calculation on the documented public paths.
- TimeSeries statistics: native mean, time-weighted mean, sum, median, standard
  deviation, percentile, `duration_above(series, threshold)` scalar and
  summary values, and trapezoidal integration.
- Explicit statistic, integration, and RMSE declarations materialize numeric
  values in their declared display units for artifact and print/export reuse.
- PlotSpec v1 line plots, measured-vs-simulated multi-series line plots, SVG
  output, plot manifests, report HTML, review JSON, report spec, and result
  artifacts.
- Unit-aware `print` and explicit one-row summary CSV export.

### Validation Workflow

- Measured-vs-simulated workflow for the documented scope:
  weather/measured CSV promotion, explicit `TimeSeries[Time]` input contract,
  typed simulation TimeSeries output, native `rmse(left, right)` metric,
  validation result, time-alignment metadata, and multi-series PlotSpec.

This validation workflow demonstrates how simulation output can become typed
review material. It is not a broad solver claim.

### Explicit Side Effects

- Typed path helpers: `file`, `dir`, `join`, `parent`, `stem`, `extension`.
- Provenance-visible `exists`.
- Typed `url("https://...")` values and native non-secret
  `env("NAME", "fallback")` values with resolved/fallback/missing provenance,
  explicit missing-value failure, and run-lock dependency hashing.
- Read-only UTF-8 `read text`, `read json`, and `read toml` expressions with
  source-relative resolution and source hash provenance; `read json` payloads
  can be promoted to config contracts or JSON-record tables.
- Explicit `write text/json`, constrained copy/move/delete/mkdir file operations,
  native `render template` generated inputs with render manifests, CSV
  overwrite hardening, and `output_manifest.json`.
- Template rendering is exposed only as the `render template ...` command form;
  `render(...)` reports `E-RENDER-CALL-001` with the supported spelling.
- Structured `log debug/info/warn/error` and `run_log.json`.
- Explicit `run command`, `ProcessResult`, `env`, `timeout`, `retry`,
  `tool_version`, expected-output contracts, stdout/stderr hashes, and
  `process_results.json`.
- Named `test` blocks, checked assertions, golden artifact comparisons, and
  `test_results.json`.
- `eng run --profile safe|normal|repro` runtime policy basics.

### Package And IDE

- Standalone packaged runner with `.engpkg`, `.lock`, Args help, dependency
  copying, package smoke, curated PDF docs, release zip, and SHA256 checksum.
- Portable native IDE smoke path for open/check/save/run,
  diagnostics, variable summaries, schema/TimeSeries/metric/validation/alignment
  inspectors, an uncertainty inspector that separates runtime results from
  static plans, a separate advanced System inspector for solver results,
  state-space operators, and equation dependencies, checked-code role-aware
  highlight overlay, module registry browser, table transform inspector rows,
  PlotSpec viewing, report opening, and side-effect artifact panels.
- Native IDE call help now uses the same compiler report and typed signature
  resolver as the LSP for local/imported user functions, zero-argument
  class-object methods, and compiler-owned built-in overloads. It validates
  UTF-16 caret positions and all modified open EngLang imports, rejects stale
  responses, and shares its report with live checks. Exact inputs reuse the
  same report during a hard two-second window; eligible token-stable trivia and
  final scalar-declaration suffix edits use the compiler's bounded incremental
  recheck without extending that window. An unchanged typed Args block may
  supply registry quantity `args.<field>` values to that suffix after its
  fields, units, resolved values, and spans are verified. In a strict document
  containing only unchanged supported imports, one root Args block, and a
  scalar declaration suffix, edits to Args fields, defaults, and units reparse
  that block and reanalyze the complete dependent suffix. Reproducible
  non-secret CLI values are replayed. A second strict path,
  `recheck_function_block_incrementally`, reparses exactly one root pure scalar
  function plus its dependent scalar declaration suffix, including function
  renames, scalar parameter/return type and unit changes, fast local
  additions/removals, and line shifts. When the function's public name,
  parameter contracts, and return contract remain stable, the same entry point
  can instead preserve an unchanged native workflow tail while replacing the
  function body and its typed local metadata. It validates and rebases every
  supported downstream root-source span and line before reuse. Supported tails
  now include unchanged native HTTP request and download boundaries: request
  binding/URL spans and download URL/owner lines are checked against the exact
  old and new source before they move, while attached `with` and dependency
  metadata follows the same checked tail. Unchanged `copy`, `move`, `delete`,
  `mkdir`, and `run command` tails use the same contract: operation/source/
  destination/`to` or binding/`run`/`command`/operand spans and owner lines must
  all remain coherent before attached options are retained. Unchanged
  uncertainty records are eligible only after their binding, expression,
  source, positional-argument, and named-argument spans are validated and
  rebased. The compiler then regenerates each complete `UncertaintyInfo` from
  the rebased typed environment and requires exact equality for unspanned
  method, quantity/unit, sample-count, and propagation fields. Native test and
  expectation tails use a parser-only metadata rebuild: complete test names,
  assert operands/operators/tolerances, golden artifact/expected paths, suite
  ownership/bindings, and typed expectation plans/statuses must reproduce from
  the old source before records are rebuilt at their new positions. Unchanged
  root class and class-object tails use the same rebuild-before-reuse rule. Class
  fields, defaults, validations, methods, object literals, copy-with fields,
  evaluated validations, and each object's parallel typed/hover/type records
  must exactly reproduce the previous report; only then are complete records
  rebuilt from the new source positions and revalidated. Unchanged root domain
  tails are also reconstructed from source. Complete domain names, generic
  parameters, package/version values, across/through variables, normalized
  units/dimensions, conservation records, spans, lines, and statuses must match
  before new-position records are accepted and domain contracts are
  revalidated. Root `states`/`inputs`/`outputs` type declaration and system tails
  are likewise rebuilt from source. Complete type-block roles/names and member
  names/types/units/spans/lines must reproduce before moved records are accepted.
  Systems may contain scalar boundaries, typed or direct state/input/output
  vectors, linear operators, and physical equations. Complete variables,
  vector aliases/members/statuses, operator endpoints/shapes/canonical matrices/
  compatibility, equations, residuals, equation IR, solver plans, and unique
  expected/typed/hover/type/unit records must match the old report before the
  compiler accepts complete new-position records. Root component tails follow
  the same rebuild-before-reuse contract. Component templates, parameters,
  inputs, ports, local expressions and equations, constructor instances and
  arguments, resolved connections, and complete assembly domain/boundary/
  equation/variable/solver/residual-graph metadata must reproduce from the old
  source before the compiler accepts records rebuilt from the new positions.
  Later root pure-function tails are also reconstructed rather than shifted.
  Function names, parameter types/units, ordered locals and inferred types,
  return contracts/expressions, spans, lines, and validation statuses must
  reproduce from the old parser-owned source; the complete function-signature
  environment is then rebuilt and revalidated at the new positions. The changed
  stable-contract function path may retain later unchanged root functions under
  this rule. Changed or stale function tails and root function records with
  ambiguous source ownership use full analysis. Later root top-level `const`
  tails are also reanalyzed instead of shifted: complete `ConstInfo`, expected,
  typed, hover, type, and unit records must reproduce from the old source before
  records rebuilt at new positions are accepted. Changed or stale const tails,
  stale parallel records, and import-owned const metadata use full analysis. A
  later root schema tail is also reconstructed instead of span-shifted. The
  compiler rebuilds complete schema/column records, typed constraint and
  missing-policy execution plans, and each column's expected, typed, hover,
  type, and unit records from the old and new parser-owned source. This lets a
  changed stable-contract function or schema and a changed sampling block retain
  later unchanged root schemas; an ordered imported-schema prefix is preserved.
  Changed schema-tail text, stale plans or parallel records, ambiguous root
  ownership, and duplicate schema identities use full analysis. A later
  unchanged root Args block follows the same rebuild-before-reuse rule. The
  compiler reproduces its complete field/type/unit/default/span records and
  resolved values from the old parser-owned source, reconstructs non-secret CLI
  overrides, and resolves complete records at the new positions. This supports
  Args tails after changed stable-contract functions or schemas and changed
  sampling blocks, including same-width edits. Changed Args text, stale
  default-backed values, secret CLI values, duplicate blocks or fields, and
  non-root ownership use full analysis. A third strict path,
  `recheck_schema_block_incrementally`, reparses one root schema, its
  columns, constraints, and missing policies, rebuilds all parallel column
  metadata, and rechecks a following scalar suffix. When the schema name and
  complete column contract stay stable, changed constraint and missing-policy
  plans can instead retain unchanged CSV/config promotions and supported later
  workflow metadata after checked span/line rebasing. A fourth
  strict path reparses one native `sample lhs|random|grid` owner and its attached
  flat `with` block, reruns count/seed/distribution/unit analysis, replaces the
  sampling records, and rechecks independent scalar declarations plus direct
  primitive sample metadata aliases. The editor-facing
  `recheck_sampling_block_incrementally` entry point can also preserve an
  unchanged native workflow tail, including case-run, model, prediction, write,
  and database records, when the sampling block keeps its start line and
  parameter names, order, kinds, and units. Variable-width method/count/seed/
  bound edits and token-free blank/comment line insertion or removal rebase
  supported downstream root-source spans and line metadata after validating
  that each still selects the same unchanged text. Line movement requires a
  root-only source registry. These paths
  retain the original cache deadline. Redacted CLI values,
  runtime-dependent or invalid defaults, changed paths/import snapshots,
  schema column-contract changes before workflow tails, changed workflow-tail
  text after a function, schema, or sampling block, function contract changes
  before a workflow tail, static file imports during function, schema, or
  sampling line movement,
  changed uncertainty tails, stale uncertainty spans or derived fields,
  changed test/expectation tails or stale rebuilt records,
  changed class/object tails or stale class/object records,
  changed domain tails or stale domain records,
  changed or stale pure-function tails,
  changed or stale const tails or import-owned const records,
  changed or stale schema tails or ambiguous root-schema ownership,
  changed or stale Args tails, secret CLI values, or non-root Args ownership,
  changed or stale state-space type/system/vector/operator tails,
  changed system tails or stale system/vector/operator/parallel records,
  changed component tails or stale template/instance/connection/assembly
  records, root function tails with ambiguous source ownership, and import-owned
  class/object, domain, state-space type, system, vector, operator, or component tails,
  remaining unsupported source-ranged tail families,
  sampling parameter-contract changes, nested sampling options, changed sample
  members embedded in larger suffix expressions, invalid
  function/schema bodies, and expired entries use full analysis.
- Packaged editor-tooling binary plus an internal persistent VS Code stdio
  client for document sync, diagnostics, semantic tokens, inferred type/unit
  inlay hints for root bindings plus function and `where` locals, typed signature help
  for user functions, zero-argument class-object methods, and compiler-owned
  built-in API contracts, and editor requests.
  Exact-source editor requests share one compiler report and lazy snapshot;
  token-free comment/blank-line edits can retarget that report when every token
  and token-bearing line stays at the same absolute source location. A separate
  strict path can preserve a verified report prefix and reparse/semantically
  reanalyze only a final suffix of top-level fast, explicit, and pure scalar
  `const` declarations. Scalar-only documents may retain unchanged supported
  module or static imports. A clean report may also retain an unchanged richer
  prefix, including root scalar helpers, non-scalar file/path bindings,
  TimeSeries values, cached boundaries, `print`, and a typed root Args block,
  when every old and new suffix result is a registered scalar. Registry
  quantity Args aliases and arithmetic are accepted only after Args field,
  unit, resolved-value, redaction, and span metadata agree. Each patched
  semantic vector must own an exact independent tail, prior cache and axis
  metadata must regenerate exactly, and isolated old-suffix analysis must match
  the report. Axis metadata is rebuilt and cache records are rekeyed with the
  new source hash after the patch. Separate strict changed-block paths reparse
  one root Args block and its values, one pure scalar function, one schema with
  nested constraints/missing policies, or one native sampling owner with its
  flat `with` options, then reanalyze every following supported independent
  scalar declaration. Except for those paths and individually
  verified root import declaration lines, richer prefix constructs are not
  reparsed or reanalyzed; suffix expressions cannot
  use preserved non-scalar bindings as aliases or operands, and edits inside
  the prefix use full analysis. This richer root-edit contract may retain
  unchanged supported `eng.*` module and static file imports after exact
  source-line, span, kind, and status verification; static imports additionally
  require the complete recursive path-to-source-ID registry to reproduce
  exactly. Preserved imported semantic definitions are limited to schemas,
  constants, functions, basic and state-space systems, state-space type blocks,
  vectors and linear operators, domains, classes, top-level immutable class
  object literals/copy-with values, component templates, and system-owned
  component constructor/connection graphs with internally consistent
  registered source ownership. System headers, variables
  and parallel
  expected/typed/hover/type/unit records, equations, residual IR, and `ready`
  solver plans with sparsity metadata are verified together. State-space type
  members, typed or legacy vector layouts, operator endpoints, shapes,
  compatibility, and canonical matrices must also reproduce from semantic
  declarations exactly. Domain
  headers, type parameters, across/through variables, and conservation
  expressions are verified together. Class headers, fields and defaults,
  validation expressions, and method return/expression metadata are verified
  together. Class object construction, explicit and inherited fields,
  copy-source provenance, validation results, and parallel typed/hover/type
  records must rederive exactly. Duplicate object binding names are rejected.
  Component headers, parameters, inputs, ports, local expressions and
  equations retain imported source ownership; port resolution, sequential local
  signal contracts, constructor instance cloning and connections from root or
  imported systems, and the derived assembly graph must reproduce exactly.
  Static imports admit only constructor-shaped system bindings and
  top-level/system `connect` declarations; arbitrary system-local executable
  bindings remain outside the module boundary. Top-level class object literals
  and copy-with values are importable immutable values; arbitrary top-level fast
  bindings remain outside the module boundary. The scalar
  suffix environment contains only eligible root declarations and importable
  constants, so duplicate or same-spelled system-local values cannot leak into
  root expressions. The caller must preserve the resolved import environment, and
  LSP import changes invalidate dependent reports before reuse.
  Suffix forms may interleave and switch style,
  and expressions may use earlier scalar bindings or preserved registered,
  unit-consistent scalar calls directly, in arithmetic, or recursively inside
  scalar arguments. Compiler-owned dimensionless math calls are accepted in
  the same direct, nested, and arithmetic shapes when each argument is
  dimensionless; explicit and `const` results must match their annotations.
  A fast binding or compatible explicit declaration may also change between a
  verified scalar class-object field chain and a zero-argument method call;
  numeric results may feed later scalar declarations in that suffix. Explicit
  annotations are checked against the resolved member type. Composite member expressions,
  argument-bearing methods, unknown members, and non-scalar fields retain full
  analysis.
  Full checks recursively validate those nested calls, including calls inside
  parenthesized scalar arithmetic and built-in arguments, underline the innermost
  invalid argument or unknown function name, ignore call-like string contents,
  and suppress a duplicate unresolved outer-argument diagnostic. Dimensionless
  math helpers and numeric percentile calls retain built-in status without hiding
  arbitrary unknown names that happen to begin with `p`. Shared argument and
  option parsing also keeps commas, semicolons, parentheses, and arithmetic
  symbols inside quoted or escaped string content, including process `env` values.
  The compiler-owned dimensionless math-function catalog now also drives LSP
  built-in tokens, completion, generated editor metadata, and TextMate first-paint
  scopes. Full scalar analysis now types valid direct, nested, and arithmetic
  calls as `DimensionlessNumber [1]`, and reports exact wrong-arity,
  unresolved-argument, unitful-argument, and incompatible annotated-result
  ranges without emitting a misleading inferred binding. The bounded suffix
  recheck accepts the same valid calls, while the native runtime materializes
  their actual scalar values in `typed_payload.numeric_values[]`. User
  functions with the same name retain precedence. Component `predictor(...)`
  and call-style `predict(...)` share the solver role without changing
  command-style model prediction.
  Module `symbols` contracts are parsed into a typed compiler catalog with
  required/optional parameters, overloads, return types, and display units.
  LSP signature help and completion detail consume that catalog directly;
  generated metadata exposes the same 52 signatures, identifies scalar math
  parameters and returns as `DimensionlessNumber [1]` instead of generic
  `Number`, and completion no longer inserts literal `(...)` labels.
  VS Code extension checks now load the installed TextMate engine, including
  ASAR-based installs, and compare role-bearing first-paint scopes against
  compiler semantic snapshots for every example. Report/test/solver block words,
  line-anchored `with` options, DB `.table(...)` methods, case-policy
  constants, and `apply ... over` operands retain the same role before and
  after semantic tokens arrive. Solver connections also keep `connect ... to ...`
  in the solver palette, while every standalone `with {` retains its structural
  workflow role alongside any command-domain modifier.
  Percentile calls now have one compiler-owned `p1` through `p100` integer
  contract shared by semantic analysis, runtime materialization, uncertainty
  propagation, JIT planning, LSP, native IDE first-paint, generated editor
  metadata, and TextMate. Leading zeroes such as `p05` are valid; `p0`, `p101`,
  decimal forms, and unrelated `p`-prefixed calls are not built-ins.
  Parser-lowered command expressions retain their command provenance, so the
  internal render lowering no longer makes user-written `render(...)` look like
  a callable built-in.
  This repairs absolute spans and line numbers
  after variable-width, inserted, or removed standalone trivia and suffix
  line-ending changes. Coordinated declaration and alias renames are accepted when
  names remain unique and every reference resolves backward in source order.
  Declaration additions/removals, complete clearing, and restart from trivia-only
  text update inferred, constant, and expected records, shared semantic vectors,
  syntax counts, and the first workflow line together. Imported constants and
  function contracts keep their source ownership; constants remain available to
  root aliases and arithmetic, eligible imported constants may use scalar calls in
  arithmetic, and eligible functions remain available to all root declaration forms.
  Full semantic analysis also carries the dimension of pure scalar arithmetic
  over typed aliases into inferred types, hover text, type information, and unit
  derivations even when the expression itself has no unit literal; declaration
  names disambiguate registered temperature, power, and dimensionless quantity
  families, with an operand type retained when the result remains ambiguous.
  Token-bearing
  non-declaration lines, incomplete or duplicate renames, forward or unresolved
  references,
  dimensionally incompatible arithmetic, invalid or unsupported calls, composite
  class-object member expressions, workflow
  expressions, diagnostics,
  duplicate or internally inconsistent class objects,
  import-line edits, imports inside the affected suffix, caches, and richer
  language use full analysis.
  Source changes invalidate recursive open import dependents while preserving
  the changed document as a candidate for these narrow reuse paths. This is not
  general partial parsing or a public cross-release protocol commitment.

  Imported and root-owned component instances currently participate in one
  compilation-wide `component_graph` namespace. Duplicate instance names across
  systems are diagnosed; per-system namespaced assembly selection remains an
  internal module-semantics gap.

  Imported and root class objects likewise use one compilation-wide binding
  namespace. Duplicate names are diagnosed. Supported object literals,
  copy-with values, chained field/method access, `self.<field>` path methods,
  and simple validations materialize natively; mutation, inheritance, argument
  methods, polymorphic dispatch, and simulation lowering remain outside scope.
  Invalid field chains select the exact unknown or non-object segment and report
  the available fields or the path where traversal must stop. Incompatible
  explicit member annotations select the complete RHS and are not registered as
  executable aliases.

## Supported But Narrow Main Behavior

Some behavior on `main` is usable and tested in narrow scopes but is not part
of the stable public package contract. These entries must keep their limits
visible:

- Parenthesis-light command-style built-in verbs, owner-local `where`, and
  `with` blocks for documented built-in workflow commands.
- `eng fmt <file.eng>` source-preserving formatter for current syntax and
  official examples.
- Data-quality policies for documented examples.
- Bar and histogram plot paths used by current report/PlotSpec tests.
- Minimal `system`/`eq`, source-equation ODE, typed-block state-space, and
  constrained component residual examples when documented as narrow scopes.
- Static system IR distinguishes an `unsolved` numeric boundary from a
  `ready` `source_order_residual_plan` whose runner is
  `not_executed`; native runtime results replace those plan fields with the
  actual status, method, and execution reason.
- Class/domain object authoring for typed fields/defaults, immutable native
  object values, simple validation execution, direct `self.<field>` methods,
  copy-with, field access, object-store/result/review serialization, IDE value
  inspection, and LSP metadata. `use eng.building` is backed by bundled
  `Construction`, `Zone`, `WeatherData`, and `Building` source declarations;
  it is no longer a planned-only namespace.

Detailed solver, state-space, component, JIT, uncertainty, ML, and LSP tracks
are tracked in [main_internal_status.md](main_internal_status.md) and
[tracks.md](tracks.md).

## Checklist Track Scope Snapshot

The uncertainty, reviewability, and composite workflow checklist work should
move implementation tracks toward evidence-backed support without widening the
public package claim prematurely. The current test and CI mapping for these
tracks is recorded in [test_ci_gates.md](test_ci_gates.md) so fixture evidence
is not mistaken for public module support.

- Uncertainty / distribution numeric
  - Public package: `Internal`
  - Main status: `Internal`
  - Current handling: scalar runtime numeric payloads distinguish
    Certain/uncertain representations and carry native values for deterministic
    literal/alias/pure-arithmetic chains; named deterministic values participate
    in unit-normalized measured/interval/distribution arithmetic propagation;
    validated `with { uncertainty = ... }` policy metadata, review summary
    and propagation sections, direct-compare diagnostics, explicit
    statistic/probability validation type-checking, runtime pass/fail
    materialization for explicit statistic/probability/between validations,
    pointwise TimeSeries `sensor_std` review metadata, explicitly non-executed
    `timeseries_uncertainty_plans` in review schema v2, runtime
    mean/integration `sensor_std` calculation artifacts, confidence-band
    PlotSpec rendering, and a native IDE Uncertainty panel that separately
    presents scalar runtime results, TimeSeries runtime results, static plans,
    declarations, policies, and propagation review rows are reviewable.
  - Keep internal until full probabilistic TimeSeries uncertainty
    propagation, runtime-dependent/user-function expression support, and
    broader uncertainty-specific validation/result navigation align.
- Reviewability / Review IR
  - Public package: `Stable` artifact family, `Internal` ReviewDocument
  - Main status: `Supported` artifacts, `Internal` normalized IR slice
  - Current handling: keep current `review.json`/`report.html` public;
    `review.json.review_document`, `eng review`, and IDE Review inspector
    cover the first risk/fallback/external-boundary slice. Saved runs add
    nested runtime results for core inputs, schemas, scalar values,
    materialized tables, TimeSeries, explicit coverage checks, source-derived
    time axes, calculations, table transforms, outputs, validations,
    generated-file side effects, native SQLite write side effects, and native
    model/model-card/metric/prediction bindings, then refresh changed section
    hashes while preserving unchanged static hashes. Model rows include
    computed coefficients, metrics, train/test counts, and model/training
    hashes; prediction rows include input/model identity, output schema, case
    IDs, row count, and prediction hash.
    Runtime-generated `report.html` validates that final document and uses
    it for the review fingerprint, core runtime result/evidence table,
    TimeSeries/coverage/side-effect/model/prediction counts, sample summaries,
    file, DB, model, and prediction evidence, and full validation expressions.
  - One compiler-owned item-level semantic diff payload is available through
    `eng review --against`, `eng review diff`, and the native IDE Review panel.
    Specialized solver, assembly, and non-write DB runtime rows remain
    follow-up projection work.
- Composite workflow foundations
  - Public package: `Supported` side-effect primitives
  - Main status: `Supported` path/io/process/test/profile, promoted table
    diagnostics, native HTTP(S) network/cache boundaries with pinned
    offline-response and live/cache-replay paths, native JSON API payload
    contract promotion in the weather workflow, native sample-table artifacts,
    native template-rendered case input artifacts, optional JSON/TOML config
    field policy, native SQLite append/upsert/replace write records in
    `typed_payload.db_manifests[]`, typed SQLite table readback in
    `typed_payload.structured_reads[]`, output-manifest
    `artifact_registry` summaries, model specs/cards in
    `typed_payload.model_specs[]` and `typed_payload.model_cards[]`,
    native predict-table records and prediction manifests in `typed_payload.prediction_manifests[]`, model
    diagnostics in `typed_payload.model_diagnostics[]`, and native workflow
    artifact evidence for weather/case/model/prediction/DB manifest contracts.
    Native case execution includes calculation-hash/result-SHA output resume
    and verified local result-cache replay/repair. Planned work includes
    process/model cache replay, cross-artifact invalidation, shared or remote
    case caches, automatic external-adapter dispatch,
    broad DB query/engine support, and broader model train syntax.
  - Current native DB evidence includes schema diagnostics, transaction status,
    table names, modes, keys, row counts, source hashes, and report-visible
    DB table summaries. Current native model evidence includes preferred
    `train regression`, warning-producing compatibility aliases
    `regression_table(...)`/`train_regression(...)`, `model_card`,
    `evaluate`, `predict ... using ...`, ModelSpec/FeatureSpec/TargetSpec summaries,
    effective `seeded_shuffle`/`ordered` train/test strategy and split seed,
    executable requested-split evaluation, bounded native multilayer MLP
    training/inference, separate training/evaluation row hashes,
    prediction schema/output metadata, held-out-RMSE error estimate
    column/method/value/unit, and hashes over the actual selected training,
    evaluation, and model state.
  - Keep domain adapters layered above generic module contracts and avoid
    treating domain-specific adapters as core language identity.

## Planned Tracks

- Table aggregation/grouping/window transforms, table fill transforms, and arbitrary TimeSeries expression execution.
- Flag-only boolean Args syntax.
- Multi-return functions, package/module imports, and full formatter policy.
- Native composite workflow modules beyond the current pinned/live
  network/cache boundary,
  sampling, table-regression, prediction, template, and SQLite write/readback
  support: process/model cache replay, cross-artifact invalidation, shared or
  remote case caches, automatic external-adapter
  dispatch, broad database query/engine support, and broader public model
  train/predict workflows.
- Broad nonlinear/DAE/adaptive/component solving beyond the documented narrow
  paths.
- Production multi-domain component simulation and pressure-drop packages.
- Stable public cross-release editor protocol compatibility commitment.
- Native JIT/AOT code generation and measured speedups.
- Broader network/download auth policy, broad filesystem mutation, and full
  process sandboxing.

## Current Crate Architecture

| Crate | Role |
|---|---|
| `eng_cli` | CLI commands, package/release smoke paths, user-facing execution |
| `eng_compiler` | Lexer, parser, AST, semantic checks, units, quantities, bytecode metadata |
| `eng_jit` | Internal hot-kernel detection, executable interpreter kernel IR, and numeric lowering plans |
| `eng_runtime` | Runtime execution, VM, CSV/data policies, `.engres` output |
| `eng_report` | PlotSpec/SVG/report/review rendering and artifact schemas |
| `eng_ide` | Portable native IDE and package smoke UI checks |
| `eng_lsp` | Internal persistent editor service, compatibility CLI endpoints, smoke checks, and metadata JSON |

Future crate splitting should be documented as planned work, not assumed as the
current architecture.
