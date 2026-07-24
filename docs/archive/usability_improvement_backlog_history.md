# Usability Improvement Backlog

This backlog tracks cleanup after the native workflow module pass. It is scoped
to user-facing API clarity, editor usability, VS Code linting/highlighting, and
documentation consolidation.

## Batch 1: VS Code Highlighting And Wording

Status: implemented in the first cleanup batch.

- Expand TextMate grammar beyond the old keyword/type/numeric split.
- Highlight workflow verbs, schema/type names, units, built-in functions,
  with-block option keys, constants, operators, and string interpolation.
- Add completion entries for public path/config/data types in addition to
  quantity kinds and units.
- Clarify the `englang.diagnosticsBackend` setting wording.
- Add `ide-check` contract coverage for important grammar tokens so keyword
  highlighting does not silently regress.

## Batch 2: Completion Vocabulary Parity

Status: implemented in the third cleanup batch.

- Align LSP snapshot completion with the public workflow vocabulary used by the
  VS Code grammar and fallback completion provider.
- Add LSP and native IDE completion entries for public path/config/data/model/DB
  types, workflow option keys, and common TimeSeries/domain built-ins.
- Extend LSP tests so key workflow tokens such as `render`, `open`,
  `expected_outputs`, `cache_key`, `predict`, and public file/path types stay in
  the completion surface.

## Batch 3: Unsaved Buffer Diagnostics

Status: implemented in the sixth cleanup batch.

- Add `eng-lsp --snapshot-stdin <file.eng>` so editor tooling can lint the
  current buffer text without forcing a save.
- Add debounced VS Code on-change diagnostics for dirty `.eng` buffers through
  the LSP snapshot path.
- Add an `englang.lintOnChange` setting so users can disable live buffer
  diagnostics independently from open/save diagnostics.
- Extend `ide-check` extension contract coverage and LSP integration tests for
  the stdin snapshot path.

## Batch 4: Language Policy Doc Consolidation

Status: implemented in the seventh cleanup batch.

- Replace the stale, duplicated `language_v8.md` body with a short compatibility
  pointer to the current focused policy pages.
- Move language-reference navigation toward `syntax.md`,
  `fast_assignment.md`, and `dimensionless.md` as the detailed sources.
- Remove the historical policy pointer from the parser LLM load map so agents
  load the actual current policy pages first.

## Batch 5: VS Code Migration Quick Fixes

Status: implemented in the eighth cleanup batch.

- Add a VS Code quick fix provider for common syntax migration diagnostics.
- Offer direct edits for `E-SYNTAX-DECL-001` by replacing `:=` with `=`.
- Offer direct edits for `E-STRUCT-ARGS-001` by replacing `struct Args` with
  `args`.
- Extend `ide-check` extension contract coverage so the quick fix provider does
  not silently disappear.

## Batch 6: Workflow Docs De-Duplication

Status: implemented after the native workflow module pass.

- Removed duplicate `*_native.md` workflow pages after the native workflow
  examples became the default documented examples.
- Merged the expected review-surface lists into the primary workflow pages.
- Simplified `docs/workflows/index.md` so each executable workflow appears once.

## Batch 7: Workflow 01 Native Table Transform

Status: implemented after row-field runtime support.

- Replaced the workflow 01 `select_first_row(...)` station lookup with
  `filter` + `require_one`.
- Added runtime evaluation for `require_one` row fields such as
  `station.station_id`.
- Added LSP completion for `require_one` row fields based on the source schema.

## Batch 8: VS Code Setting Wording

Status: implemented after the execution-profile switch.

- Added user-facing enum descriptions for `englang.diagnosticsBackend` so users
  see stable CLI diagnostics vs editor-service snapshot diagnostics instead of
  only internal setting values.
- Added user-facing enum descriptions for `englang.executionProfile` covering
  `normal`, `safe`, and `repro`.
- Updated the VS Code extension README to lead with stable diagnostics and
  editor-service diagnostics before naming the underlying commands.
- Extended `ide-check` contract coverage so setting enum descriptions do not
  disappear silently.

## Batch 9: Workflow Module Status Wording

Status: implemented after module status review.

- Renamed native workflow registry entries from the old preview/seed wording
  to the user-facing `Native workflow support` label.
- Kept the machine-readable status keys stable while updating completion
  details, ReviewDocument status labels, native IDE fallback labels, and the
  generated workflow module docs table.
- Updated status details to refer to executable workflow examples instead of
  implementation fixtures.

## Batch 10: Public Reference Seed Wording

Status: implemented after reference-doc wording audit.

- Replaced implementation-stage uses of `seed` in public reference docs with
  support-scope wording such as native runtime plan, package import metadata,
  table transforms, and native workflow support.
- Left deterministic sampling/reproducibility `seed` wording intact where it is
  part of the user-facing language.

## Batch 11: VS Code Example Runner

Status: implemented after VS Code command review.

- Added `EngLang: Run Example...` to list `examples/official/**/main.eng` and
  `examples/workflows/**/main.eng` from the current workspace.
- Reused the same profile-aware `eng.exe run <file.eng> --profile ... --save-artifacts`
  path as `EngLang: Run Current File`.
- Extended `ide-check` contract coverage so the command and official/workflow
  example discovery stay wired.

## Batch 12: Native IDE Run History And Artifact Links

Status: implemented after native IDE usability review.

- Added a workspace-persistent native IDE run history list with timestamp,
  profile, source file, status, and artifact root.
- Added direct native IDE path opening for workspace-relative files/folders,
  including unsaved in-memory run artifacts by saving the latest artifact set
  before opening the requested path.
- Made artifact, outline, structured read, config promotion, case, model, DB,
  cache, and process-output path rows clickable from the relevant inspectors.
- Extended `ide-check` contract coverage for native IDE UI script/style files
  so the run history and path-link helpers do not disappear silently.

## Batch 13: VS Code Workflow Phrase Highlighting

Status: implemented after VS Code highlighting review.

- Added phrase-aware TextMate scopes for `materialize cases`,
  `apply <step> over`, `collect results`, and `check coverage` so workflow
  nouns and step names are not left as plain identifiers.
- Expanded external-boundary highlighting for HTTP verbs such as `post`,
  `put`, `patch`, `head`, `request`, and `fetch`.
- Added public workflow artifact/status vocabulary such as `OutputManifest`,
  `CacheManifest`, `metadata_ready`, cache hit/miss states, and DB/path option
  keys to the grammar.
- Extended grammar fixtures, expected token checks, and `ide-check` contract
  coverage for the new highlighting surface.

## Batch 14: Native IDE Workflow Node Drawer

Status: implemented after workflow inspector review.

- Added click selection to native IDE workflow DAG cards.
- Added a node detail drawer with rerun decision, prior hash, risk category,
  source-line link, outputs, and incoming/outgoing edges.
- Kept raw node JSON behind a closed advanced toggle so the primary workflow
  view stays summary-first.
- Extended `ide-check` contract coverage for the workflow node drawer UI.

## Batch 15: Public Seed Wording Follow-Up

Status: implemented after public wording audit.

- Replaced public README/user-guide implementation-seed wording with
  implementation-track wording where it describes support boundaries.
- Renamed packaged stdlib module header statuses such as `supported-seed` and
  `supported-native-sqlite-write-seed` to artifact/record-oriented labels.
- Reworded table transform and review module comments to describe supported
  records and external boundary summaries instead of implementation seeds or
  opaque boundaries.
- Left deterministic sampling `seed` vocabulary intact where it is part of the
  user-facing reproducibility API.

## Batch 16: VS Code Script Migration Quick Fix

Status: implemented after VS Code linter review.

- Added a VS Code quick fix for `E-SCRIPT-001` that removes a safe
  `script ... {` wrapper and its matching standalone closing brace, promoting
  the body to the top-level workflow.
- Kept the action conservative: it is offered only when the wrapper line and
  matching closing brace are unambiguous.
- Updated the extension README and `ide-check` contract coverage so the quick
  fix does not disappear silently.

## Batch 17: Native IDE Artifact-Aware Empty States

Status: implemented after native IDE inspector review.

- Added panel-level empty states for Workflow, Quality, Kernel, Effects,
  Network/Cache, DB, Model, and Case panels.
- Each empty state names the missing artifact/payload and the kind of file or
  command that produces it, instead of showing only empty tables.
- Extended native IDE UI contract coverage in `ide-check` for the shared empty
  state helper.

## Batch 18: Native IDE Source Breadcrumbs

Status: implemented after native IDE inspector review.

- Added source-line breadcrumb rows to Network/Cache, DB, Model, and Case
  panels.
- Breadcrumbs collect unique source spans from the panel payload and reuse the
  existing source-line jump behavior.
- Extended native IDE UI contract coverage in `ide-check` for the breadcrumb
  helper and styling.

## Batch 19: Native IDE Raw JSON Toggles

Status: implemented after raw inspector review.

- Added closed advanced raw JSON toggles to Review, Quality, Kernel, Effects,
  Network/Cache, DB, Model, and Case inspectors.
- Replaced inline object JSON strings in summary cells with compact object
  summaries so the first-run view stays table/summary-first.
- Extended native IDE UI contract coverage in `ide-check` for the shared raw
  JSON toggle and compact object summary helpers.

## Batch 20: VS Code Semantic Token Manifest

Status: implemented after semantic highlighting review.

- Declared EngLang-specific VS Code semantic token modifiers for units,
  quantities, axes, time series, uncertainty, workflow boundaries, inputs,
  state, reports, validations, and review risks.
- Added TextMate fallback scope mappings so themes that do not define EngLang
  semantic rules still receive stable color hints.
- Enabled VS Code semantic highlighting by default for `[englang]` files.
- Extended `ide-check` contract coverage for semantic token modifiers, fallback
  scopes, and language default settings.

## Batch 21: LSP Review Risk Semantic Tokens

Status: implemented after compiler-backed semantic token review.

- Connected review risk classification metadata to LSP semantic tokens.
- Added `riskHigh` and `riskMedium` modifiers for diagnostics, schema missing
  policies, explicit process boundaries, file operations, environment
  dependencies, uncertainty declarations, systems, and component assemblies.
- Changed duplicate semantic-token handling to merge modifiers instead of
  dropping later role information for the same token span.
- Added LSP snapshot test coverage for high-risk process tokens and medium-risk
  data-quality, uncertainty, and solver-boundary tokens.

## Batch 22: Native Workflow Zero-Process Wording

Status: implemented after workflow docs review.

- Updated composite workflow docs to describe workflow 1, 2, and 3 as native
  module examples with zero Python or `run command` process execution.
- Replaced stale external-process wording with explicit network, cache, file,
  DB, and artifact boundary records.
- Documented that `dev.bat workflows-test` rejects Python calls, `run command`,
  and nonzero `process_results.json` counts for the three workflow examples.

## Batch 23: Workflow Module Pattern Wording

Status: implemented after workflow module docs review.

- Replaced stale workflow 02 pattern text that described opaque input patching
  and external process runs as the generic core path.
- Described the current executable pattern as native sample, case, template,
  model-card, prediction, DB, and artifact contracts.
- Clarified that external simulators and legacy tools are optional adapters
  above the native contracts, not hidden steps in the workflow examples.

## Batch 24: VS Code Snippet Wording

Status: implemented after snippet wording review.

- Replaced the `system thermal` snippet description's internal
  `preview shape` wording with a direct first-order thermal system model
  description.
- Updated the locally installed VS Code extension snippet file so completions
  use the same wording after reload.

## Batch 25: VS Code Ambiguous Quantity Quick Fix

Status: implemented after VS Code linter review.

- Added quick fixes for `W-QTY-AMBIG-001` diagnostics.
- Each candidate quantity kind gets its own action, so the editor does not pick
  a physical meaning for the user.
- The quick fix rewrites `name = ...` to `name: QuantityKind [unit] = ...`
  only when the warning line has the expected simple binding shape.
- Extended `ide-check` contract coverage for the quantity quick-fix provider.

## Batch 26: Native IDE Problems Filtering

Status: implemented after native IDE Problems panel review.

- Added a Problems text filter that searches severity, code, message, help, and
  line labels alongside the existing severity and diagnostic-code filters.
- Made problem rows clickable source-line jump targets while keeping explicit
  `L<n>` source buttons.
- Extended `ide-check` contract coverage for problem query state, row source
  jump hooks, and Problems panel styles.

## Batch 27: VS Code Workflow Role Semantic Tokens

Status: implemented after VS Code highlighting review.

- Added `model`, `db`, `cache`, and `workflowStep` semantic-token modifiers to
  the LSP and VS Code extension legends.
- Marked model training/evaluation/prediction bindings, cache-backed owner
  bindings and cache options, SQLite bindings and DB writes, and case workflow
  step keywords/options from compiler-backed semantic metadata.
- Added TextMate fallback scope mappings and `ide-check` contract coverage for
  the new role modifiers.
- Added LSP snapshot coverage for model cache records, DB write boundaries, and
  workflow step tokens.

## Batch 28: Native Workflow Support Wording

Status: implemented after API wording review.

- Replaced module status details that framed native workflow support around
  examples with direct wording for implemented runtime paths, listed workflow
  commands/artifacts, and diagnostics for unsupported combinations.
- Updated native IDE fallback wording so the Modules inspector matches compiler
  registry status details.
- Changed workflow module docs to call the current examples executable native
  workflow programs, not fixtures.

## Batch 29: Workflow 02 Native Case Row Rendering

Status: implemented after native workflow completeness review.

- Changed workflow 02 case input rendering to select rows from the generated
  `training_results` sample table through native `filter` and `require_one`
  transforms before rendering templates.
- Renamed the case input template away from placeholder wording and updated its
  text to describe native typed case rendering.
- Removed unused static sample CSV files that were no longer part of the
  workflow execution path.
- Updated workflow module and expected-summary docs to describe selected sample
  rows and workflow programs instead of fixtures.

## Batch 30: Native IDE Module Filtering

Status: implemented after native IDE module inspector review.

- Added Native/Planned/Internal segmented filters and text search to the
  Modules inspector.
- Included module names, status text, purpose, symbols, artifacts, diagnostics,
  examples, and tests in the module search text.
- Counted native workflow registry entries as native in the native IDE
  category view while keeping the machine-readable status keys unchanged.
- Extended `ide-check` contract coverage for module filter state, handlers, and
  styles.

## Batch 31: Public User Docs Fixture Wording

Status: implemented after docs cleanup review.

- Reworded user-facing uncertainty and composite workflow docs to describe
  scoped workflow examples and deterministic offline inputs instead of generic
  fixtures.
- Reworded the user guide so advanced/internal examples are clearly
  inspection-only or repository regression examples, not supported tutorials.
- Kept network fixture terminology where it describes an actual offline API
  boundary contract.

## Batch 32: Built-In Helper Semantic Highlighting

Status: implemented after VS Code highlighting review.

- Made `eng-lsp` emit semantic `function` tokens for native workflow helper
  names that TextMate already recognized, including `require_one`,
  `regression_table`, `evaluate`, `model_card`, and `predict`.
- Added role modifiers for built-in helper families, including model,
  uncertainty, validation, and workflow-step helpers.
- Added semantic namespace tokens and TextMate fallback scope coverage for
  module/package names such as `eng.std.domains.thermal`.
- Extended LSP unit tests, VS Code grammar fixtures, generated TextMate grammar,
  README wording, and `ide-check` contract coverage.

## Batch 33: Saved Artifact Command Examples

Status: implemented after public command example review.

- Updated the root README current-command sequence so the CSV plot run matches
  the immediately following `build\result\result.engres` view command.
- Updated the official CSV plot example run commands to include
  `--save-artifacts` because the example description highlights saved
  PlotSpec, SVG, report, review, and result artifacts.
- Left developer/reference examples unchanged where they intentionally contrast
  in-memory runs with saved artifact runs.

## Batch 34: Missing Unit Quick Fix

Status: implemented after VS Code linter quick-fix review.

- Added a VS Code quick fix for `E-DIM-ADD-*` diagnostics that can safely insert
  a missing unit suffix onto a bare numeric literal.
- The fix uses explicit compiler help such as `kW` or `K` when present, then
  falls back to a unit already visible on the diagnostic line.
- Kept the edit narrow: it only inserts a suffix after numeric literals on the
  diagnostic line, and it does not infer a unit when no stable hint exists.
- Updated extension README wording and `ide-check` contract coverage.

## Batch 35: Schema Annotation Quick Fix

Status: implemented after public annotation diagnostic review.

- Made `E-PUBLIC-ANNOTATION-001` compiler help use the actual schema column
  name, unit, and inferred quantity kind when the unit registry can resolve it.
- Added a VS Code quick fix that converts a schema-local `name = value unit`
  line into `name: QuantityKind [unit]`.
- Kept the edit guarded by the compiler help and the source-line left-hand name
  so the extension does not duplicate quantity inference logic.
- Extended compiler tests, extension README wording, and `ide-check` contract
  coverage.

## Batch 36: Workflow Helper Completion Details

Status: implemented after LSP completion vocabulary review.

- Expanded workflow helper completion details so table, sampling, case, model,
  uncertainty, and timeseries helpers expose concrete module-oriented wording.
- Changed completion ordering so workflow helpers such as `require_one`,
  `regression_table`, and `predict` keep `function` completion kind instead of
  being deduplicated as generic keywords.
- Added LSP snapshot assertions for helper kind/detail parity across table,
  sampling, model, and timeseries helpers.

## Batch 37: Workflow 01 Network Value Resolution

Status: implemented after native workflow source review.

- Changed workflow 01 to call `http get args.api_url` instead of hardcoding the
  endpoint beside an unused URL arg.
- Routed the weather API cache key through stable `args.region` and `args.year`
  parts instead of fixed demo literals.
- Added runtime network-boundary query resolution so non-redacted query values
  can use native runtime selections such as `selected_station_id -> STN001`.
- Extended compiler and runtime workflow tests to pin args-driven URL/cache
  behavior and resolved station query artifacts.

## Batch 38: VS Code Doc Comment Continuation

Status: implemented after editor language-configuration review.

- Added a VS Code `onEnterRules` language configuration entry so `///`
  documentation comments continue automatically on Enter.
- Kept `#` as the normal line-comment toggle while treating `///` as a doc
  comment editing affordance instead of the default toggle style.
- Extended `ide-check` extension contract coverage so doc-comment continuation
  cannot silently disappear from the packaged extension.

## Batch 39: File Mutation Quick Fixes

Status: implemented after VS Code linter quick-fix review.

- Added VS Code quick fixes for `E-FS-CONFIRM-001` and `E-FS-DELETE-001`.
- The fixes add `with { confirm = true }` for unconfirmed `move`/`delete`
  statements and add `recursive = true` plus `confirm = true` for directory
  deletes when needed.
- The edit reuses an attached multiline `with` block when one exists, avoiding
  duplicate options and keeping filesystem mutation policy visible in source.
- Extended extension README wording and `ide-check` quick-fix contract coverage.

## Batch 40: With-Block Option Completion

Status: implemented after LSP completion context review.

- Added position-aware LSP completion for `with { ... }` blocks.
- Completion now uses the owner statement to prefer relevant options for
  network requests, downloads, process boundaries, file mutations, template
  renders, case materialization, coverage checks, sampling, and model helpers.
- Existing options in the same multiline `with` block are skipped so users do
  not get duplicate `confirm`, `cache_key`, or similar suggestions.
- Expanded option completion vocabulary for supported public keys such as
  `confirm`, `recursive`, `cache_dir`, `expected_step`, `response_body_limit`,
  `start`, `end`, and `year`.

## Batch 41: LSP Diagnostic Source Ranges

Status: implemented after VS Code underline review.

- LSP diagnostics now carry source-aware `start_character` and `end_character`
  values instead of always underlining the first character of the line.
- Dimensionless arithmetic diagnostics highlight the offending `+`/`-`
  operator, schema fast-assignment diagnostics highlight `=`, and filesystem
  mutation diagnostics target `move`/`delete`.
- Generic diagnostics fall back through backticked message/help text, the first
  identifier, and then the first visible token so VS Code ranges stay useful
  even before compiler diagnostics have first-class spans.
- Added JSON-level regression coverage for arithmetic and schema diagnostic
  ranges.

## Batch 42: TextMate Workflow Phrase Coverage

Status: implemented after syntax-highlighting consistency review.

- Added phrase-aware TextMate scopes for `http get`/`http post` style request
  boundaries so network request verbs remain grouped before semantic tokens
  arrive.
- Added a report option phrase scope for `unit y = ...`, which previously did
  not get the same option-key treatment as normal `with { unit = ... }` keys.
- Pinned `return`, `to`, HTTP request phrases, and report unit-axis syntax in
  grammar smoke expectations.

## Batch 43: Schema Modifier Highlighting

Status: implemented after schema fixture highlighting review.

- Added a TextMate scope for the schema `index` modifier so time/index columns
  do not appear as plain identifiers before semantic highlighting arrives.
- Added bracketed DateTime format marker highlighting for `[iso8601]`,
  `[unix]`, `[epoch]`, and `[utc]`.
- Pinned schema modifier and format marker coverage in grammar smoke fixtures.

## Batch 44: Semantic Legend Contract

Status: implemented after VS Code/LSP metadata drift review.

- Extended `ide-check` so the VS Code extension's `SEMANTIC_TOKEN_TYPES` and
  `SEMANTIC_TOKEN_MODIFIERS` must match the `eng_lsp` legend exactly.
- Added a manifest check that every nonstandard LSP semantic-token modifier is
  declared in `package.json`, keeping VS Code theme fallback metadata aligned
  with compiler-backed semantic tokens.
- This keeps future highlighting additions from landing in LSP only or VS Code
  only without failing the editor contract gate.

## Batch 45: LSP Snapshot Reference Refresh

Status: implemented after editor-token documentation review.

- Updated the LSP snapshot reference so its top-level shape includes semantic
  tokens, document symbols, and folding ranges.
- Replaced stale coarse diagnostic range wording with the current source-aware
  UTF-16 range behavior.
- Added a semantic token section documenting the legend, token coordinates,
  EngLang-specific modifiers, and the `ide-check` parity gate with the VS Code
  extension.

## Batch 46: VS Code Current-File Definition Provider

Status: implemented after editor navigation review.

- Added a VS Code definition provider backed by the unsaved-buffer
  `eng-lsp --snapshot-stdin` document symbols.
- Definition lookup now resolves current-file top-level and nested document
  symbols such as schema fields, class fields, component ports, and object
  members when the snapshot exposes them.
- Updated extension docs and `ide-check` contract coverage so the provider does
  not silently disappear.

## Batch 47: LSP Definition Source Ranges

Status: implemented after LSP navigation range review.

- `textDocument/definition` now returns the actual UTF-16 source range of the
  definition label instead of the previous `0..1` placeholder range.
- Shared hover/definition symbol matching now prefers exact names and then
  falls back to the final dotted segment, reducing inconsistent behavior for
  dotted references.
- The stdio LSP regression test now pins both variable and function definition
  ranges so editor navigation cannot silently lose source precision.

## Batch 48: Cross-File Import Definitions

Status: implemented after imported function navigation review.

- `textDocument/definition` now falls back from the current document to static
  file imports such as `use "thermal.eng"` when the selected symbol is defined
  in an imported file.
- Definition lookup uses parsed AST definition nodes before computing source
  ranges, avoiding accidental jumps to same-line usages that only contain the
  same label.
- The stdio LSP regression test now pins `main.eng` `heat_loss(...)` navigation
  to the actual `thermal.eng` `fn heat_loss` source range.

## Batch 49: TextMate Keyword Consistency

Status: implemented after compiler keyword/TextMate coverage review.

- Added TextMate coverage for `predict model using`, `output` declarations,
  `on` blocks, `import`, and deprecated `script`/`struct` keywords.
- Extended grammar fixtures and smoke expectations from 94 to 101 token checks
  so these keyword groups cannot silently drop back to plain identifier colors.
- Regenerated the VS Code TextMate grammar and synced the grammar files into
  the installed local extension folder.

## Batch 50: Workflow API Payload Contract

Status: implemented after workflow 01 native-contract review.

- Added `WeatherApiRecord` and `WeatherApiPayload` schemas to workflow 01 so
  the API response JSON is validated through native
  `promote json api_response.body as WeatherApiPayload`.
- Verified the saved run records `api_contract` as a validated config
  promotion and still has `process_results.json.process_count = 0`.
- Follow-up completed in Batch 51: direct JSON-record-to-table materialization
  now replaces the old CSV weather-table fixture in workflow 01.

## Batch 51: Workflow JSON Records Table Promotion

Status: implemented after workflow 01 native-table review.

- Added native `promote json records <payload>.<array> as <Schema>` analysis
  for `read json` payload bindings, including row count, source hash, headers,
  `source_format = json_records`, and review metadata.
- Runtime materialization now turns JSON record arrays into typed
  `RuntimeTable` values in schema column order, then reuses existing table
  diagnostics, DateTime coverage, missing policies, constraints, and
  provenance paths.
- Updated workflow 01 to remove the `weather_hourly` CSV arg and promote
  `api_contract.records` as `WeatherApiRecord`; the workflow contract test
  now asserts `source:json_records:weather` and absence of
  `sample_weather_hourly.csv` in the result.

## Batch 52: JSON Records Promotion Highlighting

Status: implemented after syntax-highlighting TODO review.

- Added a TextMate workflow phrase for `promote json records` so the new native
  JSON-record table syntax is highlighted as a coherent workflow construct
  instead of leaving `records` as an uncolored identifier.
- Added `records` to the workflow keyword group and pinned
  `payload.records` property-path coverage in the grammar fixture.
- Regenerated the VS Code grammar, synced the local installed extension
  grammar, and verified `vscode-grammar-test`, `lsp-check`, and `ide-check`.

## Batch 53: JSON Records LSP Metadata Alignment

Status: implemented after grammar/LSP consistency review.

- Added `records` and `promote json records` to the LSP completion surface so
  the new native table promotion is discoverable from VS Code and snapshot
  completions.
- Marked `promote json records` semantic tokens with the `workflowStep`
  modifier and changed document-symbol detail from CSV wording to
  `json_records as <Schema>` for JSON-record table promotions.
- Added an LSP snapshot regression that pins completion, semantic token, and
  document-symbol behavior for the JSON records promotion syntax.

## Batch 54: LSP Editor Metadata Export

Status: implemented after VS Code/LSP drift review.

- Added `eng-lsp --editor-metadata`, a machine-readable editor contract export
  for the LSP semantic-token legend and completion seed.
- The export now includes string completion kinds, LSP numeric kinds, details,
  and a seed count so extension checks can catch missing workflow phrases such
  as `promote json records` before users see inconsistent highlighting or
  completion behavior.
- Extended LSP stdio coverage, `lsp-check`, and VS Code extension docs to
  verify the metadata export and keep it connected to editor maintenance.

## Batch 55: TextMate/LSP Option Coverage Guard

Status: implemented after keyword-highlighting drift review.

- Added missing TextMate highlighting for LSP workflow option completions
  `cache_dir` and `response_body_limit`.
- Extended the VS Code grammar fixture and expected token smoke from 104 to
  106 checks so both options are highlighted as with-block properties.
- Strengthened `vscode-grammar-test` to compare the TextMate grammar source
  against LSP keyword, workflow builtin, workflow option, and public type
  completion seed constants, catching future editor-color drift earlier.

## Batch 56: Native HTTP Response JSON Promotion

Status: implemented after workflow 1 native-dataflow review.

- Workflow 01 now promotes its typed API payload directly from
  `api_response.body` instead of routing through a separate raw `read json`
  binding after the network boundary.
- Compiler schema analysis now treats fixture-backed `http get` response
  bodies as structured JSON sources for direct `promote json <response>.body`
  bindings and for downstream `promote json records <contract>.records`, so
  config promotion and JSON-record table promotion follow the native
  network/cache boundary.
- Added compiler and workflow contract coverage so `source_value` stays
  `api_response.body`, config metadata records `source_literal = api_response.body`,
  and workflows 1-3 still run with `process_count = 0`.

## Batch 57: Generated VS Code Editor Metadata

Status: implemented after extension source-of-truth review.

- Added a VS Code editor metadata generator that writes package-local
  `generated/editor` JSON from `eng-lsp --editor-metadata`.
- The VS Code extension now loads its semantic-token legend from generated
  metadata instead of hardcoded JavaScript arrays.
- `ide-check` verifies the generated metadata is in sync with LSP constants
  and that the extension does not reintroduce hardcoded semantic legend arrays.

## Batch 58: Generated VS Code Completion Fallback

Status: implemented after extension completion source-of-truth review.

- The VS Code completion provider now uses live `eng-lsp --completion-stdin`
  results first and falls back to the generated editor metadata completion seed
  when no live/review-cache completion payload is available.
- The fallback uses generated LSP completion kind IDs instead of a JavaScript
  keyword/type/unit table, keeping extension vocabulary tied to LSP metadata.
- `ide-check` now verifies the generated completion seed mirror, required
  workflow/data completion labels, `lsp_kind` presence, and extension fallback
  wiring.

## Batch 59: TextMate Unit And Quantity Drift Guard

Status: implemented after unit highlighting consistency review.

- Added TextMate fallback coverage for compiler-known ASCII unit aliases
  `W/m^2` and `people/m2`, so unit highlighting stays consistent when semantic
  tokens are unavailable or disabled.
- Extended the grammar smoke guard to compare TextMate fallback labels against
  compiler `UNIT_INFOS` and `QUANTITY_COMPLETIONS`, catching unit and quantity
  drift before release.
- Added grammar fixture expectations for full quantity literals and standalone
  unit tokens using those aliases.

## Batch 60: VS Code User-Facing Wording Cleanup

Status: implemented after settings and command wording review.

- Reworded VS Code setting descriptions around diagnostics, live linting,
  semantic highlighting, and execution profiles so users see file/live-check
  behavior instead of editor-service implementation details.
- Renamed last-run artifact command titles to include "Last Run", reducing
  ambiguity between current-file review output and saved run artifacts.
- Renamed the semantic-token debug command title to "Inspect Highlight Tokens"
  and extended `ide-check` to guard these wording choices.

## Batch 61: Workflow Module Seed Wording Cleanup

Status: implemented after native workflow contract recheck.

- Verified `dev.bat workflows-test` still proves workflows 01, 02, and 03 run
  without Python or external process execution and keep `process_count = 0`.
- Renamed compiler tests and module-registry entries that described implemented
  DB writes and expectation-suite records as seeds.
- Reworded stdlib boundary notes and workflow 03 documentation so user-facing
  docs describe records, contracts, and narrow evidence instead of
  implementation seeds or generic fixtures.

## Batch 62: VS Code Review Risk Decorations

Status: implemented after review/risk visibility review.

- Added high/medium review-risk editor decorations that render as a subtle
  left border plus overview-ruler mark using existing compiler review risk
  records and semantic-token risk modifiers.
- Added `englang.reviewRiskDecorations.enabled` so users can hide those markers
  without disabling diagnostics or semantic highlighting.
- Extended `ide-check` so VS Code risk-decoration wiring and user-facing
  setting text stay covered.

## Batch 63: Native IDE Semantic Highlight Overlay

Status: implemented after native IDE highlight parity review.

- Connected native IDE check results to the same `eng_lsp` semantic-token
  snapshot used by VS Code editor metadata.
- Added a token-colored editor overlay and a Highlight sidebar tab that exposes
  the current semantic-token legend, type/modifier counts, and token ranges.
- Extended `ide-check` and Rust regression coverage so native IDE semantic
  token payloads, overlay wiring, and risk/unit highlight styles stay guarded.

## Batch 64: Native IDE Completion Seed Source

Status: implemented after native IDE completion source review.

- Replaced native IDE hardcoded keyword/type/workflow completion constants with
  the shared `eng_lsp` editor completion seed used by VS Code metadata.
- Kept native IDE multi-line snippets for larger editing patterns while
  deduplicating them by label against the LSP seed.
- Extended `ide-check` and Rust regression coverage so native IDE completion
  labels mirror the LSP seed and do not reintroduce duplicate completion
  constants.

## Batch 65: Native IDE Caret Token Insight

Status: implemented after native IDE highlight usability review.

- Added LSP hover payloads to native IDE check results alongside semantic
  tokens.
- Added editor-meta caret insight that shows line/column, semantic token
  type/modifiers, and quantity/unit hover detail for the current caret token.
- Extended `ide-check` and Rust regression coverage so native IDE hover payload
  wiring and caret token insight helpers remain covered.

## Batch 66: VS Code Live Hover Snapshot

Status: implemented after VS Code hover parity review.

- Changed the VS Code hover provider to read the current unsaved buffer through
  `eng-lsp --snapshot-stdin`, matching diagnostics, semantic tokens,
  completion, symbols, folding, and current-file definition behavior.
- Matched dotted and namespaced hover names such as `where.Q_for_energy`,
  `Thermal.T`, and component ports when the caret is on the local token.
- Extended `ide-check` and README coverage so live hover snapshot wiring,
  kind/status display, and namespace-aware matching stay documented.

## Batch 67: Richer Keyword Semantic Highlighting

Status: implemented after VS Code keyword-color consistency review.

- Added a compiler-owned `solver` semantic-token modifier and mapped it through
  generated editor metadata, VS Code fallback scopes, and the native IDE
  highlight overlay.
- Expanded LSP keyword modifiers so report, validation, side-effect, external,
  workflow-step, deprecated, and solver keywords that TextMate already colors
  also carry semantic modifiers.
- Added LSP regression coverage and `ide-check` contract guards so semantic
  keyword colors stay aligned with TextMate fallback scopes.

## Batch 68: VS Code Option Value Quick Fixes

Status: implemented after VS Code linter quick-fix review.

- Added VS Code quick fixes for invalid network retry, timeout, and response
  body-size options, replacing only the invalid option value on the diagnostic
  line.
- Added VS Code quick fixes for process retry, timeout, and `allow_failure`
  option diagnostics using compiler-supported example values.
- Extended README and `ide-check` contract coverage so option-value quick fixes
  remain part of the editor surface.

## Batch 69: VS Code Cross-File Definition Bridge

Status: implemented after VS Code navigation review.

- Added `eng-lsp --definition-stdin <file.eng> <line> <character>` so editor
  integrations can resolve definitions from the current unsaved buffer while
  reusing the existing LSP static file import resolver.
- Updated the VS Code definition provider to ask the LSP bridge first, allowing
  static file imports to jump to imported source files, with current-buffer
  document-symbol fallback retained when live lookup is unavailable.
- Normalized Windows verbatim paths in LSP file URIs so imported definitions
  produce VS Code-friendly `file:///C:/...` locations.
- Added regression and `ide-check` coverage so the CLI bridge, VS Code provider,
  and documented definition behavior stay aligned.

## Batch 70: LSP Semantic Token Range Requests

Status: implemented after persistent LSP capability review.

- Changed `eng-lsp` initialize capabilities to advertise
  `semanticTokensProvider.range = true` alongside full semantic tokens.
- Added a `textDocument/semanticTokens/range` handler that reuses compiler-owned
  snapshot semantic tokens and filters them to the requested source range before
  returning standard LSP delta-encoded token data.
- Extended stdio and `ide-check` coverage so range semantic tokens, full tokens,
  and the advertised LSP capability stay in sync.

## Batch 71: LSP Syntax Migration Code Actions

Status: implemented after linter quick-fix protocol review.

- Added `codeActionProvider` capability to `eng-lsp` with quick-fix support for
  syntax migration diagnostics.
- Implemented `textDocument/codeAction` edits for `:=` to `=`, `struct Args`
  to `args`, and equation-block `==` to `eq`, returning standard WorkspaceEdit
  payloads from the current document diagnostics context.
- Extended stdio and `ide-check` coverage so persistent LSP clients retain the
  migration quick fixes that were previously available only in the VS Code
  extension layer.

## Batch 72: Compiler-Owned Editor Formatting

Status: implemented after syntax-aware editor feature review.

- Added `eng-lsp --format-stdin <file.eng>` so editor integrations can format
  the current unsaved buffer through the compiler-owned formatter.
- Added persistent LSP `documentFormattingProvider` and
  `textDocument/formatting`, returning a full-document `TextEdit` only when the
  compiler formatter changes the source.
- Added a VS Code document formatting provider that calls the same LSP stdin
  bridge, avoiding a separate JavaScript indentation or block-formatting
  implementation.
- Extended stdio tests, README, and `ide-check` contract coverage so formatting
  stays aligned across CLI, LSP, and VS Code.

## Batch 73: LSP Script Wrapper Quick Fix

Status: implemented after linter quick-fix parity review.

- Added a persistent LSP `textDocument/codeAction` quick fix for
  `E-SCRIPT-001`, matching the existing VS Code quick fix that promotes a safe
  `script main { ... }` body to top-level workflow code.
- Kept the action conservative by requiring a script wrapper start line, a
  matching block end, and a standalone closing `}` before returning the
  multi-edit WorkspaceEdit.
- Extended stdio and `ide-check` coverage so persistent LSP clients retain this
  migration path instead of depending on VS Code-only JavaScript logic.

## Batch 74: Workflow 01 Native Row Selection Cleanup

Status: implemented after native workflow API review.

- Removed the legacy `select_first_row(...)` station lookup from workflow 01.
- Routed the API query through the `filter` + `require_one` row object via
  `station.station_id`, keeping `selected_station_id` only as a report-friendly
  alias.
- Added a `workflows-test` guard so native workflow examples cannot reintroduce
  the legacy table helper while claiming native row selection.

## Batch 75: Workflow 02 Native Summary Values

Status: implemented after native surrogate workflow review.

- Removed fixed summary literals from workflow 02.
- Routed `annual_electricity`, `peak_cooling`, and `unmet_hours` through the
  selected `case_001` workflow row so the CSV summary matches the native table
  path and rendered case input.
- Extended workflow smoke coverage so `workflow_summary.csv` cannot regress to
  the old fixed `12800.0,14.2,0.0` row while claiming native sampling.

## Batch 76: Workflow 03 Native Output Artifacts

Status: implemented after native uncertainty workflow review.

- Added native mean, peak, integrated energy, and time-axis coverage bindings to
  workflow 03.
- Added `outputs/sensor_summary.csv` and `outputs/sensor_quality_summary.txt`
  so the sensor workflow produces reviewable user output artifacts, not only
  saved-run metadata.
- Extended workflow smoke coverage to reject Python/external process helpers in
  workflows 1-3 and to require workflow 03 CSV/text output manifest entries.

## Batch 77: VS Code Plot And Workflow Phrase Highlighting

Status: implemented after VS Code grammar/LSP consistency review.

- Added `confidence_band`, `unit`, and `title` to LSP workflow option
  completions for plot `with` blocks.
- Added TextMate phrase scopes for `export summary to csv` and `write text` so
  common workflow phrases do not leave middle keywords uncolored.
- Extended grammar fixtures and smoke expectations to cover
  `confidence_band`, `write text`, and `export summary to csv`.

## Batch 78: LSP Workflow Phrase Semantic Alignment

Status: implemented after TextMate/LSP semantic overlay review.

- Added `summary` to compiler-backed LSP keyword completions so
  `export summary to csv` is not TextMate-only.
- Marked `text`, `csv`, `json`, and `toml` workflow phrase tokens with the
  `workflowStep` semantic modifier to match TextMate fallback highlighting.
- Added `export summary to csv` to phrase completions and extended semantic
  token tests for `summary`, `text`, `csv`, `json`, and `toml`.

## Batch 79: VS Code Shared Snapshot Reuse

Status: implemented after VS Code live-editor performance review.

- Added per-document-version snapshot promise reuse in the VS Code extension so
  semantic tokens, symbols, folding, hover, definition fallback, and token
  debug do not spawn duplicate `eng-lsp --snapshot-stdin` processes for the
  same buffer.
- Clear cached snapshot promises on document changes and close.
- Keep shared snapshot subprocesses independent from individual provider
  cancellation so one canceled request does not poison other editor features.

## Batch 80: LSP Linter Quick Fix Parity

Status: implemented after VS Code-only quick-fix parity review.

- Added persistent LSP `textDocument/codeAction` quick fixes for ambiguous
  quantity annotations, missing unit hints, schema-column annotation migration,
  filesystem confirmation/recursive-delete options, and invalid net/process
  option values.
- Kept the edits line-based and conservative, matching the existing VS Code
  quick-fix behavior without adding JavaScript-only linter semantics.
- Extended stdio and `ide-check` coverage so non-VS Code LSP clients receive
  the same common linter repair actions.

## Batch 81: VS Code LSP Code Action Bridge

Status: implemented after VS Code/LSP quick-fix source-of-truth review.

- Added `eng-lsp --code-actions-stdin <file.eng>` so editor clients can request
  quick fixes for the current unsaved buffer without running a persistent
  server session.
- Updated the VS Code code action provider to prefer LSP-owned quick fixes and
  convert LSP `WorkspaceEdit` payloads into VS Code edits.
- Kept the existing JavaScript quick fixes as a local fallback when the LSP
  bridge is unavailable or returns no matching actions.

## Batch 82: Native IDE Token Range Navigation

Status: implemented after native IDE highlight-panel workflow review.

- Added exact semantic-token range navigation from the native IDE Highlight
  panel so token rows select the token span, not only the containing line.
- Reworked line selection through a shared source-line range helper that
  preserves CRLF/LF offsets before updating textarea selection.
- Extended `ide-check` contract coverage so token-range buttons and selection
  helpers remain wired.

## Batch 83: VS Code LSP Quick Fix Range Matching

Status: implemented after VS Code/LSP quick-fix bridge review.

- Tightened VS Code quick-fix filtering so LSP diagnostics must match the full
  line and character range of the active VS Code diagnostic before their code
  actions are shown.
- Extended `ide-check` contract coverage so the LSP action bridge does not
  regress to coarse same-line matching.

## Batch 84: Native Workflow Python/Process Guards

Status: implemented after workflow 01/02/03 native-source audit.

- Confirmed workflow examples 01, 02, and 03 do not call Python or `run command`
  in their `.eng` sources and still have smoke coverage for `process_count = 0`.
- Tightened Rust example smoke and PowerShell `workflows-test` source guards so
  Python script paths, notebook/data-science library markers, subprocess
  markers, process adapters, and legacy seeded row selection helpers are blocked
  before native workflow examples can regress.

## Batch 85: User Docs Navigation And Publishing Wrapper

Status: implemented after docs cleanup review.

- Added `.\dev.bat user-docs-markdown` as the user-guide assembly entrypoint so
  user documentation no longer leads with a direct Python command.
- Clarified that repo-local Python/OODocs are optional publishing tooling, not
  runtime, workflow, test, or package-smoke dependencies.
- Marked `docs/workflows/index.md` as a workflow subguide under
  `docs/README.md`, not a parallel global documentation index.

## Batch 86: Native IDE Variable Source Navigation

Status: implemented after native IDE inspector workflow review.

- Added source-line navigation buttons to runtime Variables and Args source
  cells so repeated run/debug inspection can jump back to the defining source
  line without switching to another inspector.
- Kept variable row expansion separate from source navigation, so clicking a
  source line does not toggle the variable detail row.
- Extended `ide-check` contract coverage for the shared variable source cell
  and styling.

## Batch 87: Native IDE Source-Line Field Normalization

Status: implemented after native IDE source-jump audit.

- Normalized native IDE source-line extraction through a shared helper so
  inspector links recognize `source_span.line`, `sourceSpan.line`,
  `source_line`, `sourceLine`, and plain `line` records.
- Reused that helper for source breadcrumbs, keeping Network/Cache, DB, Model,
  Case, and other review inspectors from losing links when artifact payloads
  use snake-case or camel-case source-line fields.
- Extended `ide-check` contract coverage for the normalized source-line field
  variants.

## Batch 88: VS Code Review Source-Line Field Normalization

Status: implemented after VS Code review-panel source-jump audit.

- Normalized VS Code review-panel source-line extraction so clickable source
  links recognize `source_span.line`, `sourceSpan.line`, `source_line`,
  `sourceLine`, and plain `line` records.
- Reused the same normalized helper for review risk decorations so gutter and
  overview markers do not disappear when risk records use span-shaped source
  metadata.
- Extended `ide-check` contract coverage for the VS Code normalized source-line
  tokens.

## Batch 89: Native Workflow Phrase Highlighting

Status: implemented after TextMate workflow fixture review.

- Added phrase-aware TextMate scopes for `read json`/`read toml`/`read text`,
  `open sqlite`, and `write <table> to db.table(...)` so native
  workflow I/O and DB operations remain highlighted as coherent actions.
- Extended grammar smoke expectations for workflow 01/02 constructs that
  previously depended on generic keyword/operator scopes.
- Regenerated the VS Code TextMate grammar from the readable source grammar.

## Batch 90: Native Sampling/Predict Phrase Highlighting

Status: implemented after workflow 02 model/sampling fixture review.

- Added phrase-aware TextMate scope coverage for `sample lhs`, `sample grid`,
  and `sample random`.
- Generalized `predict <model> using` highlighting so model variables such as
  `surrogate_model` are scoped as workflow-local operands instead of requiring
  the literal word `model`.
- Extended grammar smoke fixtures/expectations and regenerated the VS Code
  grammar.

## Batch 91: Sampling Semantic Token Parity

Status: implemented after LSP semantic-token review.

- Marked `sample`, `lhs`, `grid`, and `random` semantic function tokens with
  the `workflowStep` modifier so semantic highlighting matches the TextMate
  sampling phrase scope.
- Marked `normal` and `uniform` distribution helpers with the `uncertain`
  modifier while keeping their default-library function role.
- Extended LSP snapshot coverage so native IDE and VS Code semantic overlays
  keep sampling/distribution colors in sync.

## Batch 92: Sampling Seed Quick Fix

Status: implemented after VS Code/LSP linter quick-fix review.

- Added an LSP-owned quick fix for `E-SAMPLING-SEED-INVALID` diagnostics that
  rewrites invalid `seed` option values to `seed = 42`.
- Mirrored the same quick fix in the VS Code local fallback for cases where the
  LSP code-action bridge is unavailable.
- Extended stdio and stdin code-action regression coverage and updated the
  extension README quick-fix surface.

## Batch 93: Workflow Gate Wording Cleanup

Status: implemented after docs cleanup review.

- Reworded workflow test-gate docs so native SQLite prediction writes are
  described as the current DB write path instead of a DB seed.
- Narrowed the remaining-gap wording to live network execution, cache policy,
  broader sampling distributions/design policies, case-runner scheduling, DB
  reads/queries, and public model training syntax.

## Batch 94: Sampling Seed Diagnostic Wording

Status: implemented after diagnostic API wording review.

- Split invalid sampling seed values into `E-SAMPLING-SEED-INVALID` while
  keeping `E-SAMPLING-SEED-MISSING` for repro-profile samples that omit a seed.
- Kept invalid seed values on the option-value replacement quick-fix path while
  reserving missing seed diagnostics for a broader insertion quick fix.
- Updated workflow module and CLI diagnostic references so the two conditions
  are no longer conflated.

## Batch 95: Sampling Alias Highlighting

Status: implemented after sampling grammar/semantic alias review.

- Extended TextMate phrase coverage for compiler-supported `sample uniform`,
  `sample latin_hypercube`, and `sample latin-hypercube` aliases.
- Added `latin_hypercube` to the shared LSP editor vocabulary and generated
  grammar builtin coverage.
- Made `uniform` keep its uncertainty function role while also receiving the
  `workflowStep` semantic modifier specifically in `sample uniform` context.
- Pinned both underscore and hyphen Latin-hypercube aliases in TextMate grammar
  smoke coverage.

## Batch 96: Missing Sampling Seed Quick Fix

Status: implemented after repro-profile quick-fix review.

- Added LSP and VS Code fallback quick fixes that insert `seed = 42` for
  `E-SAMPLING-SEED-MISSING` diagnostics on sample-generation owner lines.
- Kept `E-SAMPLING-SEED-INVALID` on the option-value replacement path so
  invalid option lines still rewrite only the bad value.
- Extended code-action regression coverage with a synthetic repro-profile
  diagnostic and updated the VS Code README quick-fix surface.

## Batch 97: Editor Token Scope Guide

Status: implemented after syntax-highlighting TODO review.

- Added `docs/internal/editor/token_scopes.md` as the maintainer-facing contract
  for TextMate scope naming, semantic-token modifiers, VS Code fallback
  mappings, and update commands.
- Linked the VS Code extension README to the new guide so highlighting and
  semantic-token drift has a discoverable maintenance path.
- Confirmed the current workflow 01/02/03 examples have no Python, `.py`, or
  `run command` usage and that `eng test examples` enforces this through the
  native workflow source scan.

## Batch 98: Write Text Interpolation Diagnostics

Status: implemented after string-interpolation TODO review.

- Added compiler/LSP diagnostics for invalid `write text` string interpolation
  placeholders, matching the existing `print`/`log` semantic checks.
- Split the user-facing codes as `E-WRITE-FMT-*` so text-output interpolation
  errors are not reported as print-format errors.
- Added compiler regression coverage for unresolved placeholders and
  incompatible requested units in `write text` templates.

## Batch 99: Declaration Name Grammar Pins

Status: implemented after declaration/function-name highlighting review.

- Extended the VS Code grammar smoke harness so capture scopes are tested
  directly, not only their parent phrase scopes.
- Pinned declaration-name captures for `schema`, `system`, `domain`,
  `component`, `class`, `fn`, `method`, `const`, and `test` names.
- Added fixture coverage for TODO examples such as `class Zone` and
  `component Coil`.
- Updated the editor token-scope guide with the declaration-name capture
  contract.

## Batch 100: Block Keyword Boundary Highlighting

Status: implemented after args/report block highlighting review.

- Narrowed the TextMate block keyword scope so `args`, `report`, `with`, `on`,
  and related block words are highlighted as block openers only when followed by
  `{`.
- Added grammar smoke coverage for `args {`, `report {`, and `on {` so block
  keywords do not collide with option keys such as `args =`.
- Updated the editor token-scope guide to document block opener scope intent.

## Batch 101: Punctuation Scope Split

Status: implemented after bracket/punctuation highlighting review.

- Split the old catch-all punctuation scope into block, bracket, parenthesis,
  comma, colon, and accessor-dot scopes.
- Added grammar smoke coverage for each punctuation family so bracket and
  punctuation coloring can become more theme-specific.
- Updated the editor token-scope guide with the punctuation scope families.

## Batch 102: Field And Binding Scope Split

Status: implemented after variable/property highlighting review.

- Split `name:` field declarations from `name = ...` runtime bindings in the
  TextMate fallback grammar.
- Moved workflow option-key matching before generic declarations so option keys
  such as `args =` do not get claimed as runtime local definitions first.
- Extended grammar smoke coverage for schema field captures and runtime binding
  captures, including multiline capture matching for line-leading regexes.
- Updated the editor token-scope guide with field/property/definition scope
  intent.

## Batch 103: Core Semantic Role Regression Pins

Status: implemented after LSP semantic role review.

- Added LSP snapshot regression coverage for core symbol roles: `const`
  readonly variables, schema fields as properties, `args` fields as parameters,
  function parameters, and function-local bindings.
- Documented the core semantic role expectations in the editor token-scope
  guide so TextMate fallback scopes and compiler-backed semantic tokens stay
  aligned.

## Batch 104: Imported Namespace Semantic Fallback

Status: implemented after imported-symbol highlighting review.

- Added a VS Code semantic fallback mapping for `namespace.imported` so imported
  EngLang module namespaces keep a stable scope even when a theme does not
  define imported namespace colors directly.
- Extended `ide-check` to require the `namespace.imported` fallback mapping.
- Added LSP snapshot regression coverage for `import eng.table` as a namespace
  token with `declaration` and `imported` modifiers.
- Updated the editor token-scope guide with the imported namespace contract.

## Batch 105: Deprecated And Reserved Modifier Pins

Status: implemented after deprecated/internal/planned modifier review.

- Added LSP snapshot regression coverage so deprecated `script` and `struct`
  keywords continue to carry the `deprecated` semantic modifier.
- Documented that bundled stdlib domain namespaces carry
  `defaultLibrary` + `internal` and that `planned` remains reserved until a
  source-visible planned symbol path exists.
- Kept the planned modifier visible in the editor contract, but require future
  source emission to land with LSP regression coverage and VS Code fallback
  mapping in the same change.

## Batch 106: Diagnostic Underline Range Pins

Status: implemented after diagnostic underline review.

- Added LSP JSON range regression coverage for unit mismatch, component unknown
  signal, where-local escape, unsupported `script`/`struct Args`, and direct
  uncertain comparison diagnostics.
- Reworded component-equation signal diagnostics so the unknown or unconnected
  signal is the first backticked source token, letting VS Code underline the
  actionable symbol instead of the whole equation.
- Reordered `E-UNC-DIRECT-COMPARE` message payloads so the uncertain expression
  is the first backticked token even when it appears on the right side of the
  comparison.
- Sorted unknown component-equation signal labels for deterministic diagnostic
  wording and stable editor snapshots.

## Batch 107: Side-Effect Risk Decoration Coverage

Status: implemented after side-effect decoration coverage review.

- Added review-risk records for CSV exports, `write` outputs, HTTP requests, and
  downloads so the default VS Code `eng-cli` diagnostics backend has explicit
  risk lines for those side-effect/external-boundary operations.
- Extended LSP semantic risk tokens so snapshot/live-buffer editor data marks
  `export`, `write`, `download`, and HTTP request lines with `riskHigh` or
  `riskMedium`, feeding the existing VS Code gutter and overview-ruler
  decorations.
- Added compiler review JSON regression coverage for export/write and
  HTTP/download risks, plus LSP semantic-token regression coverage for the same
  decoration-driving modifiers.
- Updated the editor token-scope contract to note that side-effect operations
  can carry both `sideEffect` coloring and risk modifiers.

## Batch 108: Internal Symbol Underline Decorations

Status: implemented after planned/internal decoration review.

- Added VS Code token-range dotted underline decorations for semantic tokens
  carrying `internal` or `planned`, separate from line-level review-risk
  markers.
- Wired the decoration refresh into diagnostics, active-editor, semantic-token,
  and semantic-token debug snapshot paths so bundled stdlib namespace internals
  such as `eng.std.domains.*` remain visibly distinct.
- Extended `ide-check` contract coverage for the new semantic symbol decoration
  helpers.
- Documented that `planned` still has no source-visible emission path today, but
  will use the same underline decoration path when compiler/LSP emits it.

## Batch 109: Coverage Result Formatting In Native Workflows

Status: implemented after workflow 01/02/03 native smoke review.

- Fixed compiler format-expression typing for `CoverageResult` fields such as
  `coverage.status`, `coverage.actual_count`, `coverage.missing_count`, and
  `coverage.max_gap_hours` so native workflow summaries can write these values
  directly without Python-side preprocessing.
- Added regression coverage for `write text` and `print` interpolation of
  coverage fields, including duration unit formatting for `max_gap_hours`.
- Re-ran the native workflow smoke path; workflow 01/02/03 source files contain
  no Python/process markers and their saved run contracts require
  `process_count = 0`.

## Batch 110: Format Unit Grammar Parity

Status: implemented after TextMate unit parity review.

- Aligned string interpolation format-unit highlighting with normal unit
  highlighting for `people/m2` and `W/m^2`.
- Added grammar smoke fixture coverage so units used inside
  `{value: .N unit}` format expressions do not silently fall back while the same
  unit highlights elsewhere.
- Regenerated the VS Code TextMate grammar from the source grammar and verified
  the updated 149-token grammar smoke contract.

## Batch 111: Unit Scope Registry Parity Guard

Status: implemented after grammar smoke coverage review.

- Strengthened the VS Code grammar smoke harness so `constant.other.unit.englang`
  and `constant.other.unit.format.englang` must both match every ASCII compiler
  unit symbol from `crates/eng_compiler/src/units.rs`.
- Closed the test gap that allowed a unit to exist in the normal unit regex but
  be absent from the format-string unit regex.
- Verified the updated grammar smoke contract still passes with 149 explicit
  token expectations plus registry-scope parity checks.

## Batch 112: Public Type Scope Registry Parity Guard

Status: implemented after completion/type highlighting review.

- Strengthened the VS Code grammar smoke harness so `support.type.englang` must
  match every base public type exported through the LSP completion seed.
- Added explicit grammar fixture coverage for workflow-facing public types such
  as `Url`, `Secret`, `DbConnection`, `DbTableRef`, `ModelCard`,
  `ModelArtifact`, `Table`, `Optional`, `TimeSeries`, and `ProcessResult`.
- Verified the updated grammar smoke contract with 159 explicit token
  expectations plus public-type scope parity checks.

## Batch 113: Workflow Option Scope Registry Parity Guard

Status: implemented after completion/with-option highlighting review.

- Extended the grammar smoke scope matcher so it can verify regexes that depend
  on surrounding syntax, such as option keys followed by `=`.
- Strengthened `variable.parameter.property.englang` coverage so every workflow
  option exported through the LSP completion seed must be highlighted as a
  with-block option key.
- Added quantity-kind scope parity to the existing public-type guard so compiler
  quantity completions and TextMate type highlighting cannot drift silently.

## Batch 114: Workflow Builtin Scope Registry Parity Guard

Status: implemented after builtin highlighting review.

- Strengthened grammar smoke so `support.function.builtin.englang` must match
  every LSP workflow builtin keyword.
- Closed the remaining TextMate test gap where a helper could remain in the LSP
  completion/semantic token surface but lose builtin fallback coloring.
- Verified the guard with the existing 159 explicit token expectations.

## Batch 115: Direct Last-Run Artifact Commands

Status: implemented after VS Code artifact command review.

- Added direct VS Code commands for opening `build/result/run_lock.json` and
  `build/result/test_results.json`.
- Kept the artifact picker unchanged while making the two remaining configured
  artifacts accessible from the Command Palette without an intermediate pick.
- Extended `ide-check` command/title coverage and README command-surface docs
  for the new artifact actions.

## Batch 116: Workflow Module Status Alignment

Status: implemented after stdlib workflow registry review.

- Promoted `eng.workflow` from planned registry wording to native workflow
  support because current runs already emit `static_run_plan.json`,
  `run_plan.json`, `run_lock.json`, `output_manifest.json`, and `run_log.json`.
- Added a `stdlib/eng/workflow.eng` boundary note so the module has the same
  explicit current/planned/review contract shape as other native workflow
  modules.
- Added a compiler registry regression check so `eng.workflow` cannot drift
  back to `planned` while the runtime artifact surface remains implemented.

## Batch 117: Completion Keyword Coloring Guard

Status: implemented after VS Code keyword-highlight consistency review.

- Strengthened the grammar smoke harness so every LSP completion keyword must
  match an accepted TextMate fallback scope in representative source context.
- Covered declaration keywords, block keywords, workflow phrases, operators,
  constants, builtins, and with-block option words instead of only checking
  that each label appears somewhere in the grammar source.
- This closes the gap where a keyword could remain discoverable through LSP
  completion but silently lose TextMate coloring.

## Batch 118: Workflow Artifact Docs Alignment

Status: implemented after workflow module status cleanup.

- Updated user-facing workflow docs to list `static_run_plan.json`,
  `run_plan.json`, and `run_lock.json` as expected native workflow artifacts.
- Added `eng.workflow` to the shared workflow contract in the composite
  workflow guide so the promoted module status is visible outside the registry
  table.
- Made the uncertain sensor workflow doc state the same zero-process contract
  as workflows 01 and 02.

## Batch 119: Static Run Plan Artifact Command

Status: implemented after VS Code workflow artifact command review.

- Added `build/result/static_run_plan.json` to the VS Code last-run artifact
  picker.
- Added the direct `EngLang: Open Last Static Run Plan` command so users can
  inspect the pre-execution workflow graph without going through the picker.
- Extended the VS Code extension contract check and README artifact list so the
  static plan command stays aligned with the promoted `eng.workflow` surface.

## Batch 120: Report And Plot Artifact Commands

Status: implemented after VS Code artifact surface review.

- Added last-run artifact picker entries for `result.engres`,
  `report_spec.json`, `plots/plot_spec.json`, `plots/plot_manifest.json`, and
  `plots/timeseries.svg`.
- Added direct Command Palette actions for opening each result/report/plot
  artifact without locating the file manually under `build/result`.
- Extended `ide-check` command/title coverage and the VS Code README artifact
  list so the editor surface mirrors the runtime artifact set.

## Batch 121: Manifest-Based Output Picker

Status: implemented after VS Code last-run output review.

- Added `EngLang: Open Last Generated Output...`, which reads
  `build/result/output_manifest.json` and lists the files actually recorded by
  the last run instead of relying only on the fixed standard artifact list.
- The picker resolves manifest paths against `build/result` or the workspace
  build directory as appropriate, filters out missing files, and opens HTML/SVG
  artifacts externally while keeping JSON, CSV, text, and `.engres` artifacts
  in VS Code.
- Extended `ide-check` command/title coverage and README docs so the new
  manifest-driven artifact surface stays visible in local VS Code installs.

## Batch 122: Module Status Display Cleanup

Status: implemented after Native IDE wording review.

- Stopped showing raw registry keys such as `native_preview` and
  `compiler_runtime_builtin` in the Native IDE Modules table.
- Updated the VS Code review panel workflow-module table to show the same
  user-facing backing labels, such as `Compiler/runtime` and
  `No executable backing`.
- Extended `ide-check` coverage so both editor surfaces keep using display
  helpers instead of leaking raw module registry status/backing keys.

## Batch 123: Workflow Module Backing Wording

Status: implemented after workflow-module docs review.

- Updated the workflow-module docs generator so the Backing column uses
  `Compiler/runtime`, `No executable backing`, and `Internal` instead of raw
  registry keys.
- Regenerated `docs/current/workflow_modules.md` to remove
  `compiler_runtime_builtin`, `none`, and `internal` backing keys from the
  public module map table.
- Kept the raw registry values in `stdlib/eng/modules.toml` as machine-owned
  source data while presenting user-facing wording in generated docs.

## Batch 124: Semantic Token Debug Readability

Status: implemented after Highlight panel review.

- Added a Text column to the Native IDE Highlight Tokens table so users can see
  which source lexeme each semantic token covers without first jumping back to
  the editor.
- Added `token_counts_by_modifier` to the VS Code `EngLang: Inspect Highlight
  Tokens` JSON output, making unit, quantity, side-effect, workflow-step, and
  risk modifier coverage easier to audit.
- Extended `ide-check` contracts so both debug surfaces keep exposing the
  richer semantic-token inspection data.

## Batch 125: Native IDE Semantic Modifier Style Coverage

Status: implemented after Native IDE highlight consistency review.

- Added explicit Native IDE highlight styles for every semantic token modifier
  exposed by the LSP legend, including declaration, imported/default-library,
  planned/internal, workflow state/input/model/DB/cache, and uncertainty
  modifiers.
- Extended `ide-check` to compare `SEMANTIC_TOKEN_MODIFIERS` from
  `eng_lsp` against `.hl-mod-*` CSS classes, so future modifier additions
  cannot silently render as plain text in the Native IDE highlight overlay.

## Batch 126: Native Workflow Inspector Fixture Cleanup

Status: implemented after workflow native-surface audit.

- Removed legacy `python run.py` commands from Native IDE case-manifest
  inspector test payloads and replaced them with native template
  materialization commands.
- Replaced the normalized review cockpit external-boundary fixture target from
  `python` to the workflow 01-style weather HTTP fixture boundary.
- Extended `ide-check` so Native IDE backend fixtures cannot reintroduce those
  Python workflow markers while workflow 01/02/03 remain native-only.

## Batch 127: VS Code Artifact Command Wording Cleanup

Status: implemented after command-palette wording review.

- Renamed user-visible VS Code review commands from `Review JSON` to
  `Review Data`, keeping command IDs stable while avoiding format-first labels.
- Renamed the last-run output-manifest command and artifact-picker label to
  `Output List`, matching the task users perform when opening generated files.
- Renamed `Process Results` in the command surface to `External Process
  Results` so native workflows with `process_count = 0` do not imply Python or
  mandatory process execution.
- Extended `ide-check` to reject the older wording in package and extension
  sources.
- Superseded in Batch 317: VS Code now uses neutral `Process Results` in the
  static command surface and reads `process_results.json` to show
  zero-process wording only when the latest run actually has
  `process_count = 0`.

## Batch 128: Native IDE Effects Wording Cleanup

Status: implemented after Native IDE artifact wording review.

- Renamed the Effects panel subprocess artifact subsection from `Process
  Results` to `External Process Results`, matching the VS Code command surface
  and making it clearer that native workflows can have zero external processes.
- Extended `ide-check` so the old Native IDE panel title cannot return.
- Superseded in Batch 318: the Native IDE Effects panel now computes the
  process-results title from `process_results.json.process_count` so
  zero-process native workflow runs do not appear to have executed an external
  process.

## Batch 129: Native IDE Highlight Token Filtering

Status: implemented after Highlight panel usability review.

- Added a Native IDE Highlight panel filter for semantic token text, type,
  modifier, and source line, making it easier to audit whether specific
  workflow roles such as `db`, `cache`, `workflowStep`, or `riskHigh` are
  actually present.
- Updated token type/modifier counts to reflect the current filter and added a
  shown/total badge so dense token lists remain scannable.
- Extended `ide-check` contract coverage for the new highlight-token filter
  wiring.

## Batch 130: VS Code Highlight Token Debug Samples

Status: implemented after VS Code highlight-debug usability review.

- Added `token_samples_by_type` and `token_samples_by_modifier` to
  `EngLang: Inspect Highlight Tokens`, giving representative source text,
  line, range, type, and modifiers for each semantic token group.
- Updated the VS Code README and `ide-check` contract so token debug output
  stays useful for auditing inconsistent highlighting.

## Batch 131: Native IDE Caret Token Actions

Status: implemented after caret-insight workflow review.

- Added caret insight actions for the current semantic token: `Select` chooses
  the exact token source range and `Highlight` opens the Highlight panel.
- Reused the existing byte-aware token range selection path, so multibyte source
  text keeps the same selection behavior as the Highlight token table.
- Extended `ide-check` contract coverage for the new caret-token action wiring.

## Batch 132: VS Code Artifact Label Wording Cleanup

Status: implemented after last-run artifact wording review.

- Renamed user-visible VS Code artifact picker labels and command titles from
  implementation-first names such as `Report Spec`, `Run Lock`,
  `Cache Manifest`, and `Plot Manifest` to task-oriented names such as
  `Report Data`, `Run Reproducibility Lock`, `Cache Records`, and
  `Plot Output List`.
- Kept command IDs and artifact paths stable while improving command-palette
  and quick-pick wording.
- Extended `ide-check` to reject the older internal artifact labels in package
  and extension sources.

## Batch 133: Native IDE Inspector Wording Cleanup

Status: implemented after Native IDE inspector wording review.

- Reworded Native IDE DB, model, case, and run-history labels away from
  internal data-shape names such as `Manifest`, `Spec`, and `Artifact Root`.
- Changed the visible UI vocabulary to task-oriented labels such as
  `Write Records`, `Training Plans`, `Prediction Runs`, `Case Runs`, and
  `Output Root`.
- Extended `ide-check` so those Native IDE panel labels and empty states cannot
  regress to implementation-first wording.

## Batch 134: Workflow 01 Offline Response Wording Cleanup

Status: implemented after workflow 01 native-workflow wording review.

- Renamed workflow 01's public `api_fixture` argument to `api_response_file`
  while keeping the native `http get ... with { fixture = ... }` offline
  response hook intact.
- Reworded workflow 01 prints, logs, README text, and expected review summary
  from fixture-first descriptions to pinned offline API response descriptions.
- Extended `workflows-test` so workflow 01 source/docs cannot reintroduce
  `api_fixture`, `Weather fixture`, or generic network/cache fixture wording
  while the existing Python/process guards remain in force.

## Batch 135: CLI Run Artifact Label Cleanup

Status: implemented after CLI saved-artifact output wording review.

- Replaced `eng run` artifact summary labels such as `reportspec`,
  `staticplan`, `runplan`, `runlock`, `process`, `cache`, `plotspec`, and
  `plotmanifest` with task-oriented labels such as `report data`,
  `static run graph`, `run graph`, `reproducibility lock`,
  `external process results`, `cache records`, `plot data`, and
  `plot output list`.
- Kept artifact file paths and file names stable while making saved and
  in-memory CLI summaries match the VS Code and Native IDE wording.
- Updated the `eng run` reference page and extended `workflows-test` so the
  old CLI summary labels cannot return.

## Batch 136: Editor Completion Offline Response Wording Cleanup

Status: implemented after VS Code/LSP completion wording review.

- Reworded `eng-lsp` completion details for the `fixture` option and
  HTTP-response member fields from fixture-backed wording to pinned offline
  response wording.
- Updated `eng.net` and `eng.cache` module purpose text so generated VS Code
  completion metadata describes pinned offline HTTP boundaries and cache
  records instead of network fixture/cache-manifest implementation wording.
- Regenerated VS Code editor metadata and added `eng_lsp` tests that pin the
  new completion details for `fixture`, `eng.net`, `eng.cache`, and
  `response.body`.

## Batch 137: VS Code Network Option Grammar Coverage

Status: implemented after reviewing native workflow syntax highlighting gaps.

- Added HTTP workflow fixture coverage for `fixture`, `cache`, and `cache_key`
  options inside an `http get ... with { ... }` block.
- Pinned those public network/cache options in the VS Code grammar token smoke
  test so they keep the same property-option coloring as `expected_sha256`,
  `body_size_limit`, and `response_body_limit`.

## Batch 138: Native IDE Semantic Overlay Type Coverage

Status: implemented after comparing the native IDE overlay CSS with the LSP
semantic token legend.

- Added native IDE overlay styles for `variable`, `parameter`, `modifier`, and
  `operator` semantic token types so those tokens no longer fall back to the
  same base editor color.
- Extended `ide-check` so every LSP semantic token type and modifier must have
  a corresponding native IDE overlay CSS class before editor checks pass.

## Batch 139: Native Workflow Python-Guard Generalization

Status: implemented after auditing workflow 01/02/03 native sources for Python
and legacy process calls.

- Changed `workflows-test` to discover every `examples/workflows/*/main.eng`
  file instead of checking a hard-coded workflow list.
- Kept the existing guard that rejects `run command`, Python/notebook markers,
  and legacy `select_first_row(...)` in native workflow sources, so newly added
  workflows cannot bypass the native-only execution policy.

## Batch 140: Workflow Option Highlight Completion Coverage

Status: implemented after comparing native workflow option usage with editor
grammar and LSP completion lists.

- Added `on_none`, `on_many`, and `sensor_std` to LSP workflow option
  completions and context-aware `with { ... }` suggestions.
- Added TextMate option highlighting coverage and grammar smoke expectations
  for `require_one` failure-policy options and TimeSeries `sensor_std`.
- Marked `on_none`/`on_many` semantic tokens as validation-related and
  `sensor_std`/`confidence_band` as uncertainty-related for richer IDE panels.

## Batch 141: Solver And Side-Effect Option Editor Coverage

Status: implemented after comparing public solver/write options with editor
grammar and LSP completion lists.

- Added public solver options such as `initial_derivative`,
  `initial_algebraic`, `mass_matrix`, `residual_scales`, and
  `variable_scales` to LSP option completions and context-aware `solve` /
  `simulate` with-block suggestions.
- Added `overwrite` write-context suggestions and semantic modifiers for
  solver, side-effect, and external HTTP option keys.
- Added VS Code grammar fixture coverage for solver options so public option
  keys no longer highlight inconsistently across `simulate`, `solve`, and
  write-style workflow blocks.

## Batch 142: Legacy Table Helper Completion Cleanup

Status: implemented after reviewing native workflow API wording exposure.

- Removed the legacy `select_first_row(...)` helper from LSP/static editor
  completions so new workflow authoring is guided toward `filter` +
  `require_one`.
- Kept legacy recognition for existing files, but marked `select_first_row`
  semantic tokens as deprecated instead of presenting it as a current
  `eng.table` helper.
- Regenerated editor completion metadata so VS Code and the native IDE share
  the same public completion surface.

## Batch 143: Eng Test Workflow Discovery Guard

Status: implemented after comparing `dev.bat workflows-test` with `eng test`.

- Changed `eng test` workflow example checks to discover
  `examples/workflows/*/main.eng` instead of keeping a second hard-coded
  workflow list.
- Reused the same discovered workflow list for the native source guard that
  rejects Python markers, `run command`, and legacy `select_first_row(...)`.
- Kept the minimum count check so the existing workflow 01/02/03 smoke surface
  cannot silently disappear.

## Batch 144: Native Derived Table Materialization

Status: implemented after reviewing workflow 02's surrogate-data path.

- Added runtime materialization for accepted `derive <table> column ...`
  transforms so derived numeric columns become real `RuntimeTable` columns that
  can feed filters, model training, CSV export, and SQLite writes.
- Changed workflow 02 from sampling result metrics directly to sampling input
  designs and computing `annual_electricity`, `annual_cooling`,
  `peak_cooling`, and `unmet_hours` through native derive expressions.
- Added runtime coverage for `sample lhs -> derive -> derive ->
  regression_table(...)` so the workflow cannot regress to metadata-only
  derived-column records.
- Added SQLite `mode = replace` support and changed workflow 02 DB writes to
  replace target tables, keeping repeat saved-runs clean when schemas evolve.

## Batch 145: HTTP Query Option Clarity

Status: implemented after reviewing workflow API wording and highlighting
consistency.

- Changed workflow 01 to use the explicit `query = { ... }` HTTP option map
  instead of exposing request query parameters as top-level `with` options.
- Added TextMate grammar coverage for `query`, `headers`, and `values` option
  maps so custom keys inside those maps are highlighted as properties instead
  of plain workflow bindings.
- Extended grammar fixture expectations for custom HTTP query keys.

## Batch 146: Workflow Docs Wording Cleanup

Status: implemented after reviewing public workflow/module docs for
implementation-stage wording.

- Reworded public status docs from implementation `seed` language to
  implementation tracks, while leaving deterministic sampling `seed` terms
  intact where they name the actual language option.
- Replaced workflow-module `preview` and fixture-first wording with review
  records, pinned offline response boundaries, and deterministic generation
  settings.
- Updated workflow guide pages to describe pinned inputs and workflow examples
  instead of generic fixtures.

## Batch 147: Network Option Semantic Coloring

Status: implemented after comparing TextMate option-map highlighting with LSP
semantic overlays.

- Marked HTTP/network option keys such as `query`, `headers`, `body`,
  `fixture`, `expected_sha256`, response fields, retry/timeout, and body-size
  limits with the `external` semantic modifier.
- Extended the LSP semantic-token regression so pinned HTTP response options
  stay visibly grouped as external-boundary metadata in VS Code.

## Batch 148: Pinned Response Hash Quick Fix

Status: implemented after reviewing linter quick fixes for network boundary
diagnostics.

- Added an LSP-owned quick fix for `E-NET-HASH-MISMATCH` diagnostics that
  rewrites `expected_sha256` to the actual pinned offline response hash when
  the compiler diagnostic includes the fixture hash.
- Mirrored the same quick fix in the VS Code local fallback path so snapshot
  and fallback diagnostics expose the same repair.
- Extended LSP stdio quick-fix coverage and VS Code extension contract checks
  for the new network hash action.

## Batch 149: VS Code Module Status Wording Split

Status: implemented while continuing the VS Code extension split checklist.

- Moved workflow module status/backing wording helpers out of `extension.js`
  into `moduleStatus.js`.
- Extended the VS Code extension contract so module status labels such as
  `Native workflow support`, `Compiler/runtime`, and `No executable backing`
  stay in the dedicated wording module instead of drifting back into the
  extension entrypoint.
- Synced the new module into local VS Code extension copies so the installed
  extension uses the same wording helpers as the repository source.

## Batch 150: Query Parameter Semantic Coloring

Status: implemented after checking TextMate query-map highlighting against LSP
semantic overlays.

- Marked custom HTTP/download `with` option keys as `external` semantic tokens
  when the owner line is a native network request or download.
- Added regression coverage for `query = { station = ... }` so request
  parameter keys do not lose external-boundary coloring under semantic
  highlighting.

## Batch 151: VS Code Local Quick Fix Split

Status: implemented while continuing the VS Code extension split checklist.

- Moved the JavaScript fallback quick-fix provider out of `extension.js` into
  `localCodeActions.js`.
- Kept `diagnosticCode` shared between LSP action matching and fallback quick
  fixes through the new module.
- Extended `ide-check` contract coverage so local quick-fix tokens and portable
  packaging include the split module.

## Batch 152: Workflow Boundary Phrase Highlighting

Status: implemented to reduce inconsistent first-render TextMate coloring for
native workflow boundary statements.

- Added dedicated TextMate phrase scopes for `run command ...` and
  `download ... to ...`.
- Kept nested string/function/number punctuation highlighting active inside the
  new phrase scopes.
- Added grammar smoke expectations for both phrase scopes so future keyword
  changes do not silently fall back to one-word highlighting.

## Batch 153: Explicit Native Case Materialization

Status: implemented to move workflow 02 from implicit case records toward an
explicit native `eng.case` source surface.

- Added compiler/runtime support for `materialize cases <table>` as a real
  `Table[Case]` binding with case IDs, case directories, status, failure
  reasons, and sample row hashes.
- Updated workflow 02 to bind `cases = materialize cases training_results` and
  report the case row count without Python or external process calls.
- Extended workflow smoke and docs so the explicit `CaseTable` binding cannot
  regress back to implicit-only case metadata.

## Batch 154: Editor Token Scope Contract

Status: implemented to keep VS Code highlighting taxonomy aligned with grammar
and semantic fallback changes.

- Documented every current `meta.workflow.*.englang` phrase scope, including
  process/network boundary phrases such as `run command` and `download ... to`.
- Documented the TextMate fallback scopes referenced by VS Code semantic token
  mappings so theme-facing scope names are no longer implicit in `package.json`.
- Extended `ide-check` so missing workflow phrase scopes, semantic modifiers,
  or semantic fallback scopes in `docs/internal/editor/token_scopes.md` fail the
  VS Code extension contract check.

## Batch 155: Native Case Template Apply

Status: implemented to replace row-by-row workflow 02 template rendering with a
native apply-over-cases workflow step.

- Added compiler, semantic, and runtime support for
  `case_inputs = apply case_input_template over cases` as `Table[CaseOutput]`.
- Rendered per-case input files from the original materialized case source rows
  without spawning Python or external processes, while still emitting
  `case_input` artifacts and render manifests for every case.
- Updated workflow 02, smoke expectations, and workflow docs so the native case
  input generation contract is exposed through `case_inputs.rows`.
- Added LSP with-block option completion labels for `apply` template/output
  settings so editor guidance matches the new workflow API surface.

## Batch 156: Canonical Apply Highlighting

Status: implemented to make lowered/native workflow apply calls color
consistently in VS Code before semantic tokens arrive.

- Added a dedicated TextMate phrase scope for
  `apply(<step>, over=<table>)`, matching the canonical expression form exposed
  by compiler lowering and runtime result data.
- Added grammar fixture coverage for `apply(case_input_template, over=cases)`
  so the workflow step name and case-table reference stay visibly scoped.
- Documented the new scope and the local-binding reference scope used inside
  workflow phrases in `docs/internal/editor/token_scopes.md`.

## Batch 157: Template Option Completion Parity

Status: implemented to align apply/render template with-block completions with
the compiler/runtime option contract.

- Added `template` to the LSP workflow option detail registry so
  `apply ... over ...` with-block completions no longer silently drop the
  template source option.
- Added `missing` and `artifact_kind` to render-template with-block completions,
  matching the options already accepted by semantic analysis and runtime.
- Added TextMate option-key highlighting for `template =` and grammar fixture
  coverage on the native case-template apply form.
- Added LSP regression tests for apply and render-template with-block option
  completions.

## Batch 158: Command Apply Source Highlighting

Status: implemented to keep command-style `apply` highlighting consistent with
the canonical `apply(..., over=...)` form.

- Extended `meta.workflow.apply-step.englang` to cover
  `apply <step> over <table>` instead of stopping at `over`.
- Scoped the source table reference as `variable.other.local.englang`, matching
  the local-binding treatment used by canonical apply calls.
- Added grammar fixture expectations for the full command-style apply phrase and
  table reference.

## Batch 159: Workflow Reference Phrase Highlighting

Status: implemented to keep native workflow source/reference bindings visibly
scoped inside first-render TextMate phrase highlighting.

- Extended `materialize cases <table>` so the source table is part of
  `meta.workflow.materialize-cases.englang`.
- Extended `predict <model> using <table>` so both model and input table
  references are scoped as local bindings inside the phrase.
- Extended `collect results <table>` so collected result bindings are included
  in `meta.workflow.collect-results.englang`.
- Added grammar expectations for these full phrases and their local-binding
  references.

## Batch 160: Local VS Code Extension Install Command

Status: implemented to make local VS Code linting/highlighting installation a
repeatable source-checkout workflow.

- Added `.\dev.bat vscode-package` to build release `eng.exe`/`eng-lsp.exe` and
  write `dist\local-vscode\tools\englang-vscode-<version>.vsix`.
- Added `.\dev.bat vscode-install` to package the VSIX and install it through
  the VS Code `code` CLI with `--force`.
- Updated VS Code extension and user IDE docs with the source checkout install
  path and manual VSIX fallback.

## Batch 161: VS Code Install Contract Guard

Status: implemented to keep the local VS Code packaging/install workflow from
regressing after the source-checkout installer was added.

- Extended `ide-check` to require `vscode-package` and `vscode-install` switch
  entries plus help text in `scripts/dev.ps1`.
- Extended the same contract check to require source-install instructions in
  both the VS Code extension README and native IDE how-to page.
- Kept the guard text-specific so missing install commands, hidden help output,
  or stale docs fail the existing editor contract gate.

## Batch 162: JSON Promotion Phrase Highlighting

Status: implemented to keep typed JSON promotion boundaries visibly scoped in
first-render TextMate highlighting.

- Extended `meta.workflow.promote-json-records.englang` to cover
  `promote json records <source> as <schema>` instead of stopping after
  `records`.
- Scoped the source record path as `variable.other.property.englang` and the
  target schema name as `entity.name.type.englang`.
- Added grammar expectations for the full promotion phrase and schema capture.

## Batch 163: CSV Promotion Phrase Highlighting

Status: implemented to keep CSV typed-table promotion readable in first-render
TextMate highlighting.

- Added `meta.workflow.promote-csv.englang` for
  `promote csv <source> as <schema>`.
- Scoped the source argument path as `variable.parameter.property.englang` and
  the target schema name as `entity.name.type.englang`.
- Added grammar expectations on the core workflow fixture so CSV promotion does
  not fall back to disconnected keyword coloring.

## Batch 164: JSON Object Promotion Phrase Highlighting

Status: implemented to keep native JSON object promotion aligned with the CSV
and JSON-record promotion forms in first-render TextMate highlighting.

- Added `meta.workflow.promote-json.englang` for
  `promote json <source> as <schema>`, excluding the existing
  `promote json records` table promotion form.
- Scoped local JSON payload references and target schema names inside the
  phrase so API contract promotion does not render as disconnected keywords.
- Added grammar fixture and expectation coverage for
  `promote json payload as WeatherApiPayload`.

## Batch 165: CSV Promotion Source Expression Highlighting

Status: implemented to keep CSV promotion coloring consistent across argument
paths, string paths, and `file(...)` source expressions.

- Changed `meta.workflow.promote-csv.englang` from an identifier-only match to
  a phrase scope that reaches the end of the promotion expression.
- Scoped `args.*` sources, string path sources, `file(...)` helpers, and target
  schema names inside the CSV promotion phrase.
- Reordered JSON object promotion internals so source helpers such as `file(...)`
  keep builtin highlighting before generic local-name fallback matching.
- Added grammar fixture and expectation coverage for string and `file(...)`
  CSV promotion sources.

## Batch 166: Config Promotion Phrase Highlighting

Status: implemented to align TextMate highlighting with the public JSON/TOML
config promotion completions and docs.

- Added `meta.workflow.promote-toml.englang` for
  `promote toml <source> as <schema>`.
- Extended JSON object promotion coverage with
  `promote json file(...) as WorkflowConfig`.
- Scoped config promotion target schemas through dedicated target sub-scopes so
  JSON and TOML config promotion render consistently before semantic tokens
  arrive.

## Batch 167: Read Source Expression Highlighting

Status: implemented to keep read-only I/O expressions readable across file,
argument, and dotted source references.

- Changed `meta.workflow.read-structured.englang` from a two-token match to a
  phrase scope covering the source expression.
- Scoped `file(...)`, `args.*`, and dotted response-body sources inside
  `read text/json/toml` expressions.
- Added grammar fixture and expectation coverage for
  `read json file(...)`, `read text args.notes`, `read toml args.config_toml`,
  and dotted response-body read sources.

## Batch 168: Render Template Phrase Highlighting

Status: implemented to make template rendering read as one side-effect workflow
statement in first-render TextMate highlighting.

- Added `meta.workflow.render-template.englang` for
  `render template <source>`.
- Scoped template source helpers such as `file(...)` inside the render phrase.
- Added grammar expectations for `render template file("model/base.txt")` so
  template rendering does not fall back to disconnected keyword coloring.

## Batch 169: Write And Export Target Highlighting

Status: implemented to keep explicit output artifact statements readable as
whole side-effect workflow phrases.

- Extended `meta.workflow.write-text.englang` to cover
  `write text <target>, <value>` instead of stopping after `write text`.
- Added `meta.workflow.write-json.englang` for
  `write json <target>, <value>`.
- Extended `meta.workflow.export-summary-csv.englang` to include the target CSV
  path before the summary block begins.
- Added grammar expectations for write-text payload references, write-json
  output statements, and export-summary target paths.

## Batch 170: SQLite Boundary Phrase Highlighting

Status: implemented to keep native SQLite boundary statements readable as
whole workflow phrases.

- Extended `meta.workflow.open-sqlite.englang` from `open sqlite` to
  `open sqlite <source>`.
- Extended `meta.workflow.db-write.englang` from `write <table> to <db>.table`
  to `write <table> to <db>.table("<name>")`.
- Added grammar expectations for SQLite source paths and DB table-name strings
  so workflow 02 DB boundaries do not render as disconnected fragments.

## Batch 171: HTTP Request Target Highlighting

Status: implemented to keep native network boundary requests readable as whole
workflow phrases before semantic tokens arrive.

- Extended `meta.workflow.http-request.englang` from `http <method>` to
  `http <method> <target>`.
- Scoped local and `args.*` request targets inside the HTTP phrase.
- Added grammar expectations for `http get api_url`, `http get args.api_url`,
  and `http post api_url`.

## Batch 172: Require-One Phrase Highlighting

Status: implemented to keep native table row-selection helpers readable as
workflow phrases in first-render TextMate highlighting.

- Added `meta.workflow.require-one.englang` for `require_one <table>`.
- Scoped the source table operand as a workflow-local reference.
- Added grammar expectations for `require_one designs` so filter/require-one
  table workflows do not render as isolated builtin words.

## Batch 173: Table Transform Phrase Highlighting

Status: implemented to keep native table transform helpers visibly grouped in
first-render TextMate highlighting.

- Added phrase scopes for `filter <table>`, `select <table> columns ...`,
  `sort <table> by <column> [asc|desc]`, and `join <left> with <right>`.
- Scoped table operands as workflow-local references and selected/sort columns
  as table properties.
- Added grammar fixture and expectation coverage for the table transform forms
  documented in the public table-transform surface.

## Batch 174: Coverage Target Phrase Highlighting

Status: implemented to keep TimeSeries coverage checks visibly grouped with
their checked series operand.

- Extended `meta.workflow.check-coverage.englang` from `check coverage` to
  `check coverage <series>`.
- Scoped dotted TimeSeries operands such as `measured.T_zone` as property
  references inside the phrase.
- Added grammar fixture and expectation coverage for
  `check coverage measured.T_zone`.

## Batch 175: TimeSeries Alignment Phrase Highlighting

Status: implemented to keep explicit TimeSeries alignment and resampling hooks
readable as workflow phrases.

- Added `meta.workflow.align-series.englang` for
  `align <series> with <series>`.
- Added `meta.workflow.resample-series.englang` for
  `resample <series> to <series>`.
- Scoped both source and target series operands as property references and
  pinned grammar expectations for dotted TimeSeries operands.

## Batch 176: Report Summary Phrase Highlighting

Status: implemented to keep report summary commands readable as a single
statistics workflow phrase instead of disconnected report keywords and builtins.

- Added `meta.workflow.summarize-series.englang` for
  `summarize <series> by [...]`.
- Scoped the summarized series operand as a property reference and `by` as a
  word operator.
- Kept statistic names such as `mean`, `time_weighted_mean`, `p90`, and `p95`
  on built-in function scopes inside the summary list.

## Batch 177: Plot Distribution Phrase Highlighting

Status: implemented to keep uncertainty distribution plots readable as a
single report workflow phrase.

- Added `meta.workflow.plot-distribution.englang` for
  `plot distribution(<distribution>)`.
- Kept `plot` and `distribution` on report keyword scopes while scoping the
  plotted distribution operand as a property reference.
- Added grammar expectations against the uncertainty/report fixture so the
  report plot command stays covered with the summary command.

## Batch 178: TimeSeries Integrate Phrase Highlighting

Status: implemented to make common TimeSeries integration forms read as native
workflow phrases in VS Code fallback highlighting.

- Added `meta.workflow.integrate-call.englang` for
  `integrate(<series>, over=<axis>)`.
- Added `meta.workflow.integrate-series.englang` for
  `integrate <series> over <axis>`.
- Added grammar fixture coverage for both function-style and command-style
  integration forms next to the existing TimeSeries fixture.

## Batch 179: TimeSeries Statistic Phrase Highlighting

Status: implemented to keep common TimeSeries statistic calls visibly tied to
their series operand and axis.

- Added `meta.workflow.stat-axis-call.englang` for
  `mean(<series>, axis=<axis>)`, `max(<series>, axis=<axis>)`, and related
  axis statistic calls.
- Added `meta.workflow.stat-series.englang` for command-style statistic phrases
  such as `mean <series> over <axis>`.
- Added fixture expectations for function-style and command-style statistic
  forms used by workflow 03 and the public TimeSeries syntax docs.

## Batch 180: Report Show And Plot Phrase Highlighting

Status: implemented to make the common report block output lines read as
complete report actions in first-render VS Code highlighting.

- Added `meta.workflow.plot-series.englang` for `plot <series> over <axis>`.
- Added `meta.workflow.show-report.englang` for `show <value>` report entries,
  including dotted values such as `coverage.status`.
- Added report fixture expectations so workflow 01/02/03-style `show` rows and
  workflow 03-style TimeSeries plots stay covered.

## Batch 181: Native Model Call Phrase Highlighting

Status: implemented to keep workflow 02's native model-building calls readable
as model workflow actions instead of isolated builtin names.

- Added `meta.workflow.regression-table.englang` for
  `regression_table(<table>, target=..., features=..., ...)`.
- Scoped model option names such as `target` and `features` as parameter
  properties inside the regression call.
- Added `meta.workflow.model-summary-call.englang` for `evaluate(<model>)`,
  `model_card(<model>)`, and related single-model summary calls.

## Batch 182: Runtime Message Phrase Highlighting

Status: implemented to keep direct CLI/debug output and structured runtime log
messages visibly grouped as side-effecting workflow statements.

- Added `meta.workflow.print-message.englang` for `print "..."` lines.
- Added `meta.workflow.log-message.englang` for `log <level> "..."` lines.
- Scoped `debug`, `info`, `warn`, and `error` log levels as language constants
  while preserving string interpolation scopes inside message strings.

## Batch 183: Distribution Call Phrase Highlighting

Status: implemented to keep sampling ranges and uncertainty distributions
readable as value-distribution calls in VS Code fallback highlighting.

- Added `meta.workflow.distribution-call.englang` for `uniform(...)`,
  `normal(...)`, `measured(...)`, and `interval(...)`.
- Scoped distribution option keys such as `mean`, `std`, `error`, and
  `samples` as parameter properties inside the call.
- Added grammar expectations for workflow 02 sampling ranges and workflow 03
  uncertainty distribution calls.

## Batch 184: Where Block Highlighting

Status: implemented to make `where { ... }` condition blocks render like other
first-class EngLang blocks in VS Code fallback highlighting.

- Added `where` to the TextMate block opener scope alongside `args`, `with`,
  `report`, and related block keywords.
- Added grammar fixture coverage for a table `filter` followed by a `where`
  condition block, matching workflow 01/02 and command-style examples.

## Batch 185: VS Code Block Indentation Rules

Status: implemented to improve editing ergonomics for EngLang block syntax in
the local VS Code extension.

- Added VS Code language-configuration indentation rules so lines ending in
  `{` increase indentation and standalone `}` decreases indentation.
- Extended `ide-check` to require the indentation contract alongside the
  existing `#` comment and `///` continuation checks.
- Documented `language-configuration.json` as an editor source of truth.

## Batch 186: Summary CSV Field Phrase Highlighting

Status: implemented to make durable summary CSV field declarations readable as
artifact field rows instead of disconnected identifiers and keywords.

- Added `meta.workflow.summary-field.englang` for
  `<value> as <unit> with "<format>"` rows inside summary export blocks.
- Scoped the exported value as a property, `as`/`with` as word operators, and
  the display unit, including dimensionless `1`, as a unit token.
- Added grammar expectations for the side-effect/export fixture.

## Batch 187: Validation Phrase Highlighting

Status: implemented to make validation and test statements read as review
checks instead of isolated keywords inside ordinary expressions.

- Added `meta.workflow.validation.englang` for `validate`, `assert`, and
  `golden ... matches ...` lines.
- Kept `matches` and `within` scoped as validation keywords inside validation
  phrases.
- Added grammar expectations for assertion, golden-file, and top-level
  validation lines.

## Batch 188: Status Condition Highlighting

Status: implemented to make `on { status == ... }` checks readable as status
conditions instead of a plain identifier plus a generic comparison.

- Added `meta.workflow.status-condition.englang` for `status == <state>` and
  `status != <state>` lines.
- Scoped `status` as an option/property, the comparison as an operator, and
  the lifecycle state as a language constant.
- Added grammar expectations for the report/solver fixture's `on` block.

## Batch 189: Method Self And Return Highlighting

Status: implemented to make class method bodies and function returns less
visually flat in fallback highlighting.

- Added `variable.language.self.englang` for `self` references in class
  methods, keeping member properties such as `.name` distinct.
- Added `meta.workflow.return-statement.englang` so `return <value>` lines
  highlight as a full statement instead of only a lone keyword.
- Added grammar expectations for `self` and `return Q` in the declaration
  fixture.

## Batch 190: Typed Binding Declaration Highlighting

Status: implemented to keep typed value declarations visually distinct from
schema/class field declarations.

- Added `meta.declaration.typed-binding.englang` for `name: Type = ...`
  declarations.
- Scoped typed binding names as `variable.other.definition.englang` while
  leaving `name:` field declarations on the existing field scope.
- Added grammar expectations for URL/secret typed bindings and a TimeSeries
  typed binding.

## Batch 191: Function Parameter Highlighting

Status: implemented to make function and method signatures readable in the
fallback grammar when semantic tokens have not arrived yet.

- Added `meta.declaration.parameter.englang` for function/method parameter
  declaration fragments.
- Scoped parameter names as `variable.parameter.function.englang`, with the
  declared parameter type kept on `support.type.englang`.
- Added VS Code semantic fallback mappings for `parameter.declaration` and
  quantity-bearing parameters.
- Added grammar expectations for `m_dot` and `dT` in the declaration fixture.

## Batch 192: User Function Call Highlighting

Status: implemented to make user-defined function calls visible before
semantic tokens resolve symbols.

- Added `entity.name.function.call.englang` for identifiers followed by `(`.
- Kept built-in helper scopes earlier in the grammar so public built-ins such
  as `file(...)`, `uniform(...)`, and `integrate(...)` keep their existing
  highlighting.
- Added grammar fixture coverage for `coil_heat(...)`.

## Batch 193: Function Scoped Reference Semantic Tokens

Status: implemented to make function bodies stay role-aware after declaration
highlighting.

- Added compiler-backed semantic tokens for function parameter references in
  function bodies, not just parameter declarations.
- Added compiler-backed semantic tokens for function-local references such as
  `return Q`, preserving local declaration tokens.
- Added LSP regression coverage so declaration tokens keep `declaration` while
  body references are emitted as separate scoped tokens.

## Batch 194: Table Workflow Operand Semantic Tokens

Status: implemented to make native table workflow sources and columns visible
as workflow-step references in semantic highlighting.

- Added `workflowStep` semantic modifiers to sample and table-transform result
  bindings.
- Added semantic tokens for table transform source tables, secondary join
  tables, selected/sorted/derived columns, predicate columns, and join keys.
- Added VS Code fallback mapping for `variable.workflowStep` so table workflow
  bindings and source operands are theme-compatible.

## Batch 195: Model Workflow Operand Semantic Tokens

Status: implemented to make native model workflow calls show their input and
feature roles, not just the model result binding.

- Added compiler-backed semantic tokens for ML/model source operands such as
  `evaluate(surrogate)`, `model_card(surrogate)`, and
  `predict surrogate using designs`.
- Added semantic tokens for `regression_table` target and feature column
  operands.
- Added LSP regression coverage so model declarations and repeated model/table
  references are counted as role-aware semantic tokens.

## Batch 196: Legacy Seed Status Alias Cleanup

Status: implemented to remove a stale module-status alias after the registry
moved to native workflow support wording.

- Removed the unused legacy seed-status alias from compiler module-status
  labeling.
- Removed the same alias from Native IDE and VS Code module-status display
  helpers.
- Kept `native_preview` rendering as the user-facing `Native workflow support`
  status.

## Batch 197: VS Code Problems Source Setting

Status: implemented to remove implementation-facing backend wording from the
primary VS Code linting configuration.

- Added `englang.problemsSource` with user-facing `file` and `live` values for
  choosing how the Problems panel updates.
- Kept `englang.diagnosticsBackend` as a deprecated compatibility alias so
  existing workspaces that set the old values continue to work.
- Updated extension output, README, and user IDE guide wording so users see
  file/live checks instead of backend implementation names.
- Extended `ide-check` contract coverage so the new setting cannot disappear
  and legacy wording does not return to the primary user path.

## Batch 198: Native HTTP Request Method Boundaries

Status: implemented to align the public HTTP request vocabulary with native
network boundary analysis and editor highlighting.

- Generalized compiler network request analysis from `http get` only to
  `http get/post/put/patch/head/request/fetch`.
- Kept the offline fixture/reproducibility policy unchanged while recording
  the actual request method in review, run-plan, run-log, result, and output
  manifest artifacts.
- Updated LSP semantic tokens, document symbols, and with-block completion
  owner detection so non-GET HTTP requests keep external-boundary colors and
  network options.
- Added compiler, runtime, and LSP regressions for non-GET request methods.

## Batch 199: Native Standard Text Writer

Status: implemented to move workflow 01 standard-file generation out of
string-shaped `write text` and into a native table artifact writer.

- Added `write standard_text <table>` with `with { output = ... }` support,
  table-only compiler validation, output-path diagnostics, and generated-output
  path policy checks.
- Implemented deterministic runtime table-text materialization with schema,
  row-count, column, source-hash, and TSV body metadata; output manifest records
  it as `standard_file` by default.
- Updated workflow 01 to write `standard_weather_file.txt` through
  `write standard_text weather` while keeping Python/external process count at
  zero.
- Added TextMate grammar, LSP completion/semantic token, compiler, runtime,
  workflow-doc, and stdlib registry coverage for the new public writer.

## Batch 200: Workflow Option Highlighting Consistency

Status: implemented to reduce VS Code completion/highlighting gaps for public
workflow `with` options.

- Added missing LSP workflow-option completions for implemented or contextual
  options: `transaction`, `epochs`, and process `cache_ttl`.
- Made with-option semantic token modifiers owner-aware so DB, model, sample,
  case, template, report, solver, cache, and external-boundary options get
  consistent semantic coloring.
- Updated DB write, process, and model-training with-block completion tests, plus
  semantic token coverage for DB transaction/key, model epochs, generated output,
  case materialization, and report plot options.
- Regenerated VS Code editor metadata and TextMate grammar after adding
  `cache_ttl` to the grammar option vocabulary.

## Batch 201: Workflow DB Target Path Resolution

Status: implemented to make workflow 02's SQLite output argument real instead of
display-only.

- Updated workflow 02 so `args.database_target` feeds the SQLite connection
  path and both DB writes record explicit `transaction = commit`.
- Fixed runtime path evaluation so `file(args.<name>)` and `dir(args.<name>)`
  resolve the arg value before output and DB manifest paths are materialized.
- Added runtime regression coverage for SQLite connections using an args-backed
  path and verified generated manifests no longer use the literal
  `args.database_target`.
- Cleaned workflow 02 expected docs to reflect eight generated case inputs and
  the args-backed SQLite boundary.

## Batch 202: Live HTTP Runtime Boundary

Status: implemented for native live `http://` GET/download execution while
preserving pinned fixture/cache workflows.

- Allowed fixture-less `response.body` JSON sources to compile as runtime-bound
  sources and resolve once the runtime materializes the HTTP response body.
- Added runtime live `http://` request/download execution with retry, timeout,
  body-size limit, SHA-256 verification, cache hit replay, and
  review/run-log/output manifest integration.
- Added regression coverage for live HTTP response-body JSON promotion and
  cache replay without Python or `run command`.
- Initially kept live `https://` behind an explicit local-build TLS diagnostic;
  Batch 295 replaces that placeholder with native TLS-backed HTTP(S) execution.

## Batch 203: Live HTTP Hash Quick Fix

Status: implemented for VS Code/LSP linter quick-fix parity between pinned
fixture and live HTTP hash mismatch diagnostics.

- Extended `E-NET-HASH-MISMATCH` quick-fix parsing so `expected_sha256` can be
  updated from both fixture SHA-256 diagnostics and live HTTP `observed` hash
  diagnostics.
- Added LSP stdio regression coverage for the live HTTP observed-hash message
  shape while keeping the existing fixture-backed quick fix.

## Batch 204: Stdlib Module Definition Navigation

Status: implemented for LSP-backed go-to-definition on bundled stdlib module
imports.

- Routed `textDocument/definition` and `--definition-stdin` requests on
  `use eng.<module>` symbols to `stdlib/eng/<module>.eng` when a module source
  file exists.
- Kept a registry fallback to `stdlib/eng/modules.toml` for modules that are
  documented in the registry but do not have a dedicated `.eng` source file.
- Added an LSP stdio regression test for `use eng.net` navigation to the
  bundled `stdlib/eng/net.eng` module declaration.

## Batch 205: LSP Workspace Symbol Search

Status: implemented for persistent LSP clients that need workspace-wide symbol
lookup.

- Advertised `workspaceSymbolProvider` from the stdio LSP server.
- Added `workspace/symbol` handling over open documents plus `.eng` files under
  initialized workspace roots, with bounded scanning and skipped generated/tool
  directories.
- Added an LSP stdio regression test that finds an unopened `.eng` file's
  schema symbol through `rootUri` workspace search.

## Batch 206: VS Code Workspace Symbol Bridge

Status: implemented for VS Code users invoking workspace-wide symbol search.

- Added `eng-lsp --workspace-symbols <workspace-root> [query]` so short-bridge
  editor clients can reuse the same bounded `.eng` workspace symbol search as
  persistent LSP clients.
- Registered a VS Code `WorkspaceSymbolProvider` that searches each open
  workspace folder and converts LSP workspace symbols into VS Code symbol
  results.
- Extended `ide-check` contract coverage and LSP stdio tests so the bridge,
  provider wiring, and CLI command stay present.

## Batch 207: Model Split Option Completion Parity

Status: implemented after comparing TextMate option coloring with LSP editor
metadata.

- Added `split` to the LSP workflow option completion registry so model
  evaluation and leakage-lint contexts no longer color the option without also
  offering it through completion.
- Added position-aware with-block completion coverage for `evaluate(model)` so
  `split`, cache, and cache-key options stay available from the editor.
- Extended `ide-check` metadata guards so generated VS Code completion seed
  output cannot drop `split` while the grammar still highlights it.

## Batch 208: Scoped Workflow Option Highlighting

Status: implemented to reduce VS Code option-coloring drift and false-positive
workflow option scopes.

- Scoped TextMate workflow option coloring to `with { ... }` blocks so ordinary
  top-level bindings such as HTTP response field names do not get option-key
  fallback colors.
- Split function named arguments such as `std=`, `samples=`, `scale=`, and
  `offset=` into a function-parameter scope instead of treating them as workflow
  options.
- Aligned the workflow option regex with the LSP completion registry, removed
  unsupported HTTP response-field/body labels from option completions, and added
  compiler-known solver/display options such as `variable_scale`,
  `display_unit`, `backend`, and `consistency_tolerance`.
- Added a reverse grammar regression guard so TextMate cannot highlight a
  workflow option label unless the LSP completion registry exposes the same
  label.

## Batch 209: Native HTTP Request Body Option

Status: implemented to close a visible API gap for non-GET network requests.

- Added compiler/runtime support for `http post`, `http put`, and `http patch`
  request bodies through `with { body = ... }`.
- Live `http://` requests now send the native body value and record
  `body_sha256` in network boundary metadata instead of treating `body` as a
  query parameter or unsupported editor-only option.
- Reintroduced `body` in LSP completions and scoped TextMate option coloring
  now that the compiler/runtime path accepts it.
- Added compiler/runtime regressions for body lowering, body cache identity,
  live POST body transmission, and body hash reporting.

## Batch 210: Plot Unit Axis Completion Accuracy

Status: implemented to remove an invalid IDE suggestion from plot workflows.

- Replaced the plot `with { ... }` completion for invalid `unit =` with the
  compiler-supported `unit y =` and `unit x =` axis options.
- Kept the TextMate `unit y =`/`unit x =` special scope while removing `unit =`
  from the generic workflow option highlighter.
- Taught assigned-option tracking to recognize spaced unit-axis keys, so an
  existing `unit y = ...` no longer reappears as a duplicate completion.

## Batch 211: Native Workflow Snippet Starters

Status: implemented to make VS Code starter snippets match the native workflow
surface used by the shipped examples.

- Added snippets for native `http get`, `http post` bodies, deterministic
  `sample lhs`, case materialization/template application, regression
  prediction tables, SQLite table writes, and `write standard_text` artifacts.
- Updated the plot snippet to show compiler-supported `unit y =` axis options
  instead of leaving axis configuration implicit.
- Extended the VS Code extension contract check so these native workflow
  snippet starters and their key tokens are guarded by `ide-check`.

## Batch 212: Behavior Wrapper Typed Output Contracts

Status: implemented to replace a behavior-node seed placeholder with static
typed contract data that the compiler/report already knows.

- Static report behavior nodes now derive predictor and external adapter output
  quantity/unit contracts from their resolved input signal, matching the
  deterministic identity-wrapper runtime behavior.
- Runtime behavior graph integration now labels those output contracts with
  runtime wording instead of `*_seed` wording.
- Extended report, CLI smoke, and native IDE smoke regressions so predictor and
  external behavior nodes must expose typed output contracts.

## Batch 213: Plot Unit Option Quick Fix

Status: implemented to reduce migration friction after removing the invalid
plot `unit =` option from completions/highlighting.

- Added an LSP-owned quick fix for `E-WITH-OPTION-001` when the unknown option
  is exactly `unit = ...`, replacing the key with the compiler-supported
  `unit y = ...` form.
- Mirrored the same quick fix in the VS Code local fallback provider for cases
  where LSP code actions are unavailable.
- Extended LSP stdio code-action regressions and the VS Code extension
  contract so this quick fix remains covered.

## Batch 214: Native Workflow Semantic Token Color Parity

Status: implemented to make compiler-backed semantic highlighting closer to
the TextMate grammar for native workflow phrases.

- Marked native workflow keywords such as `read`, table transforms,
  `column`/`columns`, `results`, and model `using` with role-specific semantic
  modifiers instead of leaving them as generic keywords.
- Classified table helpers such as `filter`, `select`, `sort`, `derive`, and
  `require_one` as workflow-step built-ins, with context-aware table `join`
  handling that does not recolor path helper calls.
- Marked `Table[Case]` and `Table[CaseOutput]` bindings as workflow-step
  values, and extended LSP semantic-token regressions plus generated VS Code
  editor metadata.

## Batch 215: VS Code Model Keyword Scope Fallback

Status: implemented to keep VS Code theme fallback mapping aligned with the
new model keyword semantic-token combinations.

- Added a `keyword.model` semantic token scope mapping so model connective
  tokens such as `using` can inherit the same rich fallback scopes as model
  helper functions when semantic highlighting is enabled.
- Extended the VS Code extension contract so future model keyword semantic
  tokens cannot ship without a corresponding fallback scope mapping.

## Batch 216: Semantic Scope Coverage Guard

Status: implemented after fixture-based semantic-token coverage found several
VS Code fallback scope gaps.

- Added an `eng_lsp` regression test that snapshots the VS Code grammar
  fixtures and verifies every emitted custom semantic modifier pair has a
  corresponding `semanticTokenScopes` fallback mapping in the extension
  package.
- Filled missing mappings for quantity/type tokens, axis tokens,
  property-level side-effect/external/solver tokens, and keyword/class/property
  review-risk tokens.
- Strengthened `dev.bat lsp-check` so the full `eng_lsp` test suite, including
  this cross-editor scope coverage guard, runs before LSP smoke checks.

## Batch 217: Editor User Wording Cleanup

Status: implemented after reviewing VS Code and Native IDE first-user docs for
internal editor-service wording.

- Reworded the VS Code extension README around live checks, hover, completion,
  formatting, and go-to-definition so the public path explains user behavior
  instead of backend process shape.
- Reworded the Native IDE how-to VS Code section so it describes shared
  compiler-backed editor data without presenting the LSP/snapshot status as a
  user-facing limitation.
- Added an `ide-check` guard for the most confusing internal editor-service
  phrases in user-facing editor docs.

## Batch 218: Native IDE Highlight Panel Wording

Status: implemented after finding semantic-token implementation labels in the
Native IDE Highlight panel.

- Renamed Highlight panel badges, filters, section titles, table headings, and
  empty states from semantic-token/type/modifier wording to highlight
  categories and details.
- Renamed the advanced raw data toggle from `Raw semantic token JSON` to `Raw
  highlight data`.
- Extended `ide-check` so the most confusing semantic-token UI phrases cannot
  reappear in the Native IDE.

## Batch 219: VS Code Highlight Inspection Wording

Status: implemented after reviewing VS Code setting descriptions and the
Inspect Highlight Tokens output.

- Reworded `englang.lspPath` and semantic highlighting setting descriptions so
  they describe live editor features and role-aware colors instead of
  editor-service or semantic-token internals.
- Added user-facing `highlight_*` fields to the Inspect Highlight Tokens JSON
  while keeping the existing semantic-token keys for compatibility.
- Reworded the missing-data warning and README description around highlight
  inspection, and extended `ide-check` to guard the new public wording.

## Batch 220: Current Architecture Seed Wording Cleanup

Status: implemented after auditing current architecture docs for stale
implementation-seed wording.

- Replaced `native VM seed`, `bytecode VM seed`, and unit-registry seed wording
  with current native runtime and registry terms.
- Updated runtime artifact examples from stale `sampled_seed` and
  `trained_seed` statuses to current `uncertainty_attached` and
  `trained_linear` artifact vocabulary.
- Reworded current data-boundary docs from missing policy seeds to
  missing-value policies.

## Batch 221: Hide Deprecated VS Code Diagnostics Setting

Status: implemented after reviewing VS Code Settings exposure for internal
backend names.

- Removed deprecated `englang.diagnosticsBackend` from the VS Code settings
  contribution so new users only see `englang.problemsSource` with `file` and
  `live` values.
- Kept the extension's legacy `diagnosticsBackend` read path so older
  workspaces that already have `eng-cli` or `lsp-snapshot` in `settings.json`
  continue to behave correctly.
- Updated the VS Code extension contract so the deprecated setting stays
  code-compatible but is not re-exposed in the Settings UI.

## Batch 222: Native IDE Advanced Data Wording

Status: implemented after reviewing Native IDE empty states and advanced data
toggles for raw JSON/artifact wording.

- Reworded Quality, Kernel Plan, Workflow, Effects, and Network/Cache empty
  states from artifact-data phrasing to user task records/results.
- Renamed closed raw JSON toggles across review, quality, kernel, workflow
  node, effects, network/cache, DB, model, and case panels to `Advanced ... data`.
- Reworded the user guide `eng-lsp.exe --smoke` paragraph away from
  editor-service snapshot terminology and extended `ide-check` to guard the
  old UI labels.

## Batch 223: VS Code Live Editor Output Wording

Status: implemented after reviewing VS Code Output panel messages emitted by
live editor checks, completion, and definition lookups.

- Reworded live-buffer check failures from LSP snapshot phrasing to `Live
  editor check failed`.
- Reworded completion and definition subprocess failures to task-oriented
  lookup/data messages.
- Extended the VS Code extension contract so old snapshot-worded Output panel
  messages cannot return while the internal CLI bridge names remain available
  for compatibility.

## Batch 224: Package And Status Wording Cleanup

Status: implemented after reviewing user guide, package guide text, asset
inventory text, and current status docs for stale implementation wording.

- Reworded package guide text from editor-service and language-seed phrasing
  to editor tooling checks and standard library source files.
- Reworded current status docs from implementation-seed and smoke/snapshot
  phrasing to implementation tracks and editor-request checks.
- Extended `ide-check` so the editor documentation wording guard also covers
  current status docs and blocks stale implementation wording there.

## Batch 225: String Interpolation Scope Coverage

Status: implemented after checking TextMate string interpolation coverage
against the syntax-highlighting TODO.

- Added TextMate scopes for double-quoted string delimiters so themes can color
  string boundaries separately from string contents.
- Pinned interpolation braces and format separators in the grammar smoke
  expectations alongside interpolation variables, precision, and unit-format
  scopes.
- Regenerated the packaged TextMate grammar from the source grammar.

## Batch 226: VS Code Dotted Symbol Word Pattern

Status: implemented after reviewing VS Code language configuration for editor
selection/navigation ergonomics.

- Added a VS Code `wordPattern` so dotted EngLang symbols such as
  `args.input`, `sensor.T_supply`, and `eng.net` are treated as single word
  units by editor actions.
- Extended `ide-check` so the language configuration must keep dotted symbol
  word selection coverage.

## Batch 227: Native Workflow Output Wording Guard

Status: implemented after rechecking workflow 01/02/03 sources and expected
docs for stale Python/process assumptions.

- Reworded workflow 02's expected output-manifest summary so native model and
  prediction records are not described as files produced by an external
  process.
- Extended `workflows-test` to scan workflow public docs for that stale
  external-process output phrase, alongside the existing source guards that
  reject Python markers, `run command`, legacy `select_first_row(...)`, and
  nonzero process execution.

## Batch 228: Advanced Editor Metadata CLI Wording

Status: implemented after reviewing public CLI reference docs for internal
snapshot-first wording.

- Renamed the CLI index entry from `LSP snapshot` to `Advanced editor metadata
  JSON`.
- Reframed the snapshot reference as a maintainer/editor-tooling contract, not
  a first-user command page.
- Reworded the `eng-lsp.exe` CLI spec from snapshot-path phrasing to advanced
  editor metadata extraction while preserving the real `--snapshot` command and
  `eng-lsp-snapshot-v1` format names.

## Batch 229: Review Fingerprint UI Wording

Status: implemented after checking VS Code and Native IDE review panels for
internal ReviewDocument field labels.

- Renamed the visible `Semantic Hash` section in the VS Code review panel to
  `Review Fingerprint`.
- Renamed the same Native IDE Review panel label to `Review Fingerprint`.
- Extended `ide-check` so both editor surfaces keep the user-facing label and
  do not reintroduce the internal semantic-hash wording.

## Batch 230: Current Status Editor Wording

Status: implemented after checking current status, tracks, and Native IDE
how-to docs for stale editor-service and smoke/snapshot wording.

- Reworded `docs/current/status.md` so packaged editor tooling is described as
  smoke checks plus metadata JSON, not an LSP smoke/snapshot binary.
- Renamed the IDE track heading and status detail from `IDE / LSP` and
  `LSP smoke/snapshot tooling` to editor tooling and metadata smoke checks.
- Reworded the Native IDE guide roadmap from persistent LSP integration to
  long-running editor integration.
- Extended `ide-check` editor-doc wording guards to cover `status.md` and
  `tracks.md`.

## Batch 231: Generic Type TextMate Scopes

Status: implemented after reviewing generic type highlighting for class/object
and workflow artifact declarations.

- Added a `meta.type.generic.englang` TextMate scope for bracketed generic
  type expressions such as `Table[T]`, `Optional[DirectoryPath]`, and
  `TimeSeries[Time]`.
- Added a `variable.parameter.type.englang` scope for generic type arguments so
  themes can distinguish container types from inner type parameters.
- Pinned grammar expectations for the public declaration fixture and documented
  the new scopes in the editor token-scope contract.

## Batch 232: Generic Type Completion Scope Guard

Status: implemented after checking how generic public type completions can drift
from TextMate fallback highlighting.

- Strengthened the VS Code grammar smoke harness so every public generic type
  label exported by LSP completion metadata must match
  `meta.type.generic.englang`.
- Kept the existing base-type guard for `support.type.englang`, while deriving
  it from the same completion label list as the generic guard.

## Batch 233: Generic Type Semantic Token Overlay

Status: implemented after finding that LSP lexical semantic token scanning used
full generic completion labels while source scanning works word-by-word.

- Changed the LSP semantic scanner to derive public type base names from generic
  completion labels, so `Secret`, `Table`, `Optional`, and `TimeSeries` receive
  type semantic tokens in source.
- Added bracket-aware generic type scanning so inner type arguments such as `T`
  in `Table[T]` receive type semantic tokens without globally coloring every
  standalone `T`.
- Added VS Code semantic fallback mapping for the broad `type` selector and
  connected it to generic TextMate scopes.
- Extended editor contract checks so the broad type semantic fallback mapping
  remains present.

## Batch 234: Generic Parameter Signature Highlighting

Status: implemented after reviewing function and method parameter declaration
captures for generic type syntax.

- Split TextMate parameter declaration type captures so `Table[T]` in a
  function signature colors the container type, brackets, and inner type
  argument separately.
- Added a grammar fixture function with a generic table parameter and pinned
  the function name, parameter name, container type, and type argument scopes.

## Batch 235: Builtin Call Scope Guard

Status: implemented after finding that the generic user-function call pattern
could still match public builtin helpers before the fallback builtin pattern in
some TextMate traversal paths.

- Excluded public workflow builtins such as `file(...)`, `normal(...)`,
  `mean(...)`, and `integrate(...)` from the generic user-function call pattern.
- Strengthened the VS Code grammar smoke harness so builtin helper labels from
  the LSP registry cannot be captured as `entity.name.function.call.englang`.

## Batch 236: Confidence Band Option Quick Fix

Status: implemented after reviewing `E-WITH-OPTION-001` quick fixes for plot
and report option naming mistakes.

- Added an LSP-owned quick fix that renames `confidence = ...` to
  `confidence_band = ...` for unknown with-option diagnostics.
- Mirrored the same rename in the VS Code local quick-fix fallback.
- Extended stdio and `--code-actions-stdin` quick-fix tests so the repair stays
  available for persistent and short-lived editor flows.
- Extended the VS Code extension contract so the local fallback keeps the
  confidence-band repair alongside the existing `unit =` to `unit y =` repair.

## Batch 237: Workflow Completion Wording Cleanup

Status: implemented after reviewing public workflow completion details for
implementation-oriented module wording.

- Reworded table, case, model, fixture, and `require_one` option completion
  details so the editor explains the user action instead of exposing helper
  implementation names.
- Regenerated VS Code editor metadata so completion fallback text matches the
  LSP source of truth.
- Extended LSP completion tests so `require_one`, `regression_table`, `predict`,
  and `fixture` details stay action-oriented.

## Batch 238: Reference Skeleton Cleanup

Status: implemented after auditing public reference docs for placeholder pages.

- Replaced language reference skeleton pages for types, units, schemas, report
  language, and diagnostics with short current lookup material and links to the
  detailed source-of-truth pages.
- Replaced the diagnostics reference skeleton with a stable index and diagnostic
  wording contract.
- Renamed the language index section from planned skeletons to focused lookup
  pages so public docs no longer advertise unfinished placeholders.

## Batch 239: SQLite Transaction Value Highlighting

Status: implemented after checking VS Code snippets against TextMate and LSP
keyword coverage.

- Added `commit` and `rollback` to the LSP keyword/completion vocabulary with
  DB semantic-token modifiers.
- Added the same values to the TextMate constant fallback so
  `transaction = commit` and `transaction = rollback` are colored consistently
  in VS Code before semantic tokens arrive.
- Extended grammar fixtures and semantic-token tests to cover both transaction
  values.

## Batch 240: Operator Keyword Semantic Parity

Status: implemented after comparing TextMate workflow/operator keywords against
the LSP keyword vocabulary.

- Added `else`, `of`, and `vs` to the LSP keyword/completion vocabulary so
  semantic highlighting no longer falls behind TextMate fallback coloring.
- Extended semantic-token tests for conditional, typed TimeSeries, and plot
  comparison phrases that already had TextMate coverage.
- Regenerated editor completion metadata so VS Code and Native IDE completion
  fallback data includes the same keyword surface.

## Batch 241: TextMate Keyword Completion Guard

Status: implemented after finding `model`, `output`, and `on` still colored by
TextMate fallback but absent from the LSP keyword/completion vocabulary.

- Added `model`, `output`, and `on` to the LSP keyword/completion vocabulary so
  workflow model phrases, system output declarations, and join predicate blocks
  receive consistent semantic coloring and completion fallback.
- Extended semantic-token tests with actual `output` and `on { ... }` source
  examples instead of only checking registry membership.
- Added an LSP regression test that reads the VS Code TextMate grammar and
  fails when word-like `keyword.*` fallback scopes are missing from LSP keyword
  completions.
- Preserved the more specific `output` workflow-option completion detail when
  the same label is also present as a declaration keyword.

## Batch 242: Behavior Preview Status Display Labels

Status: implemented after auditing internal component behavior artifacts for
raw pending-integration status strings leaking into user-facing report and IDE
tables.

- Kept report-spec JSON contract statuses stable, but mapped component behavior
  and solver-preview HTML cells to readable labels such as "Predictor contract
  not connected to this language-level solve".
- Applied the same display mapping in the Native IDE assembly and component
  behavior inspectors.
- Updated smoke expectations so report HTML verifies readable labels while
  raw contract status remains in JSON artifacts.

## Batch 243: State-Space Type Highlighting Parity

Status: implemented after comparing advanced solver examples against the
VS Code/LSP public type vocabulary.

- Added state-space declaration keywords `states`, `inputs`, `outputs`, and
  `operator` to LSP completion and solver semantic-token classification.
- Added public editor completions and TextMate fallback scopes for
  `StateVector[T]`, `InputVector[T]`, `OutputVector[T]`, `Derivative[T]`,
  `LinearOperator[From -> To]`, plus report/plot file path types.
- Extended semantic-token scanning so nested type expressions such as
  `LinearOperator[RoomState -> Derivative[RoomState]]` color their inner type
  identifiers instead of only the outer base name.
- Added VS Code grammar fixture coverage for state-space declarations and
  generic solver type names.

## Batch 244: Public Preview And Fixture Wording Cleanup

Status: implemented after scanning public README and scope documents for
product-facing `preview`, `seed`, and generic `fixture` wording.

- Renamed the VS Code extension README heading and opening sentence so the
  extension is described as supported editor tooling, not a preview object.
- Reworded the root README's solver-heavy repository note from smoke fixtures
  to advanced/internal validation examples.
- Replaced public scope references to implementation seeds and generic
  fixtures with implementation tracks, validation examples, or narrower test
  discovery wording.

## Batch 245: Network Boundary Wording Cleanup

Status: implemented after reviewing public network/cache docs for fixture-first
wording that could obscure the pinned offline response contract.

- Reworded side-effect policy and stdlib module descriptions from
  offline/fixture phrasing to pinned offline/cache HTTP boundary records.
- Updated the `E-NET-UNPINNED-REPRO` CLI summary to say pinned response file
  instead of the lower-level fixture term.
- Replaced remaining public artifact/language references to internal fixtures
  with internal examples where no `fixture = ...` option was being named.

## Batch 246: Sampling Alias Highlighting Parity

Status: implemented after checking sampling workflow aliases that were accepted
by the compiler but not fully aligned in LSP/editor metadata.

- Added `latin-hypercube` to LSP workflow builtin completions alongside
  `latin_hypercube`.
- Extended semantic token scanning so the hyphenated sampling alias is colored
  as one default-library workflow function instead of being split by the
  identifier scanner.
- Updated TextMate builtin fallback, generated editor metadata, and grammar
  smoke expectations for the alias.

## Batch 247: Typed SQLite Target Argument

Status: implemented after reviewing workflow 02's public API surface for path
arguments that were still exposed as plain strings.

- Changed workflow 02's `database_target` argument from `String` to `FilePath`
  and opened SQLite with `open sqlite args.database_target`.
- Updated runtime regression coverage so typed path arguments feed SQLite
  connection paths without wrapping the arg in `file(...)`.
- Kept output/review artifact paths stable while removing an unnecessary
  conversion from the visible workflow code.

## Batch 248: Native Workflow Claim Wording

Status: implemented after reviewing public workflow docs for weak or
implementation-oriented wording.

- Reworded the workflow examples README to state that workflows 01/02/03 run
  without Python or external processes.
- Replaced artifact reference wording about Jacobian sparsity placeholders with
  Jacobian sparsity metadata.

## Batch 249: Fill Missing Highlighting Parity

Status: implemented after comparing public TimeSeries fill syntax against the
editor vocabulary.

- Added `fill` and `fill missing` to LSP workflow builtin completions and
  semantic token modifiers.
- Added TextMate phrase coverage for `fill missing <table>.<column>` so the
  command no longer falls back to disconnected identifiers.
- Extended grammar fixture and editor metadata coverage for the public
  TimeSeries fill workflow.

## Batch 250: Schema Quality Semantic Tokens

Status: implemented after checking workflow 01/03 schema quality blocks
against the LSP semantic token overlay.

- Marked schema `constraints` and `missing` quality keywords with the
  validation semantic modifier.
- Added semantic validation coverage for constraint words such as `between` and
  `monotonic`, plus missing-policy tokens such as `interpolate`, `max_gap`, and
  `error`.
- Extended LSP snapshot coverage so schema quality blocks stay as colorful and
  meaningful as workflow validation lines.

## Batch 251: Zero-Process Run Output Wording

Status: implemented after workflow smoke output still printed an external
process label for native workflows with `process_count = 0`.

- Changed CLI artifact summaries to label zero-process runs as
  `process results (0 external processes)` instead of implying an external
  process ran.
- Kept the existing `external process results` label for workflows that do run
  `run command`.
- Updated the `eng run` reference output and added unit coverage for the
  process-result label selection.

## Batch 252: Native Surrogate Workflow Wording

Status: implemented after reviewing workflow 02 labels for wording that still
made the native surrogate example sound like it executed an external simulator.

- Reworded workflow 02 public titles from external-simulation-first wording to
  native surrogate wording while keeping the existing path stable.
- Clarified that external simulator adapters can feed the same contracts later,
  but the current executable workflow has zero external process adapters.
- Updated smoke failure text and expected artifact summaries to avoid
  external-process or opaque-tool implications.

## Batch 253: Public Seed Wording Cleanup

Status: implemented after scanning current public docs for seed wording that
did not describe deterministic sampling.

- Reworded TimeSeries axis provenance from an axis seed to an axis source.
- Reworded the completion philosophy rule from implementation seeds to
  implementation evidence.
- Left deterministic sampling `seed` wording unchanged where it is the public
  reproducibility API.

## Batch 254: Schema Quality TextMate Parity

Status: implemented after comparing schema quality blocks in workflows 01/03
against the immediate VS Code TextMate scopes.

- Split `constraints` and `missing` block openers out of the generic block
  scope and into the validation keyword scope.
- Added TextMate validation coverage for schema quality words such as
  `interpolate` and `monotonic` so pre-LSP coloring matches the semantic token
  intent more closely.
- Extended grammar fixtures and smoke expectations for schema quality blocks.

## Batch 255: Stdlib Reference Current-Scope Cleanup

Status: implemented after checking public docs for stale standard-library
index wording.

- Replaced the `docs/reference/stdlib/index.md` early/planned-only index with a
  current lookup page tied to `stdlib/eng/modules.toml`.
- Clarified that `docs/user/README.md` is contributor-facing source guidance
  and that `docs/user/index.md` is the user documentation home.
- Extended `docs-check` with a stdlib-reference wording guard so stale early
  index text and missing native workflow module references fail locally.

## Batch 256: Registry-Aware Stdlib Import Diagnostics

Status: implemented after finding that VS Code/LSP could navigate
`use eng.<module>` while compiler linting still treated the same lines as file
import errors.

- Changed compiler import resolution so registered `eng.*` stdlib module
  imports are handled through `stdlib/eng/modules.toml` instead of the file
  import resolver.
- Added warnings for planned/internal stdlib module imports and a specific
  unknown-module error for misspelled `eng.*` imports.
- Documented stdlib module import behavior in the functions/imports reference
  and CLI diagnostic code list.

## Batch 257: Stdlib Import Quick Fix

Status: implemented after adding registry-aware stdlib import diagnostics.

- Added an LSP quick fix for misspelled `eng.*` module imports that replaces
  close matches such as `eng.nte` with the registry-backed module name.
- Kept candidate lookup in `eng_lsp` through the compiler-owned module
  registry instead of adding a JavaScript module-name table.
- Extended VS Code/IDE contract checks and LSP stdio coverage for the new
  quick fix path.

## Batch 258: Stdlib Import Status Semantic Tokens

Status: implemented after turning `eng.*` module imports into registry-aware
diagnostics and quick fixes.

- Marked source-visible registered `eng.*` module imports as `namespace`
  semantic tokens with `defaultLibrary`, `declaration`, and `imported`.
- Added `planned` and `internal` modifiers for planned/internal stdlib imports
  such as `use eng.stats` and `use eng.system`.
- Added VS Code fallback mapping and contract coverage for `namespace.planned`
  so planned module imports remain visible even without semantic-theme support.

## Batch 259: VS Code Quick Fix Fallback Merge

Status: implemented after reviewing the VS Code linter quick-fix bridge.

- Changed the VS Code code action provider to merge LSP-owned quick fixes with
  local fallback quick fixes instead of hiding local fixes whenever any LSP
  action is available.
- Deduplicated merged quick fixes by title, kind, and edit fingerprint so LSP
  actions still stay first without showing duplicate repairs.
- Extended extension contract coverage and README wording so partial LSP bridge
  responses cannot silently remove JavaScript fallback repairs.

## Batch 260: Workflow 02 Native Wording Guard

Status: implemented after rechecking workflow 02 public wording against the
native source and zero-process smoke contract.

- Reworded workflow 02 docs from external-simulator-first phrasing to a native
  sampling, case, model, prediction, and DB workflow description.
- Kept the existing path stable while making future simulator adapters a
  layered possibility, not the current executable behavior.
- Extended `workflows-test` so public workflow docs cannot reintroduce stale
  external-process wording that makes the native workflow look Python/process
  backed.

## Batch 261: VS Code Code Action Provider Split

Status: implemented after the quick-fix merge path made code-action
orchestration nontrivial enough to own separately.

- Moved VS Code code-action orchestration from `extension.js` into
  `codeActionProvider.js`.
- Kept local quick-fix generation and LSP code-action conversion in their
  existing focused modules while the provider owns LSP-first fallback merging.
- Extended extension and portable-package contract checks so the split provider
  remains packaged and does not drift back into the entrypoint.

## Batch 262: VS Code Semantic Token Provider Split

Status: implemented while continuing to reduce `extension.js` ownership of
editor feature providers.

- Moved VS Code semantic-token provider orchestration into
  `semanticTokensProvider.js`.
- Kept low-level LSP semantic-token conversion in `lspSemanticTokens.js`, while
  the provider owns the VS Code setting check, snapshot request, cache update,
  and planned/internal decoration refresh.
- Extended extension and portable-package contract checks so the semantic-token
  provider remains packaged and does not drift back into the entrypoint.

## Batch 263: VS Code Formatting Provider Split

Status: implemented while continuing the VS Code entrypoint split.

- Moved VS Code document-formatting provider orchestration into
  `formattingProvider.js`.
- Kept the compiler/LSP stdin formatting request in `extension.js`, while the
  provider owns document filtering and the full-document `TextEdit` conversion.
- Extended extension and portable-package contract checks so formatting helpers
  remain packaged and do not drift back into the entrypoint.

## Batch 264: VS Code Folding Provider Split

Status: implemented while continuing the VS Code entrypoint split.

- Moved VS Code folding-range provider orchestration into
  `foldingRangeProvider.js`.
- Kept shared LSP kind conversion in `lspKinds.js`, with folding-specific range
  conversion owned by the provider module.
- Extended extension and portable-package contract checks so folding helpers
  remain packaged and do not drift back into the entrypoint.

## Batch 265: VS Code Navigation Provider Split

Status: implemented while continuing the VS Code entrypoint split.

- Moved VS Code document-symbol, workspace-symbol, and definition provider
  orchestration into `navigationProviders.js`.
- Kept live compiler/LSP process calls in `extension.js`, while the provider
  module owns cancellation-aware VS Code provider methods and shared snapshot
  cache handoff.
- Extended extension and portable-package contract checks so navigation
  providers stay packaged and keep reusing `lspNavigation.js`.

## Batch 266: VS Code Model Training Highlighting

Status: implemented while improving workflow phrase highlighting consistency.

- Added `meta.workflow.model-train-call.englang` for `train_test_split(...)`,
  `train_regression(...)`, `regression(...)`, and `mlp(...)` model-training
  calls.
- Expanded the sampling/model grammar fixture and token expectations so model
  training APIs get the same phrase-level TextMate coverage as prediction and
  model-card calls.
- Updated the editor token-scope contract so the new model-training scope is
  documented and checked with the rest of the workflow phrase scopes.

## Batch 267: VS Code Model Summary Option Highlighting

Status: implemented while tightening native model API phrase highlighting.

- Expanded `meta.workflow.model-summary-call.englang` from single-argument
  matches to full parenthesized calls so `evaluate(model, split=split)` remains
  highlighted as one model workflow action.
- Added grammar fixture and token expectations for option-bearing `evaluate`
  calls and `leakage_lint(...)`.
- Updated the token-scope contract wording to document the supported optional
  split argument form.

## Batch 268: Clarify Raw Read Highlighting Surface

Status: implemented while reducing API wording/highlighting confusion.

- Removed unsupported `read csv` phrase highlighting from
  `meta.workflow.read-structured.englang`; raw reads are `read text`,
  `read json`, and `read toml`.
- Updated editor token-scope wording to point CSV table users to
  `promote csv <source> as <schema>`.
- Added a grammar smoke guard so `read csv file(...)` cannot silently become a
  highlighted raw-read workflow phrase again.

## Batch 269: Workflow 02 Native Artifact Smoke Gate

Status: implemented while tightening native workflow verification.

- Extended `workflows-test` so workflow 02 must emit native sample, case,
  model-card, prediction-manifest, and DB-manifest records, not only
  `process_count = 0`.
- Added output-manifest checks for `case_input`, template render manifests,
  SQLite database/write manifests, `model://surrogate_model`, and
  `model://predictions` artifacts.
- Kept the guard focused on generated artifacts from the public workflow smoke
  so stale external-process or opaque-tool regressions fail during dev checks.

## Batch 270: VS Code Runtime Discovery Split

Status: implemented while continuing the VS Code entrypoint split.

- Moved VS Code runtime and LSP executable discovery, workspace-root lookup,
  current-workspace lookup, and EngLang configuration lookup into
  `runtimeDiscovery.js`.
- Kept the extension entrypoint focused on command/provider registration while
  diagnostics, run/review commands, and live editor requests reuse the shared
  runtime-discovery helpers.
- Extended extension and portable-package contract checks so runtime discovery
  stays packaged and does not drift back into `extension.js`.

## Batch 271: VS Code Review Panel Renderer Split

Status: implemented while continuing the VS Code entrypoint split.

- Moved review-panel HTML rendering, source-line normalization, and last-run
  artifact link availability shaping into `reviewPanelRenderer.js`.
- Kept `extension.js` responsible for VS Code command wiring, webview message
  handling, artifact opening, source navigation, and review-risk decorations.
- Extended extension and portable-package contract checks so the review panel
  renderer stays packaged and does not drift back into `extension.js`.

## Batch 272: VS Code Artifact Opener Split

Status: implemented while continuing the VS Code entrypoint split.

- Moved last-run artifact opening, generated-output picking, and output-list
  path normalization into `artifactOpeners.js`.
- Kept `extension.js` focused on command registration while artifact commands
  use the shared artifact opener service.
- Reworded generated-output empty/error messages away from raw
  `output_manifest.json` wording and added contract checks so the helper stays
  packaged.

## Batch 273: ANN Model Alias Highlighting Parity

Status: implemented while tightening supported keyword highlighting parity.

- Added the compiler-supported `ann(...)` model-training alias to LSP keyword
  completion, semantic-token model modifiers, and with-block option completion.
- Added TextMate fallback coverage so `ann(...)` is colored like `mlp(...)`
  before semantic tokens arrive.
- Added grammar fixture/smoke expectations and editor token-scope docs so the
  alias does not drift out of VS Code highlighting again.

## Batch 274: Distribution Helper Highlighting Parity

Status: implemented while aligning compiler-supported uncertainty helpers with
VS Code highlighting and completion metadata.

- Added `distribution(...)` to LSP builtin completion and semantic-token
  uncertainty modifiers while preserving `plot distribution(...)` as report
  context.
- Extended TextMate fallback highlighting so `distribution(...)` is scoped like
  `normal(...)` and `uniform(...)`.
- Added grammar coverage for compiler-supported uncertainty option aliases such
  as `sigma`, `n`, `lower`, and `upper`.

## Batch 275: Interpolation Wording Cleanup

Status: implemented while reducing accidental Python framing in public docs.

- Reworded the formatting reference from "Python-like string interpolation" to
  "brace-based string interpolation" so the docs describe EngLang syntax
  without implying a Python runtime dependency.

## Batch 276: Function Argument Completion Context

Status: implemented while improving live LSP completion ergonomics for native
workflow helpers.

- Added position-aware property completions inside supported helper calls such
  as `distribution(...)`, `normal(...)`, `regression(...)`, `mlp(...)`, and
  `train_test_split(...)`.
- Kept member completion and with-block completion higher priority so `table.`
  fields and owner-specific `with { ... }` options keep their current behavior.
- Added regression tests for uncertainty and model argument contexts, including
  filtering already-assigned named arguments.

## Batch 277: Multi-Line Helper Argument Completion

Status: implemented while tightening native workflow helper completion in
normal formatted code.

- Extended helper-call argument completion to inspect the source prefix up to
  the cursor, so multi-line calls such as `distribution(` followed by indented
  named arguments keep the same contextual suggestions as single-line calls.
- Added regression coverage for multi-line uncertainty and model helper calls.

## Batch 278: VS Code LSP Request Split

Status: implemented while continuing the VS Code thin-client split.

- Moved live editor snapshot, completion, definition, formatting, code-action,
  and workspace-symbol subprocess calls into `lspRequests.js`.
- Kept `extension.js` focused on command/provider wiring while the LSP request
  bridge owns snapshot promise reuse, cancellation, stdin payloads, and
  user-facing live-editor error wording.
- Extended extension and portable-package contract checks so LSP request
  helpers stay packaged and do not drift back into `extension.js`.

## Batch 279: Command-Style Case Apply Native Guard

Status: implemented while tightening workflow 02 native execution coverage.

- Extended case-apply binding detection to understand both
  `apply(case_input_template, over=cases)` and the public command-style
  `apply case_input_template over cases` form directly.
- Added a runtime guard for both forms so case-output table materialization is
  not dependent on canonical lowering alone.
- Added LSP semantic and VS Code grammar smoke coverage for the workflow 02
  template-step phrase used by the native surrogate example.

## Batch 280: VS Code Command Handler Split

Status: implemented while continuing the VS Code thin-client split.

- Moved run, example-runner, execution-profile, review JSON/panel, source-line
  navigation, artifact-click, and semantic highlight debug command handlers
  into `commandHandlers.js`.
- Kept `extension.js` focused on activation, provider wiring, diagnostics, and
  decoration state while command handlers own subprocess calls and webview
  command behavior.
- Extended extension and portable-package contract checks so command handlers
  stay packaged and do not drift back into `extension.js`.

## Batch 281: VS Code Decoration Controller Split

Status: implemented while continuing the VS Code thin-client split.

- Moved review-risk line decorations and internal/planned semantic symbol
  decorations into `decorations.js`.
- Kept `extension.js` responsible for activation and event wiring while the
  decoration controller owns marker creation, refresh, hover wording, and
  review snapshot line mapping.
- Extended extension and portable-package contract checks so decoration helpers
  stay packaged and do not drift back into `extension.js`.

## Batch 282: Native IDE Lexical Highlight Fallback

Status: implemented to make editor coloring less dependent on completed
analysis snapshots.

- Added a lightweight lexical fallback highlighter for the native IDE editor
  overlay so comments, strings, numbers, units, keywords, operators,
  constants, modules, and completion-backed types/functions keep color before
  or between semantic checks.
- Kept compiler/LSP semantic tokens authoritative when they are current; the
  fallback only fills stale or token-empty source ranges.
- Extended IDE contract checks so the fallback renderer and its core styles do
  not silently regress to plain text.

## Batch 283: Native IDE Interpolation Highlight Fallback

Status: implemented to improve string readability before semantic analysis is
current.

- Split fallback string rendering so interpolation braces and interpolation
  contents are highlighted separately from plain quoted text.
- Reused the lexical fallback inside interpolation contents, so variable paths,
  format punctuation, numeric precision, and units in strings keep useful color.
- Extended IDE contract checks so interpolation-aware fallback rendering and
  styling do not regress to plain string coloring.

## Batch 284: VS Code Semantic Fallback Scope Coverage

Status: implemented to reduce theme-dependent highlight gaps in VS Code.

- Audited semantic token pairs emitted for the grammar fixture set against
  `package.json` `semanticTokenScopes`.
- Added fallback scopes for plain and standard-modifier pairs such as
  declarations, read-only values, default-library symbols, comments, numbers,
  properties, parameters, and report functions.
- Extended extension contract checks and token-scope docs so these fallback
  mappings remain covered.

## Batch 285: Semantic Fallback Pair Test Coverage

Status: implemented to keep VS Code fallback coverage from narrowing again.

- Strengthened the `eng_lsp` fixture test so it checks every emitted semantic
  token selector used by the grammar fixtures, including plain token types and
  standard modifiers.
- Removed the previous custom-modifier-only filter that missed selectors such
  as `comment`, `number`, `class.declaration`, and `variable.readonly`.

## Batch 286: Network Offline Response Wording

Status: implemented to reduce fixture-like wording on public native API paths.

- Added `offline_response` as the preferred `eng.net` option for pinned HTTP
  response files, while keeping `fixture` as a legacy alias for existing files.
- Updated workflow 01, stdlib notes, LSP completion metadata, semantic token
  fixtures, and runtime/repro/cache status wording to surface offline response
  terminology instead of test-fixture terminology.
- Kept internal compatibility for old cache records and `fixture` option usage
  so existing samples do not fail during the wording transition.

## Batch 287: Weather Offline Response Filename

Status: implemented to keep workflow 01 filenames aligned with API wording.

- Renamed the workflow 01 pinned response data file from
  `sample_api_response.json` to `offline_weather_response.json`.
- Updated the workflow argument default and side-effect policy wording so public
  docs no longer describe the network repro boundary with the legacy `fixture`
  option.

## Batch 288: Native Train Regression Surface

Status: implemented to move workflow 02 away from helper-looking model calls.

- Added `train regression <table>` as a native table-regression workflow phrase
  backed by the existing compiler `MlInfo` and runtime linear-training path.
- Let model `with` blocks supply `target`/`features`/`test`/`seed`, with
  `y`/`x` and `test_fraction` aliases for users coming from modeling notation.
- Updated workflow 02, snippets, TextMate phrase scopes, LSP completions,
  semantic tokens, and docs so the public path reads as a workflow step while
  legacy `regression_table(...)` remains supported.
- Fixed parser ambiguity where `test = ...` inside a `with` block could be
  treated as a test-block start.

## Batch 289: Native IDE Syntax Catalog Fallback

Status: implemented to reduce native IDE and VS Code first-render highlight
drift.

- Added the LSP editor `syntax_catalog` to native IDE bootstrap data so the
  native UI receives the same compiler-owned keyword, workflow helper, option,
  type, quantity, and unit lists used by the VS Code extension.
- Changed the native IDE stale-buffer lexical highlighter to build keyword,
  type, quantity, workflow option, and unit matching from that catalog instead
  of relying on UI-local token lists.
- Updated docs and native IDE regression coverage so the metadata-backed
  fallback remains part of the editor contract.

## Batch 290: Native IDE Editor Keyboard Basics

Status: implemented to make the textarea-backed native editor less dependent
on browser defaults.

- Added native IDE Ctrl+/ line-comment toggling with `#`, matching the VS Code
  language configuration comment style.
- Added Tab and Shift+Tab handling for selected blocks and the current line so
  focus no longer leaves the editor during normal indentation work.
- Added Enter auto-indent for block openers, closing-brace splits, and `///`
  documentation comment continuation, with IDE contract coverage and user docs.

## Batch 291: Native IDE Review-First Panel Order

Status: implemented to make the right sidebar match the intended review flow.

- Moved Checks, Review, Quality, Effects, Artifacts, and Run ahead of
  implementation-heavy panels such as Modules, Flow, Assembly, Kernel, Case,
  Model, and DB.
- Kept Highlight available near the review panels as an inspection/debug aid,
  while leaving Problems in the bottom panel.
- Updated user docs and `ide-check` contract coverage so future UI edits do
  not accidentally bury the primary review path behind advanced panels.

## Batch 292: Native IDE Bracket Pair Editing

Status: implemented to align native IDE textarea editing with the VS Code
language configuration basics.

- Added native IDE auto-closing and selection wrapping for `{}`, `[]`, `()`,
  and `"` pairs.
- Added closing-pair skip and empty-pair Backspace deletion so pair editing
  behaves predictably during repeated edits.
- Added `}` on-type indentation for blank indented lines, plus docs and
  `ide-check` contract coverage for the new editor helpers.

## Batch 293: Native IDE Compiler Formatter Action

Status: implemented to expose the compiler-owned source formatter in the
native editor.

- Added an `ide_format` Tauri command backed by `eng_compiler::format_source`,
  so native IDE formatting uses the same compiler formatter as CLI and VS Code.
- Added a toolbar Format action that formats the current unsaved buffer, marks
  the tab dirty when the source changes, and reports formatter-clean buffers
  without writing files.
- Aligned native editor auto-indent to the formatter's four-space indentation
  and extended Rust, docs, and `ide-check` coverage for the formatter path.

## Batch 294: Native IDE Bracket Match Insight

Status: implemented to add first-pass bracket matching feedback to the native
editor.

- Added caret-adjacent `{}`, `[]`, and `()` matching in the editor meta bar.
- Shows the matching bracket line/column when found and an unmatched marker
  when the bracket has no counterpart.
- Updated user docs and `ide-check` contract coverage for the new caret
  insight helpers.

## API And Wording Cleanup Candidates

- Continue reviewing public command names and setting text for terms that are
  too internal as new workflow APIs move from planned to supported.
- Continue reviewing stdlib/module status words where docs still expose
  implementation history instead of current support scope.
- Audit workflow helper names for readability, especially `check coverage`,
  `predict <model> using <table>`, and DB write forms.
- Keep CLI errors and setting descriptions action-oriented: what happened, why
  it matters, and the next valid command.

## Batch 295: Native HTTPS Network Execution

Status: implemented to remove the remaining live-network TLS placeholder from
the native runtime path.

- Enabled the existing `ureq` HTTP client with native TLS support.
- Removed the runtime guard that rejected fixture-less live `https://` requests
  with `E-NET-TLS-UNAVAILABLE`.
- Updated workflow/module maturity docs so `eng.net` now describes live HTTP(S)
  execution instead of HTTPS/TLS as a planned seed.

## Batch 296: VS Code Run Wording Cleanup

Status: implemented to reduce user-facing confusion between VS Code run actions
and the EngLang `run command` external-process syntax.

- Reworded the VS Code extension description from "run commands" to "program
  execution".
- Reworded the execution-profile setting description from "EngLang run
  commands" to "EngLang program runs".
- Updated the generated VSIX manifest description source to use the same
  wording.

## Batch 297: VS Code Stdlib Module Quick Fix Fallback

Status: implemented to keep stdlib import typo repairs available when the
short LSP code-action bridge has no payload.

- Passed the generated completion seed into the VS Code local quick-fix
  fallback.
- Added a local `E-STDLIB-MODULE-UNKNOWN` action that suggests the closest
  `eng.*` module from generated editor metadata, matching the existing LSP
  behavior such as `eng.nte` to `eng.net`.
- Added `ide-check` contract coverage so the fallback and completion-seed
  wiring do not regress.

## Batch 298: Semantic Highlight Constants

Status: implemented to reduce cases where TextMate colored a public workflow
constant but compiler-backed semantic tokens left it unclassified.

- Added LSP lexical semantic tokens for language constants such as log levels,
  execution profiles, cache statuses, case statuses, and solver algorithm
  labels.
- Mapped cache status constants to the `cache` modifier, case/workflow status
  constants to `workflowStep`, and solver algorithm constants to `solver`.
- Kept `distribution(...)` as an uncertainty helper while marking bare
  `distribution T` report directives as report tokens.
- Expanded semantic-token regression coverage for these constant labels.

## Batch 299: Native Workflow Artifact Contract Smoke

Status: implemented to make workflow 01/03 smoke tests prove native artifact
contracts rather than only checking that the examples run.

- Added workflow 01 `workflows-test` checks for native network boundaries,
  pinned offline-response status, cache manifest records, typed JSON promotion,
  and standard-file output manifest entries.
- Added workflow 03 `workflows-test` checks for native uncertainty propagation,
  sensor standard-deviation review records, CSV/text outputs, plot specs,
  plot manifests, and report-spec links.
- Kept the existing zero-external-process assertion across workflow 01/02/03 so
  these examples cannot silently reintroduce Python or shell process execution.

## Batch 300: Behavior Status Artifact Wording

Status: implemented to remove legacy seed-style pending-integration status
names from component behavior and solver-preview artifacts.

- Renamed behavior integration statuses to explicit pending-integration names
  such as `predictor_call_contract_pending_integration`.
- Renamed behavior contract/profile statuses to explicit metadata names so
  report and IDE artifacts no longer expose implementation-seed wording.
- Updated report, compiler, runtime, CLI smoke, native IDE, and golden artifact
  expectations together so the new status vocabulary is covered.
- Added an IDE contract guard that rejects the legacy behavior status keys in
  the UI label mapper.

## Batch 301: Uncertainty Argument Quick Fixes

Status: implemented to reduce VS Code/LSP linter friction for uncertainty
constructor mistakes used by the native uncertainty workflow path.

- Added LSP-owned quick fixes for `E-UNC-ARGS-*` diagnostics that replace
  malformed uncertainty calls with compiler-provided examples when available.
- Added targeted repairs for unsupported `distribution(kind=...)`, unsupported
  `propagate(method=...)`, and invalid `samples`/`n` values.
- Mirrored the same repairs in the VS Code local quick-fix fallback and
  extended contract coverage so LSP/local quick-fix parity does not drift.

## Batch 302: Uncertainty Call Grammar Coverage

Status: implemented to reduce VS Code TextMate highlighting gaps for
uncertainty workflow helpers beyond constructor calls.

- Extended the uncertainty-call grammar block to cover `propagate(...)`,
  `ensemble(...)`, and `probability(...)` in addition to measured, interval,
  normal, uniform, and distribution constructors.
- Added grammar fixture expectations for `propagate(...)` and `probability(...)`
  so propagation options such as `method`, `scale`, and `offset` stay colored as
  function arguments before semantic tokens arrive.
- Regenerated the packaged TextMate grammar from the source grammar.

## Batch 303: Assembly Balance Status Wording

Status: implemented to remove implementation-seed wording from component
assembly balance metadata exposed through review/report artifacts.

- Renamed `balanced_metadata_seed` to `balanced_metadata`.
- Renamed `underdetermined_seed` and `overdetermined_seed` to
  `underdetermined_metadata` and `overdetermined_metadata`.
- Added a dev contract guard so the old balance-status strings cannot return to
  compiler-generated artifact metadata.

## Batch 304: Uncertainty Source Quick Fixes

Status: implemented to reduce linter friction when propagation-style
uncertainty calls reference missing or deterministic sources.

- Added LSP quick fixes for `E-UNC-SOURCE-001` that define an unknown
  uncertainty source or insert the missing first source argument.
- Added an `E-UNC-SOURCE-002` quick fix that converts a preceding deterministic
  numeric binding into `measured(..., std=...)` when the unit can be inferred.
- Mirrored the repairs in the VS Code local quick-fix fallback and extended
  contract coverage for source-diagnostic quick-fix parity.

## Batch 305: Declaration Keyword Fallback Highlighting

Status: implemented to reduce VS Code TextMate highlighting gaps while users
are still typing declarations or member roles.

- Added fallback TextMate scopes for declaration keywords such as `schema`,
  `class`, `system`, `domain`, and `component` outside complete declarations.
- Added fallback scopes for `fn`, `method`, `test`, and declaration modifiers
  such as `const`, `state`, `input`, `parameter`, `output`, `port`, `across`,
  `through`, `operator`, and `index`.
- Updated grammar fixtures, expected token coverage, semantic fallback scope
  mapping, and editor token-scope documentation.

## Batch 306: Uncertainty Module Maturity Wording

Status: implemented to reduce public API confusion around workflow 03
uncertainty support.

- Promoted `eng.uncertainty` registry wording from internal-only to narrow
  native workflow support for the current constructor, linear propagation
  metadata, sensor_std TimeSeries review, probability/statistic validation, and
  confidence-band report artifact surface.
- Kept the non-goal explicit: broad probabilistic TimeSeries propagation,
  stable Monte Carlo/Jacobian propagation, and arbitrary uncertainty modeling
  remain outside the current support claim.
- Updated stdlib reference docs, feature maturity docs, registry tests, and LSP
  completion status coverage so the public wording stays consistent.

## Batch 307: Examples Index Seed Wording Cleanup

Status: implemented to remove stale implementation-style wording from the
public examples index.

- Reworded the official process example from an "External process seed" to an
  "External process surface" so the examples index describes supported
  ProcessResult behavior instead of an implementation placeholder.
- Added a docs-check guard that rejects the stale phrase in `examples/README.md`
  and requires the current ProcessResult/process_results wording.

## Batch 308: Where Local Reorder Quick Fix

Status: implemented after reviewing common linter diagnostics surfaced in
docs-check and editor workflows.

- Added an LSP-owned quick fix for `E-WHERE-FWD-001` that moves a later
  same-block `where` local definition before its first use.
- Mirrored the same conservative repair in the VS Code local fallback so
  partial LSP responses do not hide the quick fix.
- Extended LSP stdio and `--code-actions-stdin` coverage plus VS Code
  extension contract checks.

## Batch 309: VS Code Tooling Status Command

Status: implemented to reduce local install and linting setup ambiguity.

- Added `EngLang: Show Tooling Status`, which opens a JSON status document with
  extension version, workspace, active document, resolved `eng.exe` and
  `eng-lsp.exe` paths, diagnostics mode, lint toggles, semantic highlighting,
  review-risk decorations, and execution profile.
- Documented the command as the first check after installing the local VSIX.
- Extended `ide-check` contract coverage so the command, manifest title, and
  status payload fields cannot drift silently.

## Batch 310: Select Column API/Highlighting Parity

Status: implemented to align the native table API with the VS Code grammar.

- Let `select <table> column <name>` parse and execute as the single-column
  form of the existing `select <table> columns ...` table transform.
- Added compiler and runtime regression coverage so singular and plural select
  forms both produce native table-transform review/result artifacts.
- Added a VS Code grammar fixture expectation and reference docs wording so the
  highlighted `column` keyword is not only an editor-only affordance.

## Batch 311: TimeSeries Alignment Alias Highlighting Parity

Status: implemented to reduce valid-but-dim TimeSeries workflow phrases.

- Extended TextMate phrase scopes so accepted `align <series> to <series>` and
  `resample <series> with <series>` aliases receive the same workflow coloring
  as the preferred `align ... with ...` and `resample ... to ...` forms.
- Added compiler/runtime regression coverage showing the aliases lower to native
  TimeSeries alignment commands and materialize review/result artifacts.
- Updated reference and editor-scope docs to distinguish preferred spellings
  from accepted aliases.

## Batch 312: Where Local Escape Quick Fix

Status: implemented to make `where` scoping errors repairable from the editor.

- Added an LSP-owned quick fix for `E-NAME-LOCAL-001` that promotes a simple
  escaped `where` local binding to the top level before its owner expression.
- Mirrored the same conservative repair in the VS Code local fallback so
  partial LSP responses do not hide the quick fix.
- Extended LSP stdio and `--code-actions-stdin` coverage plus VS Code
  extension contract checks.

## Batch 313: Preferred Offline Response Completion

Status: implemented to reduce fixture-like API wording in new editor flows.

- Removed the legacy `fixture` alias from LSP/VS Code completion suggestions
  for HTTP/download `with` blocks while keeping existing `fixture = ...` files
  parseable and semantically highlighted as external boundaries.
- Regenerated VS Code editor metadata while keeping TextMate compatibility
  highlighting for existing legacy `fixture = ...` files.
- Updated workflow-module evidence so workflows 01, 02, and 03 are all listed
  as native zero-external-process examples.

## Batch 314: File Operation Phrase Highlighting

Status: implemented to make supported file mutation statements color like
first-class workflow actions.

- Added a TextMate phrase scope for top-level `copy`, `move`, and `delete`
  file operation statements instead of relying only on generic side-effect
  keyword coloring.
- Anchored the scope to top-level statements so names such as
  `derive ... column copy = ...` are not misclassified as file operations.
- Added VS Code grammar fixture/snapshot coverage for copy, move, and delete
  file operation lines.

## Batch 315: Native Mkdir File Operation

Status: implemented to move one documented filesystem operation from planned
wording into native runtime behavior.

- Added parser, semantic, runtime, manifest, review, LSP completion, native IDE
  completion, and TextMate grammar support for top-level `mkdir <target>`.
- Kept `mkdir` constrained to generated output paths under `build/result`; safe
  profile rejects it with the rest of the explicit file operation surface.
- Updated public docs so `copy/move/delete/mkdir` are the supported file
  operation set and directory listing remains planned instead of appearing as a
  supported API.

## Batch 316: Preferred Train Regression Completion

Status: implemented to reduce model API wording drift in editor suggestions.

- Removed legacy helper spellings `regression_table` and `train_regression`
  from LSP and VS Code completion seeds so new authoring flows prefer the
  native workflow phrase `train regression`.
- Kept parser, semantic, and TextMate compatibility for existing
  `regression_table(...)` and `train_regression(...)` files by adding
  grammar-only aliases to the generated VS Code grammar.
- Updated current module/status wording to distinguish the preferred public
  model-training surface from legacy-compatible helper forms.

## Batch 317: VS Code Process Results Wording

Status: implemented to avoid implying Python/external execution for native
workflow runs.

- Renamed the VS Code last-run artifact command and static registry label from
  `External Process Results` to neutral `Process Results`.
- Made the last-run artifact picker read `process_results.json` and show
  `Process Results (0 external processes)` for native zero-process runs while
  still showing external-process wording when executions are present.
- Extended the VS Code contract check so the dynamic zero-process wording
  cannot silently regress.

## Batch 318: Native IDE Process Results Wording

Status: implemented to align the native IDE Effects panel with native
zero-process workflows.

- Changed the Effects panel process section to compute its title from
  `process_results.json.process_count`.
- Shows `Process Results (0 external processes)` and a zero-process empty row
  for native workflow runs that emit process artifacts without executing an
  external process.
- Preserves `External Process Results (<count>)` wording when a run records one
  or more explicit process executions.

## Batch 319: VS Code Review Panel Process Results Parity

Status: implemented to keep last-run artifact wording consistent across VS
Code surfaces.

- Moved process-results label selection into the shared VS Code artifact
  registry helper.
- Made both the last-run artifact picker and the Review panel artifact table
  use the same `process_results.json.process_count`-aware wording.
- Extended the extension contract check so zero-process wording cannot be fixed
  in one VS Code surface while drifting in another.

## Batch 320: VS Code Artifact Picker Workspace Guard

Status: implemented to avoid opening a misleading artifact picker without a
workspace root.

- Made `Open Last Run Artifact` use the same workspace-first guard as generated
  output artifact opening.
- The command now shows `Open an EngLang workspace folder first.` before
  presenting artifact choices when VS Code has no EngLang workspace open.
- Extended the VS Code contract check so the picker cannot regress to showing
  root-dependent artifact labels without a workspace.

## Batch 321: Predict Model Literal Highlighting

Status: implemented to remove a TextMate scope ambiguity in the model workflow
phrase.

- Added a dedicated `predict model using <table>` grammar pattern before the
  generic `predict <binding> using <table>` pattern.
- Literal `model` now receives builtin workflow highlighting, while
  `predict surrogate_model using <table>` still treats `surrogate_model` as a
  normal binding.
- Pinned the behavior in grammar token expectations so the keyword cannot drift
  back to identifier coloring.

## Batch 322: VS Code Tooling Status Wording

Status: implemented to make the exposed tooling status easier to read without
breaking existing JSON keys.

- Added `tools.check_and_run` and `tools.live_editor` aliases to the
  `EngLang: Show Tooling Status` JSON output.
- Kept the existing `executables.eng` and `executables.eng_lsp` keys for
  compatibility.
- Reworded VS Code Settings and README text from runtime/LSP-first wording to
  check/run tool and live editor tool wording, with contract coverage.

## Batch 323: Public Phrase Grammar Smoke Guards

Status: implemented to tighten VS Code highlighting regression coverage for
public workflow phrases.

- Pinned `write standard_text <value>` as a dedicated TextMate workflow phrase.
- Pinned preferred `train regression <table>` highlighting separately from the
  legacy-compatible helper-call forms.
- Increased grammar smoke expectations so these public forms cannot silently
  drift back to generic identifier coloring.

## Batch 324: Workflow Scope Coverage Gate

Status: implemented to make TextMate workflow phrase coverage self-auditing.

- Strengthened `vscode-grammar-test` so every `meta.workflow.*` scope in the
  generated grammar must have an explicit expected token.
- Added explicit smoke coverage for `with {` blocks and nested option maps such
  as `query = { ... }`.
- Improved begin/end pattern matching so multi-line workflow scopes can be
  tested from their opening phrase without copying whole fixture blocks.

## Batch 325: Workflow 02 Native Path Rename

Status: implemented to remove external-simulator wording from the public
workflow path.

- Renamed workflow 02 from the old external-simulation path to
  `02_native_surrogate_case_workflow`.
- Renamed the workflow guide page to `native_surrogate_case_workflow.md` and
  updated docs, tests, smoke paths, and example commands.
- Extended `workflows-test` public-doc checks so the stale external-simulation
  path and doc link cannot be reintroduced.

## Batch 326: Apply Step Semantic Highlighting

Status: implemented to reduce VS Code highlight changes after semantic tokens
arrive.

- Marked command-style `apply <step> over <cases>` targets as semantic
  `function` tokens with the `workflowStep` modifier.
- This keeps custom step names such as `case_input_template` aligned with the
  first-render TextMate workflow-step highlighting.
- Extended the native workflow LSP regression so both built-in `run_case` and
  custom apply step names remain colored as workflow-step functions.

## Batch 327: Native Workflow Adapter Wording Cleanup

Status: implemented to keep public workflow docs aligned with native execution.

- Reworded workflow docs from adapter/process phrasing toward explicit native
  boundaries and `process_count = 0`.
- Clarified that workflow 02 derives result columns natively before case,
  model, prediction, and DB steps consume the table.
- Kept future simulator/domain adapters documented as layers above the generic
  modules, not as hidden Python or shell process steps inside workflows 01-03.

## Batch 328: Command-Style Operand Highlighting

Status: implemented to reduce semantic-token gaps in workflow command forms.

- Added compiler-backed semantic tokens for command-style `fill`, `align`, and
  `resample` dotted operands such as `designs.cooling_cop`.
- Split dotted operands into `variable` receiver tokens and `property` field
  tokens with workflow/validation modifiers, matching their command context.
- Extended the LSP workflow highlighting regression with line-specific checks
  so these operands cannot silently fall back to plain text.

## Batch 329: Native Workflow Zero-Process Smoke Guard

Status: implemented after auditing workflow 01/02/03 Python/process guards.

- Confirmed workflow 01/02/03 sources are still blocked from `run command`,
  Python/notebook markers, and legacy `select_first_row(...)` helpers.
- Tightened the CLI example smoke so native workflow runs must parse
  `process_results.json` as `process_count = 0` with an empty `processes` list,
  instead of only matching a count string.
- Kept the existing `dev.bat workflows-test` source and artifact checks as the
  broader native workflow gate.

## Batch 330: File Operation Example Smoke Parity

Status: implemented after the broader example smoke exposed stale file-operation
expectations.

- Updated the CLI example smoke for `examples/official/13_file_operations` to
  expect all five file-operation artifacts: copy, mkdir, move, delete file, and
  delete directory.
- Added explicit `file_mkdir` review and `mkdir_dir` output-manifest checks so
  the smoke matches the currently supported `mkdir` workflow surface.

## Batch 331: File Operation Semantic Highlighting

Status: implemented to reduce VS Code/LSP highlighting gaps on filesystem
workflow statements.

- Extended LSP semantic tokens for file operation lines so `copy`/`move` `to`
  clauses and path helpers such as `file(...)`, `dir(...)`, and `join(...)`
  receive side-effect/external context.
- Added regression coverage for `copy`, `mkdir`, `move`, and `delete` file
  operation keywords plus line-specific `to`, `file`, and `dir` semantic
  modifiers.

## Batch 332: Native IDE Caret Highlight Summary

Status: implemented to make semantic highlighting easier to inspect from the
native IDE.

- Added a Highlight panel caret summary that shows the current semantic token
  range, text, category, modifiers, and hover detail.
- Added one-click Highlight panel filters for the caret token text, category,
  and modifiers.
- Kept the caret summary synchronized as the editor selection changes and
  tightened caret token detection to treat semantic token ranges as half-open.

## Batch 333: Model Soft Keyword Workflow Highlighting

Status: implemented to remove a native workflow parse/highlight inconsistency.

- Treated `model` as a soft keyword for fast bindings, so
  `model = train regression <table>` parses as a model binding instead of
  leaving the following `with` block attached to a previous workflow step.
- Restored model-context semantic highlighting for native train-regression
  `with` options such as `target`, `features`, `test`, `seed`, `x`, and `y`.
- Updated LSP regression coverage and stale completion expectations to prefer
  the public `train regression` phrase over legacy helper completions.

## Batch 334: Workflow Docs Stub Cleanup

Status: implemented as a small public-docs cleanup.

- Removed the unlinked `docs/workflows/sensor_qc_report.md` redirect stub.
- Kept the executable workflow 03 documentation centered on
  `docs/workflows/uncertain_sensor_report.md`, which is the page linked from
  the workflow guide and user tutorials.

## Batch 335: Plot Option Alias Quick Fixes

Status: implemented to reduce `with` option wording friction in editors.

- Added LSP and VS Code fallback quick fixes that rewrite `x_unit = ...` to
  the supported `unit x = ...` plot option.
- Extended the existing y-axis unit quick fix to also rewrite `y_unit = ...`
  to `unit y = ...`, while keeping the older `unit = ...` repair path.
- Added stdio and `--code-actions-stdin` regressions so both saved-document
  and unsaved-source code-action paths expose the alias repairs.

## Batch 336: Native HTTP Response Metadata Surface

Status: implemented to make API workflows less fixture-shaped.

- Added runtime `HttpResponse` fields for `method`, `query_string`,
  `request_url`, and `url_with_query` in addition to the existing body, status,
  status code, status class, hash, and base URL fields.
- Added LSP member completions for the new response metadata fields.
- Updated workflow 01 to record the native request method, resolved query URL,
  boundary status, status code/class, and response SHA-256 in generated summary
  output and report bindings.
- Refreshed workflow docs and stale side-effect policy wording so public docs
  describe live HTTP(S) and response-object metadata instead of a future-only
  network plan.

## Batch 337: Native Sample Table Metadata Surface

Status: implemented to make workflow sampling evidence usable from normal
bindings instead of only buried runtime JSON.

- Added typed sample-table metadata fields for `sample_count`, `method`,
  `generation`, `seed`, `status`, `parameter_count`, `row_hash_count`,
  `source_hash`, and `case_id_column`.
- Exposed those fields through runtime formatting/report expressions and LSP
  member completions/highlighting for `Table[Sample]` bindings.
- Added `sample_table_fields` to generated editor metadata so editor tooling has
  a compiler-owned catalog for this member vocabulary.
- Updated workflow 02 to write and report native sampler method, seed, sample
  count, and parameter-count metadata for both training and prediction samples.

## Batch 338: Native Case Table Metadata Surface

Status: implemented to make case materialization and case-input planning visible
from normal workflow bindings.

- Added typed metadata fields for `Table[Case]` bindings, including
  `case_count`, status counts, aggregate `status`, `row_count`, `column_count`,
  `schema_name`, and `source_hash`.
- Added typed metadata fields for `Table[CaseOutput]` bindings, including
  `planned_count`, `blocked_count`, `output_count`, `manifest_count`, aggregate
  `status`, and common table metadata.
- Exposed those fields through runtime formatting/report expressions plus LSP
  member completions/highlighting.
- Added `case_table_fields` and `case_output_table_fields` to generated editor
  metadata.
- Updated workflow 02 to print and report case pending/failed counts and
  case-input planned/blocked counts.

## Batch 339: VS Code Native Workflow Field Fallbacks

Status: implemented to make generated workflow metadata usable even when the
live completion bridge has not returned a fresh snapshot.

- Wired generated sample, case, and case-output field catalogs into the VS Code
  completion provider.
- Added local member-access completion augmentation for likely sample/design,
  case, and case-input/output bindings when the live snapshot is missing or
  incomplete.
- Kept the fallback source compiler-owned through generated editor metadata
  instead of duplicating field vocabularies in extension code.

## Batch 340: Native SQLite Typed Readback

Status: implemented to move DB support beyond write-only artifacts.

- Added `read sqlite db.table("name") as SchemaName` as a typed table binding.
- Materialized SQLite readback rows into normal `RuntimeTable` values so
  `.rows`, report fields, standard-text writes, filters, and downstream table
  operations can consume persisted DB data.
- Reordered runtime DB execution so tables written by native DB writes can be
  read back later in the same run.
- Recorded SQLite readback boundaries in `typed_payload.structured_reads`.
- Updated workflow 02 to read back persisted predictions through the new native
  DB path.

## Batch 341: VS Code DB Readback Highlighting

Status: implemented to keep the new native DB read syntax consistent in IDEs.

- Added a TextMate grammar scope for
  `read sqlite db.table("name") as SchemaName`.
- Scoped the DB read target schema as a type name and kept `read`, `sqlite`,
  `table`, and `as` visibly distinct.
- Added LSP semantic tokens that mark DB readback keywords and table access as
  `db`/`external` boundary tokens.
- Expanded grammar and LSP tests so future DB syntax changes cannot silently
  drop highlighting.

## Batch 342: Network Maturity Status Wording

Status: implemented to keep public docs aligned with the runtime.

- Removed stale wording that still described live `eng.net` execution as future
  work even though live HTTP(S) GET/download and cache replay are implemented.
- Reworded workflow 01 docs around deterministic pinned responses so the
  example no longer reads like a fixture-only API adapter.
- Updated DB maturity wording to include typed SQLite readback alongside write
  manifests.

## Batch 343: Shared Live Editor Snapshot Cache

Status: implemented to reduce duplicate live editor work in VS Code.

- Added a short-lived versioned snapshot result cache behind the existing
  `eng-lsp --snapshot-stdin` request helper.
- Routed live-buffer diagnostics through the same snapshot provider used by
  semantic tokens, hover, folding, and symbols.
- Kept stale-version protection so diagnostics are ignored if the document
  changes before a live snapshot returns.

## Batch 344: Lexical Semantic Highlight Coverage

Status: implemented to make compiler-backed highlight payloads more complete.

- Added LSP semantic tokens for quoted strings and symbolic operators so the
  native IDE highlight panel and VS Code semantic overlay no longer rely only on
  TextMate for those categories.
- Kept unit tokens atomic by skipping operator tokens inside unit spans such as
  `J/kg/K`.
- Added VS Code semantic-token fallback scopes for `string` and `operator`.

## Batch 345: Native Case Workflow Status Wording

Status: implemented after rechecking workflow 01/02/03 source guards.

- Confirmed the current `examples/workflows` 01/02/03 sources have no Python,
  `.py`, notebook, or `run command` usage and remain covered by the
  `workflows-test` source guard.
- Updated maturity wording that still described native case apply/collect
  syntax as planned even though the supported `materialize cases`,
  `apply ... over cases`, and `collect results` path is implemented.
- Kept the remaining planned scope focused on broader run-case scheduling and
  case-collection policy rather than the already-supported native case-table
  path.

## Batch 346: VS Code Code Action Fallback Resilience

Status: implemented to keep linter quick fixes available during editor-service
failures.

- Changed the VS Code code action provider so local quick fixes remain
  available if the LSP-backed code action request throws.
- Added cancellation checks before and after the LSP request so stale quick fix
  results are not returned after VS Code cancels a provider call.
- Extended `ide-check` contract coverage so the provider keeps cancellation and
  local fallback behavior.

## Batch 347: Incompatible Display Unit Quick Fix

Status: implemented after reviewing plot/report display-unit diagnostics.

- Added an LSP-owned quick fix for `E-WITH-UNIT-001` that removes an
  incompatible one-line display-unit option such as `unit y = m`.
- Mirrored the same repair in the VS Code local fallback provider so the fix is
  still available if LSP code actions are unavailable.
- Extended LSP stdio, stdin code-action, and VS Code extension contract checks
  so display-unit diagnostics keep an actionable repair path.

## Batch 348: Log Level Quick Fix

Status: implemented after reviewing structured runtime-message diagnostics.

- Added an LSP-owned quick fix for `E-LOG-LEVEL-001` that changes unsupported
  `log` levels to `info` or inserts `info` when the level is missing.
- Mirrored the same repair in the VS Code local fallback provider so snapshot
  diagnostics keep the quick fix if LSP code actions are unavailable.
- Extended LSP stdio, stdin code-action, and VS Code extension contract checks
  so structured log diagnostics remain actionable.

## Batch 349: Process Binding Quick Fix

Status: implemented after reviewing external-process diagnostics.

- Added an LSP-owned quick fix for `E-PROCESS-BINDING-001` that inserts
  `result = ` before an unbound top-level `run command` statement.
- Mirrored the same repair in the VS Code local fallback provider so snapshot
  diagnostics keep the quick fix if LSP code actions are unavailable.
- Extended LSP stdio, stdin code-action, and VS Code extension contract checks
  so external-process binding diagnostics remain actionable.

## Batch 350: Top-Level Assert Quick Fix

Status: implemented after reviewing test/assert diagnostics.

- Added an LSP-owned quick fix for `E-ASSERT-001` that wraps a top-level
  one-line `assert ...` statement in `test "assertion" { ... }`.
- Mirrored the same repair in the VS Code local fallback provider so snapshot
  diagnostics keep the quick fix if LSP code actions are unavailable.
- Extended LSP stdio, stdin code-action, and VS Code extension contract checks
  so top-level assertion diagnostics remain actionable.

## Batch 351: Option Diagnostic Value Underlines

Status: implemented after reviewing linter range targets for workflow options.

- Changed LSP diagnostic ranges for retry, timeout, body-size, process
  `allow_failure`, and sampling `seed` option errors so the editor underlines
  the invalid value instead of the option name or first line token.
- Changed unsupported `log <level>` diagnostics to underline the unsupported
  level token while keeping missing-level diagnostics on `log`.
- Extended LSP range regression coverage for network, process, sampling, and
  log-level diagnostics so quick-fix edits and visible underlines stay aligned.

## Batch 352: Sampling Count Quick Fix

Status: implemented after reviewing sampling option diagnostics.

- Added an LSP-owned quick fix for `E-SAMPLING-COUNT-INVALID` that replaces an
  invalid `count = ...` option value with `count = 1`.
- Mirrored the same repair in the VS Code local fallback provider so snapshot
  diagnostics keep the count repair if LSP code actions are unavailable.
- Extended LSP stdio, stdin code-action, VS Code extension contract, README,
  and diagnostic-range coverage so sampling count and seed fixes stay aligned.

## Batch 353: Workflow 02 Native Wording Guard

Status: implemented after re-auditing workflow 01/02/03 Python/process wording.

- Reworded workflow 02's README so the executable path is described as native
  EngLang execution instead of saying it avoids a simulator or Python process.
- Extended the workflow public-doc guard to reject the stale `Python process:`
  phrasing if it reappears in workflow-facing docs.
- Reconfirmed workflow 01/02/03 `main.eng` files contain no Python markers or
  `run command` usage before running the workflow smoke gate.

## Batch 354: Process Cwd Quick Fix

Status: implemented after reviewing process option diagnostics.

- Added an LSP-owned quick fix for `E-PROCESS-CWD-001` that replaces an invalid
  `cwd = ...` value with `cwd = dir(".")`.
- Mirrored the same repair in the VS Code local fallback provider so snapshot
  diagnostics stay actionable during editor-service fallback.
- Extended LSP diagnostic-range, stdio code-action, VS Code extension contract,
  and README coverage so process cwd repairs match the other process option
  fixes.

## Batch 355: Process Env Quick Fix

Status: implemented after reviewing process environment-option diagnostics.

- Added an LSP-owned quick fix for `E-PROCESS-ENV-001` that replaces an invalid
  `env = ...` value with `env = { NAME = "value" }`.
- Mirrored the same repair in the VS Code local fallback provider so editor
  fallback keeps malformed process environment options actionable.
- Extended LSP diagnostic-range, stdio code-action, VS Code extension contract,
  and README coverage so process env repairs match the other process option
  fixes.

## Batch 356: Missing Process Command Quick Fix

Status: implemented after reviewing process command diagnostics.

- Added an LSP-owned quick fix for `E-PROCESS-CMD-001` that inserts a placeholder
  `"tool"` command string when `run command` has no command argument.
- Mirrored the same repair in the VS Code local fallback provider, including
  replacement of an explicitly empty `run command ""` string.
- Extended LSP stdio, stdin code-action, VS Code extension contract, and README
  coverage so missing process command diagnostics stay actionable.

## Batch 357: Process Binding Conflict Quick Fix

Status: implemented after reviewing ProcessResult binding collision diagnostics.

- Added an LSP-owned quick fix for `E-PROCESS-BINDING-002` that renames the
  conflicting process result binding to the next available suffix such as
  `process_result_2`.
- Mirrored the same repair in the VS Code local fallback provider so duplicate
  process bindings stay actionable without a live LSP response.
- Extended LSP stdio, stdin code-action, VS Code extension contract, and README
  coverage for duplicate ProcessResult binding repairs.

## Batch 358: Invalid Network URL Quick Fix

Status: implemented after reviewing network boundary URL diagnostics.

- Added an LSP-owned quick fix for `E-NET-INVALID-URL` that replaces an invalid
  URL literal with a valid placeholder HTTPS URL.
- Mirrored the same repair in the VS Code local fallback provider so invalid
  network URL diagnostics stay actionable without a live LSP response.
- Narrowed LSP diagnostic range coverage for invalid network URL literals and
  extended stdio, stdin code-action, VS Code extension contract, and README
  coverage.

## Batch 359: HTTP Body Method Quick Fix

Status: implemented after reviewing request-body diagnostics.

- Added an LSP-owned quick fix for `E-NET-BODY-METHOD` that changes an
  unsupported request-body owner such as `http get` to `http post`.
- Mirrored the same repair in the VS Code local fallback provider so request
  body method diagnostics stay actionable without a live LSP response.
- Narrowed request-body diagnostics to the `body` option value and extended
  stdio, stdin code-action, VS Code extension contract, and README coverage.

## Batch 360: Range Formatting Provider

Status: implemented after reviewing remaining LSP editor capabilities.

- Added persistent LSP `documentRangeFormattingProvider` and
  `textDocument/rangeFormatting` support, returning a line-range edit derived
  from the compiler-owned formatter.
- Added VS Code Format Selection support through the existing formatting
  provider and `eng-lsp --format-stdin` bridge, without adding a separate
  JavaScript formatter.
- Extended stdio tests, README wording, and `ide-check` contract coverage so
  range formatting stays wired to the shared formatter path.

## Batch 361: Semantic Highlight Setting Refresh

Status: implemented after reviewing VS Code highlighting usability.

- Added a semantic-token provider refresh event so changing
  `englang.semanticHighlighting.enabled` immediately asks VS Code to repaint
  compiler-backed token colors.
- Made planned/internal symbol decorations follow the same setting, so
  TextMate-only mode clears those semantic dotted markers without waiting for a
  document close or a later analysis result.
- Extended README wording and `ide-check` contract coverage so the setting
  remains a real live editor toggle instead of a value that is only read during
  the next token request.

## Batch 362: Native Workflow Process Artifact Gate

Status: implemented after rechecking the workflow 01/02/03 zero-process
contract.

- Tightened `dev.bat workflows-test` so native workflow smoke runs must emit
  `eng-process-results-v1`, record the normal execution profile, and include an
  explicit empty `processes` array.
- Tightened the Rust `eng test examples` workflow helper with the same JSON
  checks, so workflow 01/02/03 cannot satisfy the native claim with a malformed
  process-results artifact.
- Cleaned a stale TimeSeries alignment runtime test source so the `with` block
  sits directly after the `resampled` command whose `target_step` it verifies.
- Updated CI gate wording to describe malformed process-result and profile
  regressions, not only nonzero process counts.

## Batch 363: Output Path Expressions For CSV Export

Status: implemented while tightening workflow 03 API consistency.

- Let `export summary to csv` accept output path expressions such as
  `join(args.output, "summary.csv")`, reusing the existing runtime output-root
  boundary checks.
- Fixed `write text/json` parsing to split on a top-level comma, so path helpers
  with argument commas are valid output targets.
- Updated workflow 03 to expose `output: DirectoryPath = dir("outputs")` and to
  route both CSV and text artifacts through `join(args.output, ...)`.
- Extended VS Code grammar fixtures and semantic-token snapshots so export and
  write path-helper expressions stay highlighted consistently.

## Batch 364: Double-Slash Comment Highlighting

Status: implemented after comparing compiler lexer behavior with editor
highlighting.

- Added a TextMate scope for ordinary `//` line comments while keeping `///`
  documentation comments distinct.
- Updated LSP semantic-token comment boundary detection so `//` comments do not
  leak keyword tokens after the slash marker.
- Added grammar and semantic snapshot coverage for `//` comments because the
  compiler already treats them as comments.

## Batch 365: Workflow Output Path Argument Cleanup

Status: implemented while auditing workflow 01/02 API consistency after the
native workflow review.

- Updated workflow 01 write-text outputs to use `join(args.output, ...)` for the
  fetched API payload and weather quality summary.
- Updated workflow 02 sampling summary and workflow summary CSV outputs to use
  `join(args.output, ...)`.
- Documented that `args.output` now controls the public text/CSV artifacts
  instead of leaving hard-coded `outputs/...` paths beside the exposed argument.

## Batch 366: Option Map Value Highlighting

Status: implemented after comparing workflow 01 query maps with TextMate
fixture coverage.

- Added TextMate scopes for `args.*`, dotted runtime values, and local values
  inside `with { query = { ... } }` style option maps.
- Extended VS Code grammar fixtures so HTTP query values like `args.year`,
  `station.station_id`, and `api_key` stay visibly distinct from option keys.

## Batch 367: Double-Slash Comment Editor Contract

Status: implemented after checking VS Code language configuration against the
new `//` TextMate and LSP comment support.

- Added `comment.line.double-slash.englang` to VS Code semantic fallback scopes
  so themes treat ordinary `//` comments as comments consistently.
- Updated the VS Code indentation rule and contract check so block openers with
  trailing `//` comments indent like block openers with trailing `#` comments.
- Documented the comment scope contract as `#`, `//`, and `///`.

## Batch 368: Native IDE Double-Slash Comment Parity

Status: implemented while aligning native IDE editor behavior with compiler,
LSP, and VS Code comment handling.

- Updated the native IDE fallback lexical highlighter so ordinary `//` comments
  render as comments when semantic highlight data is stale or unavailable.
- Let native IDE Ctrl+/ uncomment both `#` and `//` commented lines while still
  inserting the canonical `#` comment marker for new toggles.
- Added `ide-check` contract tokens so native IDE comment parity does not
  regress silently.

## Batch 369: Native IDE Constant Fallback Parity

Status: implemented after comparing native IDE lexical fallback constants with
the VS Code TextMate constant list.

- Added log levels, artifact statuses, metadata readiness states, and solver
  method names to the native IDE fallback constant highlighter.
- Extended `ide-check` contract tokens so native IDE fallback highlighting stays
  aligned with VS Code grammar constants when semantic data is stale.

## Batch 370: Render Template Semantic Highlighting

Status: implemented after comparing render-template TextMate phrase coverage
with LSP semantic-token coverage.

- Marked `render template` tokens as workflow-step side effects instead of only
  generic side-effect keywords.
- Added command-style semantic tokens for render-template source identifiers
  and `to` output clauses, so template workflow paths keep their meaning after
  semantic highlighting arrives.
- Colored `template = file(...)` and `output = file(...)` values in
  render/apply template with-blocks with workflow-step and output-boundary
  modifiers.
- Extended LSP regression coverage for render-template source, output, and
  with-block value tokens.

## Batch 371: Coverage Check Option Parity

Status: implemented after comparing `check coverage` completions, linter
validation, and semantic highlighting.

- Aligned compiler with-block validation with VS Code completion labels for
  coverage checks, accepting `start`, `end`, `max_gap`, and `missing` alongside
  `expected_step`, `step`, and `year`.
- Added compiler regression coverage so those coverage options no longer raise
  unknown-option diagnostics.
- Added LSP semantic tokens for `check coverage <series>` targets and marked
  coverage option keys as validation workflow-step tokens.
- Extended native workflow semantic regression coverage for coverage target
  paths, option keys, and `missing = error`.

## Batch 372: Materialize Case Option Parity

Status: implemented after comparing `materialize cases` completions with
compiler with-block validation.

- Added compiler context recognition for `materialize cases ...` with-blocks.
- Accepted materialization options that the editor already suggests:
  `step`, `output_root`, `resume`, `case_id`, `cache`, and `cache_key`.
- Added compiler regression coverage so case materialization options do not
  regress to unknown-option diagnostics.

## Batch 373: HTTP Headers Workflow Metadata

Status: implemented after comparing HTTP request completions with native
network boundary metadata.

- Promoted `headers = { ... }` from editor-only completion vocabulary into the
  native HTTP request boundary model.
- Split header map entries from query params so `headers` no longer leak into
  `request.query`.
- Included request headers in review JSON and default network cache
  fingerprints, with secret values redacted.
- Surfaced request header counts in the VS Code review panel external
  boundary table.

## Batch 374: Cache TTL Metadata

Status: implemented after comparing process cache completions with cache
record metadata.

- Promoted `cache_ttl` from accepted editor/process vocabulary into native
  cache record metadata.
- Normalized TTL durations such as `1 h` to stable review JSON values such as
  `3600 s`.
- Added `E-CACHE-TTL` diagnostics for invalid TTL values instead of silently
  accepting inert options.
- Surfaced TTL values in the VS Code review panel Caches table.

## Batch 375: Runtime Cache TTL Artifacts

Status: implemented after running the native workflow smoke gate against the
new cache TTL metadata.

- Propagated compiler `cache_ttl` metadata into runtime `cache_manifest.json`
  records.
- Added TTL values to output-manifest cache summaries and runtime-enriched
  review cache records.
- Updated the cache manifest schema and workflow module diagnostic table for
  the new `E-CACHE-TTL` contract.
- Re-ran workflow smoke to confirm workflows 01, 02, and 03 still execute with
  zero external processes.

## Batch 376: Cache Directory Policy

Status: implemented after auditing cache options exposed by editor
completions.

- Added native validation for `cache_dir` so cache artifacts cannot use
  absolute paths, root segments, or `..` traversal.
- Normalized literal, `dir("...")`, and resolvable `args.<name>` cache
  directories into stable relative manifest paths.
- Added compiler regression coverage for accepted normalized cache directories
  and rejected unsafe or non-literal cache directories, including `file(...)`
  and `join(...)` expressions.
- Documented the new `E-CACHE-DIR` diagnostic in workflow module and CLI
  references.

## Batch 377: Cache TTL Editor Completion Coverage

Status: implemented after auditing cache option consistency across workflow
boundaries.

- Added `cache_ttl` to HTTP request and download with-block completion contexts
  so all cache-capable boundaries expose the same TTL option surface.
- Added LSP regression coverage for HTTP and download with-block completions,
  including negative checks that DB/process-only options do not leak.
- Extended the VS Code grammar fixture and expected token smoke with `headers`
  option maps and `cache_ttl` option highlighting.

## Batch 378: Current Docs Preview Wording Cleanup

Status: implemented after auditing current docs for stale preview wording.

- Reworded current reviewability, status, uncertainty, CI-gate, and maturity
  matrix docs from preview framing to implemented payload/runtime/support
  wording where the feature is already active.
- Kept the actual `native-preview` CLI backend label for compatibility, but
  clarified that it is a retained metadata request label and does not execute
  native code today.
- Left archive/release-note preview wording and machine-readable fields such as
  `solver_preview`/`multi_domain_preview` intact.

## Batch 379: Cache Diagnostic Quick Fixes

Status: implemented after auditing newly added cache diagnostics against VS
Code linter actions.

- Added LSP and VS Code local fallback quick fixes for `E-CACHE-DIR` and
  `E-CACHE-TTL`.
- Extended LSP diagnostic ranges so invalid `cache_dir` and `cache_ttl` values
  are underlined directly instead of falling back to broader token ranges.
- Added stdio code-action and diagnostic-range regression coverage, and updated
  the VS Code extension README quick-fix list.

## Batch 380: Sort Direction Highlight Consistency

Status: implemented after comparing TextMate sort-table phrase coloring with
LSP lexical semantic constants.

- Added compiler-backed semantic tokens for `asc` and `desc` sort directions
  with the `workflowStep` modifier so semantic highlighting does not flatten
  those tokens after TextMate first-render coloring.
- Extended the VS Code grammar fixture and expected token smoke to cover both
  ascending and descending table sort directions.
- Regenerated the packaged TextMate grammar from the readable source grammar.

## Batch 381: Cache Key Diagnostic Quick Fix

Status: implemented after auditing cache diagnostics that still lacked direct
option-value repair support.

- Added LSP diagnostic range targeting for `E-CACHE-KEY-NONDETERMINISTIC` so
  invalid `cache_key` values are underlined directly.
- Added LSP and VS Code local fallback quick fixes that replace
  nondeterministic cache keys with a stable literal key list.
- Extended stdio code-action and diagnostic-range regressions, and updated the
  VS Code extension README quick-fix list.

## Batch 382: Solver Option Diagnostic Ranges

Status: implemented after auditing simulation and solver `with` option
diagnostics against editor underline and quick-fix behavior.

- Added LSP diagnostic range targeting for common `simulate` and `solve` option
  errors so invalid values such as `timestep`, `duration`, `tolerance`,
  `max_iter`, `initial`, Jacobian, scale, and DAE initialization values are
  underlined directly.
- Added LSP and VS Code local fallback quick fixes for common simulation and
  solver option-value repairs.
- Extended stdio code-action and diagnostic-range regressions, and updated the
  VS Code extension README quick-fix list.

## Batch 383: Model Option Diagnostic Ranges

Status: implemented after auditing native model-training `with` option
diagnostics against editor underline and quick-fix behavior.

- Preserved model option source lines and raw option values in compiler ML
  metadata so diagnostics for invalid `test`, `seed`, `algorithm`, `hidden`,
  and `epochs` options can point at the option line instead of the model owner
  line.
- Added LSP diagnostic range targeting for model argument diagnostics so
  invalid model option values are underlined directly in VS Code.
- Added LSP and VS Code local fallback quick fixes for unsupported regression
  algorithms, replacing the option value with the currently supported native
  `linear` algorithm.
- Extended stdio code-action and diagnostic-range regressions, and updated the
  VS Code extension README quick-fix list.

## Batch 384: String Interpolation Diagnostic Ranges

Status: implemented after auditing `print` and `write text` interpolation
diagnostics against direct editor underline behavior.

- Added LSP diagnostic range targeting for `E-PRINT-FMT-*` and `E-WRITE-FMT-*`
  diagnostics so unresolved placeholders and incompatible format units underline
  the relevant `{...}` expression or unit inside the string literal.
- Added parser-level range handling for empty and unterminated interpolation
  placeholders instead of relying on generic backtick or first-token fallback.
- Extended diagnostic-range regression coverage for repeated payload text where
  a generic search could underline an earlier filename or string-label match.

## Batch 385: Docs Tooling Placeholder Cleanup

Status: implemented after checking docs tooling references for unused OODocs
placeholder files.

- Removed the unreferenced `tools/docs/oodocs_theme.py` placeholder module so the
  docs tooling directory no longer advertises a theme hook that is not consumed
  by the active builders.
- Left the actual OODocs dependency declarations in place because user-doc PDF
  publishing scripts still import OODocs directly through the documented docs
  toolchain.

## Batch 386: JSON Read Promotion Editor Repair

Status: implemented after reviewing the raw `read json` field-access
diagnostic, LSP quick fixes, and VS Code fallback quick fixes.

- Reworded `E-IO-JSON-FIELD-ACCESS-001` so it names the rejected
  `payload.field` access first and distinguishes raw JSON reads from typed
  schema promotion.
- Added LSP diagnostic range targeting so editor underlines pin the actual
  `payload.field` member access instead of a generic binding token.
- Added LSP and VS Code fallback quick fixes that insert a schema promotion
  skeleton next to the originating `read json` binding and replace the direct
  access with the typed binding member path.
- Extended stdio code-action and diagnostic-range regression tests, and updated
  the VS Code extension contract/README so the new repair stays visible.

## Batch 387: Legacy Row Selection Warning

Status: implemented after auditing remaining `select_first_row(...)` exposure
against the current `filter` + `require_one` table workflow surface.

- Added compiler warning `W-TABLE-LEGACY-SELECT-FIRST-ROW` for
  `select_first_row(...)` so deprecated row-selection usage appears in Problems
  instead of only semantic highlighting.
- Added LSP range coverage so the warning underlines `select_first_row` rather
  than the assignment target.
- Reworded stdlib and artifact reference docs to describe
  `select_first_row(...)` as compatibility-only and keep new authoring guidance
  centered on `filter` + `require_one`.
- Updated the CLI diagnostic code list and module summary wording so public
  API tables stop advertising deterministic row selection as the preferred
  surface.

## Batch 388: Offline Response Alias Warning

Status: implemented after auditing the legacy network `fixture` option against
the preferred `offline_response` API.

- Added compiler warning `W-NET-FIXTURE-ALIAS` for HTTP/download with-blocks
  that still use `fixture = ...`, while preserving compatibility semantics.
- Added LSP and VS Code fallback quick fixes that rename `fixture` to
  `offline_response` without changing the value expression.
- Added diagnostic range coverage so the editor underlines the `fixture` option
  key, not the response file path.
- Updated the VS Code extension contract, README quick-fix list, CLI diagnostic
  reference, and stdlib cache wording so new authoring guidance stays centered
  on pinned offline responses.

## Batch 389: HTTP Response Hash Alias Warning

Status: implemented after auditing the `HttpResponse` member surface for
ambiguous hash wording.

- Added compiler warning `W-NET-RESPONSE-HASH-ALIAS` when workflow code uses
  the legacy `response.hash` alias.
- Kept `.hash` accepted for compatibility while steering new code and docs to
  `.response_hash`.
- Added LSP and VS Code fallback quick fixes that rename the member field to
  `response_hash`.
- Removed `hash` from HTTP response member completions so the exposed API no
  longer advertises the ambiguous alias.
- Updated workflow 01 and the workflow docs to use `api_response.response_hash`.

## Batch 390: Workflow Clause Semantic Highlighting

Status: implemented after comparing TextMate phrase scopes with LSP semantic
overlay behavior for public workflow phrases.

- Added LSP semantic modifiers for schema promotion connectors such as
  `promote json ... as ...` and `promote json records ... as ...`.
- Added workflow-step semantic modifiers for table workflow connectors such as
  `sort ... by ...` and `join ... with ...`.
- Added workflow-step semantic modifiers for command-style connectors such as
  `apply ... over ...`, `align ... with ...`, `resample ... to ...`,
  `fill missing ...`, and `render template ... to ...`.
- Extended LSP snapshot tests so these connector keywords stay colored when
  semantic highlighting is enabled over the TextMate fallback grammar.

## Batch 391: Report And Timeseries Clause Semantic Highlighting

Status: implemented after extending the workflow clause audit to report,
summary, and time-series statistic phrases.

- Added LSP semantic modifiers for `summarize ... by ...` so summary connector
  keywords and statistic names keep report coloring under semantic highlighting.
- Added LSP semantic modifiers for `integrate ... over ...` so the `over`
  connector and axis usage keep solver/axis meaning.
- Added report semantic modifiers for command-style `mean/max/min/duration ...
  over ...`, `plot ... over ...`, `plot ... vs ...`, and `show ...` operands.
- Extended LSP snapshot coverage for these connector keywords so TextMate and
  semantic overlays stay aligned for report/time-series authoring.

## Batch 392: System Role Semantic Token Alignment

Status: implemented after comparing system/member declaration TextMate scopes with
compiler-backed semantic token roles.

- Added an `output` semantic token modifier so system output declarations can
  keep a distinct role under VS Code semantic highlighting.
- Changed system `parameter` declarations to emit `parameter` tokens with
  `readonly` instead of generic variables, matching component parameter roles.
- Extended VS Code semantic fallback mappings so state/input/output declaration
  names still map to property/member TextMate scopes when semantic colors are
  layered over the grammar.
- Added Native IDE `.hl-mod-output` styling so local semantic-token overlays do
  not drop the new output role.
- Added LSP snapshot coverage for state/input/parameter/output member
  names in a state-space system fixture.

## Batch 393: Linear Operator Semantic Role Highlighting

Status: implemented after the Batch 392 regression pass exposed that
state-space operator names were only plain variable tokens under semantic
highlighting.

- Classified `LinearOperator[...]` typed bindings with the `solver` semantic
  modifier so names such as `operator A` keep solver coloring in VS Code and
  the Native IDE semantic overlay.
- Extended state-space semantic-token coverage to assert the operator binding
  name carries the solver role alongside state/input/output vector roles.

## Batch 394: Direct Uncertainty Compare Quick Fix

Status: implemented after reviewing linter quick-fix coverage for uncertainty diagnostics.

- Added LSP and VS Code fallback quick fixes for `E-UNC-DIRECT-COMPARE` that wrap the uncertain expression with `mean(...)`.
- Extended stdio code-action coverage so direct validation comparisons such as `validate Q < ...` keep an editor repair path.
- Updated VS Code README quick-fix wording for direct uncertainty comparison repairs.

## Batch 395: Native Workflow Sampling Contract Guard

Status: implemented after re-auditing workflow 01/02/03 for Python-free native execution.

- Re-ran `dev.bat workflows-test` and confirmed workflow 01/02/03 execute with `process_count = 0`.
- Strengthened the workflow 02 runtime artifact contract so `training_designs` and `designs` must remain generated `sample_lhs` tables with pinned seeds and counts.
- This prevents the native surrogate workflow from silently regressing to reading pre-generated sample data while still claiming native sampling.

## Batch 396: Native Workflow Wording Clarification

Status: implemented after auditing public workflow docs for fixture-shaped wording.

- Reworded the workflow overview so workflow 01 describes a native network/cache boundary with a pinned offline API response instead of a fixture boundary.
- Clarified that workflow 01 still uses the native `http get` response/cache path and does not call a Python fetcher or read a prebuilt weather table.
- Clarified that workflow 02 generates both LHS tables with native `sample lhs` steps and does not read Python-created design/model/prediction/DB artifacts.

## Batch 397: Legacy Row Selection Migration Quick Fix

Status: implemented after auditing compatibility-only table diagnostics for missing editor repairs.

- Added LSP and VS Code fallback quick fixes for `W-TABLE-LEGACY-SELECT-FIRST-ROW`.
- The repair rewrites simple single-line `select_first_row(table, return_column="field", key=value, ...)` calls into a `filter` + `require_one` + `row.field` skeleton.
- Extended stdio code-action coverage so both persistent LSP requests and `--code-actions-stdin` keep the migration action available for unsaved buffers.

## Batch 398: Download Boundary Semantic Overlay Alignment

Status: implemented after comparing TextMate `download ... to ...` phrase coloring with compiler-backed semantic tokens.

- Added LSP semantic tokens for the `to` connector in `download url(...) to file(...)` statements.
- Marked `url`, `file`, `dir`, and `join` helpers on download lines as external side-effect functions so semantic highlighting no longer flattens the destination path expression.
- Extended LSP semantic-token regression coverage so VS Code keeps download phrase coloring after semantic overlays arrive.

## Batch 399: HTTP Request Semantic Overlay Alignment

Status: implemented after the download overlay pass exposed the same gap on native HTTP request lines.

- Added LSP semantic tokens for `url(...)` helpers on `http <method> url(...)` request lines so semantic highlighting treats the target builder as part of the external side-effect boundary.
- Expanded semantic-token regression coverage for `http put`, `http patch`, `http head`, `http request`, and `http fetch` method keywords.
- Pinned line-specific assertions so extended HTTP methods and URL builders keep external/side-effect coloring after the TextMate fallback is overlaid.

## Batch 400: Write Target Semantic Overlay Alignment

Status: implemented after checking write/export lines for the same TextMate-to-semantic overlay drift seen on download and HTTP statements.

- Marked `file`, `dir`, and `join` helpers inside `write text/json/...` target expressions as side-effect functions when compiler-backed semantic tokens arrive.
- Kept `write standard_text ... to file(...)` target helpers aligned with workflow-step coloring so generated narrative outputs remain visibly distinct from ordinary builtins.
- Added line-specific semantic-token regression coverage for file, directory, and joined write targets.

## Batch 401: Export And SQLite Boundary Semantic Overlay Alignment

Status: implemented after auditing remaining file/data boundary phrases against compiler-backed semantic tokens.

- Marked `export summary to csv ...` target connectors and path helpers as side-effect tokens so joined output paths stay visible after semantic highlighting overlays TextMate scopes.
- Added explicit SQLite connection semantic tokens for `open sqlite file(...)`, including DB/external modifiers on the binding and `file`/`dir`/`join` target helpers.
- Extended LSP semantic-token regressions and VS Code fallback scope mappings for realistic export path expressions and SQLite connection targets.

## Batch 402: With-Option Path Helper Semantic Overlay Alignment

Status: implemented after auditing owner-specific `with { ... }` option value highlighting.

- Added LSP semantic tokens for `file`, `dir`, and `join` helpers inside path-like with-option values, including list values such as `expected_outputs = [file(...)]`.
- Preserved owner-specific modifiers for network fallbacks, process outputs, cache directories, materialize output roots, and render/apply template inputs/outputs.
- Extended semantic-token regressions and VS Code fallback scope mappings so option value helpers stay colored after semantic overlays arrive.

## Batch 403: Native Workflow Python-Library Guard Expansion

Status: implemented after re-auditing workflow 01/02/03 for Python and external-process regressions.

- Confirmed the three native workflow entry files contain no Python, `.py`, or `run command` source calls.
- Extended both `dev.bat workflows-test` and the Rust example smoke guard to reject common Python sampling, ML, dataframe, plotting, statistics, and HTTP library markers such as `scipy`, `sklearn`, `statsmodels`, `polars`, `requests`, and `urllib`.
- Updated CI-gate wording so the workflow guard is described as blocking Python library markers, not only direct Python executable calls.

## Batch 404: VS Code Live Editor Status Clarity

Status: implemented after reviewing the long-running editor protocol surface against the current VS Code wiring.

- Added an `editor_client` block to `EngLang: Show Tooling Status` so users can see that the extension currently uses on-demand live editor checks instead of keeping a long-running language server process open.
- Added a per-feature `features` block that maps Problems, hover, completion, definition, symbols, folding, formatting, quick fixes, and role-aware colors to the `live_editor` or `check_and_run` tool aliases.
- Extended `ide-check` coverage so future status changes keep the user-facing editor-check model and tool aliases visible.

## Batch 405: Native IDE Caret Token Copy Actions

Status: implemented after checking the textarea-backed caret insight and highlight panel action wiring.

- Added caret token copy actions in the cursor insight and Highlight panel so users can copy the exact token text or byte range without changing the editor selection.
- Reused the existing source-token line/start/length metadata and UTF-8 byte-to-code-unit conversion so copied text matches the range selected by the existing token selector.
- Extended `ide-check` coverage for the copy action helpers and data attributes.

## Batch 406: Timeseries Statistic Semantic Overlay Alignment

Status: implemented after comparing the report/uncertainty grammar fixture with compiler-backed semantic overlays.

- Marked built-in statistic helpers such as `mean`, `time_weighted_mean`, `p90`, and `p95` with `report` and `timeseries` modifiers so semantic highlighting does not flatten them to plain default-library functions.
- Extended the richer keyword semantic-token regression to cover list-style report summaries with multiple statistic helpers, including VS Code fallback scope coverage for `function.timeseries`.
- Kept the semantic-token legend unchanged; this only applies existing modifiers more consistently.

## Batch 407: VS Code Report Source Data Wording

Status: implemented after re-checking last-run report artifact labels next to the rendered HTML report.

- Renamed the user-visible `report_spec.json` artifact label from `Report Data` to `Report Source Data`, so it is distinct from the rendered `Report HTML` artifact without exposing the internal `Report Spec` name.
- Renamed the command-palette title to `EngLang: Open Last Run Report Source Data` while keeping the `englang.openReportSpec` command ID and artifact path stable.
- Extended `ide-check` command-title coverage for the clearer report source-data wording.

## Batch 408: Read-Only IO Semantic Overlay Alignment

Status: implemented after comparing TextMate `read text/json/toml` phrase scopes with compiler-backed semantic tokens.

- Added LSP semantic tokens for read-only IO bindings so `payload = read json ...` and related raw-read results carry workflow/external context.
- Marked `file`, `dir`, and `join` helpers inside `read text/json/toml` source expressions as workflow/external functions, preserving the source-expression coloring that TextMate already exposes.
- Added semantic-token regression coverage for file-backed reads and dotted response-body reads so VS Code and the Native IDE keep raw-read source expressions colorful under semantic highlighting.

## Batch 409: HeatRate Sum Quick Fix

Status: implemented after reviewing warning-only linter diagnostics for missing repair actions.

- Added LSP and VS Code fallback quick fixes for `W-STATS-SUM-001`, replacing the unsafe `sum(...)` function name with `integrate(...)` while preserving the existing source and `over=Time` arguments.
- Pinned the diagnostic underline range to the `sum` function name so the warning points at the actionable token instead of the binding name.
- Extended stdio code-action coverage, diagnostic-range coverage, README wording, and `ide-check` contract tokens for the new repair.

## Batch 410: Stdlib Module Status Quick Fixes

Status: implemented after reviewing warning-only stdlib import diagnostics for missing repair actions.

- Added LSP and VS Code fallback quick fixes for planned/internal stdlib module warnings, deleting the current `use/import eng.*` line when the user chooses to remove unsupported module metadata.
- Kept unknown-module replacement separate from status-warning removal, so misspellings still suggest the closest supported registry module.
- Extended stdio code-action coverage, README wording, and `ide-check` contract tokens for the new warning repairs.

## Batch 411: Stdlib Import Grammar Smoke Coverage

Status: implemented after checking source-visible planned/internal stdlib import coverage across semantic tokens and first-paint grammar fixtures.

- Added grammar smoke fixture coverage for `use eng.stats` and `use eng.system`, matching the LSP semantic-token coverage for planned/internal stdlib module imports.
- Pinned the `use` keyword and both `eng.*` namespace tokens in TextMate expectations so first-paint highlighting cannot regress while semantic tokens load.

## Batch 412: Workflow Example Grammar Smoke Coverage

Status: implemented after checking that representative grammar fixtures covered workflow phrases but not the actual workflow 01/02/03 entry files.

- Let the VS Code grammar smoke harness resolve expected-token fixtures from either the fixture directory or repository-relative source paths.
- Added smoke expectations against the real workflow 01/02/03 `main.eng` files for native HTTP, coverage, standard-text write, sampling, case materialization, template application, model training/prediction, SQLite write/read, plotting, and confidence-band option phrases.

## Batch 413: Required Native Workflow Entrypoint Guards

Status: implemented after reviewing workflow 01/02/03 native-execution gates for weak existence checks.

- Changed `dev.bat workflows-test` to require the named workflow 01/02/03 `main.eng` files instead of accepting any three workflow directories.
- Added the same required-entrypoint guard to the Rust example smoke path so missing canonical native workflow examples cannot be hidden by unrelated workflow additions.

## Batch 414: Uncertainty Policy Quick Fixes

Status: implemented after reviewing warning/error diagnostics for uncertainty `with` options that lacked editor repairs.

- Added LSP and VS Code fallback quick fixes for invalid uncertainty policy,
  sample-count, and seed options, replacing them with `linear`, `64`, and `7`.
- Added a quick fix for `W-WITH-UNCERTAINTY-SEED-001` that inserts `seed = 7`
  into the current `with` block when `monte_carlo` propagation lacks a
  reproducible seed.
- Extended stdio code-action coverage, README wording, and `ide-check` contract
  tokens for the new uncertainty repairs.

## Batch 415: Solver Metadata Keyword Grammar Guards

Status: implemented after comparing compiler lexer keywords with VS Code grammar smoke expectations.

- Added TextMate grammar smoke expectations for domain metadata keywords `package`
  and `version`, plus the `domain` declaration keyword.
- Added smoke expectations for solver keywords `equation`, `conservation`, and
  `connect` using the existing system/component fixture.
- This keeps first-paint VS Code highlighting from silently dropping compiler
  keywords that are already supported by the grammar source.

## Batch 416: Editor Metadata Loader Contract

Status: implemented after checking the VS Code grammar generator dependencies
against the extension metadata loader validation.

- Extended `editorMetadata.js` validation so the generated syntax catalog must
  include compiler-owned public types, quantities, and units in addition to
  keywords, workflow helpers, options, and structured member fields.
- Extended `ide-check` contract coverage so the VS Code extension keeps reading
  the compiler-owned syntax catalog instead of drifting back toward local
  language tables.

## Batch 417: Fast Assignment Reference Wording

Status: implemented after checking public language reference pages for old
version-track wording.

- Reworded `docs/reference/language/fast_assignment.md` so the local binding
  rule is described as current EngLang behavior instead of historical v8/v9
  policy.
- Replaced the old `v0.2 backfill records` phrasing with current
  review-artifact and IDE/LSP metadata wording.

## Batch 418: Golden Expected Path Quick Fix

Status: implemented after comparing golden diagnostics, compiler semantics, and IDE quick-fix coverage.

- Tightened compiler validation so `golden ... matches "..."` now emits
  `E-GOLDEN-002` instead of deferring the invalid expected path to runtime.
- Added LSP and VS Code fallback quick fixes that wrap bare golden expected
  strings as `file("...")`.
- Extended stdio code-action coverage, language reference diagnostics, README
  wording, and `ide-check` contract tokens for the golden repair.

## Batch 419: Compound Unit Semantic Token Guards

Status: implemented after checking VS Code grammar coverage against LSP semantic token regression coverage.

- Added LSP semantic token assertions for slash and exponent-style compound
  units such as `J/kg/K`, `W/m^2`, and `people/m2`.
- Kept the existing guard that slash-delimited units do not produce operator
  tokens, so semantic highlighting remains consistent with TextMate grammar
  coverage for compound units.

## Batch 420: Compiler Keyword Completion Parity Guard

Status: implemented after comparing compiler lexer keywords with LSP keyword completions and generated grammar metadata.

- Added an LSP regression test that scans compiler lexer keyword match arms and
  fails if any compiler-owned keyword is missing from `COMPLETION_KEYWORDS`.
- This keeps compiler-recognized keywords available to generated editor metadata,
  TextMate fallback highlighting, and semantic token fallback paths.

## Batch 421: Hyphenated Workflow Builtin Metadata Guard

Status: implemented after checking generated syntax catalog fields against the VS Code loader and grammar smoke contracts.

- Made the VS Code metadata loader require `hyphenated_workflow_builtins` so new
  generated catalog fields cannot be silently ignored by the extension.
- Updated the grammar builder and smoke harness to consume and verify the
  hyphenated workflow builtin catalog directly, including `latin-hypercube`.
- Extended LSP metadata and `ide-check` guards so the compiler-owned catalog,
  generated editor metadata, and VS Code grammar remain aligned.

## Batch 422: Versioned Language Reference Index Cleanup

Status: implemented after checking reference navigation for stale version-policy entry points.

- Moved the historical `language_v8.md` link out of the core language-reference
  page list and into a compatibility-link section.
- Kept the link target stable while making the focused current language pages the
  primary navigation path.

## Batch 423: CLI Command Surface Wording Split

Status: implemented after reviewing public CLI reference navigation for internal editor-tooling commands mixed into the core command list.

- Split the CLI specification command summary into user-facing package commands
  and advanced/package-smoke/editor-tooling commands.
- Renamed the snapshot metadata reference link so it reads as maintainer/editor
  tooling material rather than a normal user API.

## Batch 424: Native IDE Hyphenated Builtin Catalog Guard

Status: implemented after comparing native IDE bootstrap and lexical catalog wiring with the VS Code generated syntax metadata.

- Added a native IDE bootstrap assertion for `hyphenated_workflow_builtins`, including `latin-hypercube`, so compiler-owned workflow builtin vocabulary cannot drift between VS Code and the native IDE.
- Extended `ide-check` UI contracts to require both camelCase and snake_case hyphenated builtin field handling in the native IDE lexical catalog path.

## Batch 425: Native IDE Constant Highlight Parity

Status: implemented after comparing VS Code grammar constants, LSP language constants, and native IDE fallback lexical constants.

- Added `asc` and `desc` to native IDE fallback constant highlighting so table sort directions match VS Code and LSP semantic highlighting.
- Extended `ide-check` to compare native IDE fallback constants against the compiler-owned LSP `LANGUAGE_CONSTANT_KEYWORDS` list, preventing future constant vocabulary drift.

## Batch 426: Editor Metadata CLI Wording Split

Status: implemented after reviewing maintainer-facing CLI docs for snapshot/editor metadata ambiguity.

- Reworded the advanced editor metadata reference to present `--snapshot` and `--editor-metadata` as separate maintainer JSON surfaces with separate format markers.
- Added `eng-lsp.exe --editor-metadata` to the CLI spec command example and described its static semantic legend, syntax catalog, and completion fallback output.

## Batch 427: Documentation Comment Semantic Highlighting

Status: implemented after comparing VS Code TextMate doc-comment scopes with native IDE and LSP semantic highlighting behavior.

- Added a `documentation` semantic token modifier for `///` comments so VS Code semantic highlighting and native IDE checked buffers can distinguish documentation comments from ordinary comments.
- Added native IDE lexical fallback styling for `///` comments and mapped `comment.documentation` back to the TextMate documentation-comment scope.

## Batch 428: Native IDE Sidebar Label Clarity

Status: implemented after reviewing native IDE side-tab labels against the IDE usability wording checklist.

- Replaced abbreviated native IDE side-tab labels (`Vars`, `Net`, `Flow`, `Obj`, `Asm`) with clearer labels (`Variables`, `Network`, `Workflow`, `Objects`, `Assembly`).
- Extended `ide-check` to reject the old abbreviated labels so the primary review/navigation surface stays understandable.

## Batch 429: Native Workflow Positive Artifact Wording

Status: implemented after re-checking workflow 01/02/03 public docs for wording that could imply Python-created intermediate artifacts.

- Reworded the native surrogate workflow docs to say the design tables, model card, prediction manifest, DB manifest, and SQLite readback artifacts are materialized during the native run.
- Extended `workflows-test` public-doc guards to reject `created by Python` and `Python-created` wording in native workflow documentation.

## Batch 430: VS Code Tooling Status Wording

Status: implemented after reviewing `EngLang: Show Tooling Status` for user-facing IDE terminology.

- Reworded the status payload from fresh/short-lived request phrasing to on-demand live editor checks.
- Extended `ide-check` to reject the older internal request wording in the VS Code command handler.

## Batch 431: Workflow 02 Dual Sample Table Smoke

Status: implemented after checking workflow 02 artifacts for native sampling evidence beyond Python/process absence.

- Strengthened `workflows-test` so both generated LHS sample tables must be present: `training_designs` with seed 42/count 8 and `designs` with seed 84/count 3.
- Added the same structured sample-table contract to the Rust example smoke gate, including generated status, row hashes, parameter columns, and duplicate-case checks.

## Batch 432: LSP Unit/Builtin Semantic Token Split

Status: implemented after inspecting workflow 03 semantic tokens for unit/function overlap.

- Changed the LSP lexical semantic scanner to identify unit ranges before word/builtin ranges so unit tokens such as `min` in `10 min` and denominator unit names in `1/min` are not also emitted as report/timeseries functions.
- Added a regression that keeps `min(Q_series)` highlighted as a builtin function while preserving `min` duration units as unit tokens only, even when a unit symbol and builtin name overlap.

## Batch 433: TextMate Unit/Builtin Highlight Split

Status: implemented after checking the same `min` unit/function overlap in VS Code TextMate first-render highlighting.

- Moved TextMate `#units` includes ahead of `#builtins` wherever both fallback scopes share a pattern list, so duration literals such as `10 min` color as units before builtin fallback rules can claim them.
- Added unit regex guards and grammar smoke regressions so `min(Q_series, axis=Time)` remains a builtin stat-axis call while `max_gap=10 min` remains a quantity literal with a unit token.
- Strengthened `vscode-grammar-test` with an include-order contract and a fixture-context guard that prevents unit scopes from matching function-call names such as `min(...)`.

## Batch 434: Native Workflow Python Guard Expansion

Status: implemented after re-checking workflow 01/02/03 entrypoints and public workflow docs for Python/process assumptions.

- Expanded `workflows-test` source guards to reject direct `py` launcher, pip/conda/venv/ipython/pytest markers, and additional Python data/ML stack markers such as `pyarrow`, `xarray`, `tensorflow`, `pytorch`, and `torch`.
- Mirrored the expanded Python/tooling marker list in the Rust example smoke guard so packaged example checks cannot drift from the PowerShell workflow gate.
- Added public-doc wording guards for `generated by Python`, `Python-generated`, `Python-made`, `Python-backed`, and `Python-side` so workflow 01/02/03 docs keep describing native artifact materialization.

## Batch 435: VS Code Diagnostics Mode Wording

Status: implemented after reviewing user-facing VS Code command and Settings wording for linter usability.

- Renamed the visible command from `EngLang: Switch Problems Source...` to `EngLang: Switch Diagnostics Mode...` while keeping the existing `englang.problemsSource` setting key as the compatibility surface.
- Reworded the quick pick placeholder, confirmation message, settings descriptions, README, and tooling status payload from "Problems source" to diagnostics mode so users see the behavior rather than the internal source switch.
- Updated `ide-check` contracts to pin the clearer command title, lint-on-change setting wording, and tooling status `diagnostics_mode` field.

## Batch 436: VS Code Diagnostics Mode Setting Alias

Status: implemented after noticing the Settings UI still exposed the legacy `englang.problemsSource` key even though the visible command wording had moved to diagnostics mode.

- Added `englang.diagnosticsMode` as the primary contributed setting and changed `EngLang: Switch Diagnostics Mode...` to write that key.
- Kept existing `englang.problemsSource` and `englang.diagnosticsBackend` values as code-only compatibility aliases, with `diagnosticsMode` taking priority when both are present.
- Added a new visible command id, `englang.switchDiagnosticsMode`, while still registering the old `englang.switchProblemsSource` command id for existing keybindings and scripts.
- Updated `ide-check` to reject exposing the legacy setting/command in package metadata and to verify the new setting, command id, and compatibility read path.

## Batch 437: VS Code System Member Highlight Roles

Status: implemented after reviewing the syntax-highlighting TODO and finding that solver/system declarations still collapsed several different member names into the same generic property color.

- Split TextMate captures for `state`, `input`, `parameter`, `output`, and `operator` member declarations so their names can receive role-specific fallback colors before semantic tokens arrive.
- Added lexical coverage for `equation <name>:` declarations so solver equation names are visible like function/operator names.
- Extended VS Code semantic fallback mappings, token-scope docs, grammar smoke expectations, and `ide-check` contracts for the new role scopes.

## Batch 438: Stdlib Boundary Note Implementation Wording

Status: implemented after comparing native workflow TODO items with current module boundary notes and finding that a few notes still described implemented surfaces as planned or future-only.

- Updated `eng.case` notes to describe implemented `materialize cases` and `apply case_input_template over cases` support while leaving only scheduler run/collect execution as planned.
- Updated `eng.io` notes to point typed JSON/TOML promotion to the implemented `eng.config` surface instead of calling it a future boundary.
- Updated `eng.fs` notes and module registry wording so `mkdir` is listed with implemented copy/move/delete generated-output operations.
- Added a `docs-check` guard that scans `stdlib/eng/*.eng` for the stale planned/future wording.

## Batch 439: VS Code String Interpolation Expression Highlighting

Status: implemented after reviewing the syntax-highlighting TODO item that still called out interpolation as too identifier-centered.

- Expanded TextMate interpolation patterns so `{...}` bodies can color function calls, dotted properties, `args.*` references, unit-bearing literals, operators, punctuation, and bare bindings before semantic tokens arrive.
- Added grammar fixture coverage for an interpolation expression with `mean(...)`, `sensor.T_supply + 1 K`, `axis=Time`, and a format spec.
- Documented the interpolation format scopes and pinned them in the VS Code grammar contract.

## Batch 440: VS Code Args Member Completion Fallback

Status: implemented after reviewing the IDE TODO and finding that local member completions covered HTTP/sample/case pseudo-members but not the current file's `args {}` fields before an LSP snapshot is available.

- Added a lightweight `args {}` scanner to the VS Code completion provider so `args.` can suggest fields declared in the current document even before live compiler completion returns.
- Kept these suggestions in the local fallback path only, so compiler/LSP completions still win when available.
- Pinned the helper names in `ide-check` to keep the fallback from regressing during future provider refactors.

## Batch 441: VS Code Schema Binding Member Completion Fallback

Status: implemented after reviewing current workflow examples and finding that promoted schema bindings such as `stations` and `weather` only receive member completions after LSP/compiler analysis returns.

- Added a current-document schema scanner for `schema Name { ... }` fields and `promote csv/json/toml ... as Name` bindings.
- Wired those inferred schema fields into the existing local member-completion fallback so `binding.` can suggest schema fields before live completion data arrives.
- Pinned the schema-completion helpers in `ide-check` so future completion-provider refactors keep the fallback path intact.

## Batch 442: Native IDE Member Completion Fallback

Status: implemented after comparing the native IDE completion path with the new VS Code local member fallback and finding that `args.` and promoted schema bindings had no current-buffer suggestions before a fresh check result.

- Added native IDE current-buffer member completion for `args { ... }` fields.
- Added native IDE current-buffer member completion for `schema Name { ... }` fields promoted through `promote csv/json/toml ... as Name` bindings.
- Pinned the native IDE completion helper names and duplicate-function guard in `ide-check` so this fallback stays aligned with future editor changes.

## Batch 443: VS Code Interpolation Unit Quick Fix

Status: implemented after reviewing remaining linter diagnostics and finding that incompatible `print` / `write text` interpolation units had source ranges but no local VS Code quick fix when LSP code actions were unavailable.

- Added local quick fixes for `E-PRINT-FMT-003` and `E-WRITE-FMT-003` that remove only the incompatible interpolation unit while preserving the expression and precision.
- Added range selection that prefers the diagnostic-highlighted interpolation and falls back to the first matching unit on the line.
- Pinned the new quick-fix helpers in `ide-check` so interpolation linting remains actionable in VS Code.

## Batch 444: VS Code Unterminated Interpolation Quick Fix

Status: implemented after reviewing string-format linter diagnostics and finding that `E-PRINT-FMT-001` / `E-WRITE-FMT-001` had source ranges but no local repair when live code actions were unavailable.

- Added local VS Code quick fixes that insert the missing `}` before the enclosing string literal closes.
- Scoped the edit to the diagnostic interpolation opener so `print` and `write text` repairs do not rewrite unrelated text on the same line.
- Updated extension quick-fix docs and pinned the helper names in `ide-check`.

## Batch 445: Native IDE User-Facing Wording Cleanup

Status: implemented after auditing public IDE docs and dev help for implementation-detail wording such as `Tauri IDE`.

- Reworded user/reference docs to describe `eng-ide.exe` as the portable native IDE rather than exposing the UI implementation stack.
- Updated dev help/package guide text so `ide-check` and packaged workflow labels use native IDE wording.
- Left internal crate/config references unchanged where they describe implementation files rather than user-facing behavior.

## Batch 446: Plot Command Highlighting Consistency

Status: implemented after comparing first-paint grammar coverage with real examples that use multi-series and named plot forms.

- Added a TextMate fallback scope for `plot` commands that use `and`-joined series or named plot functions such as `histogram`, `parity`, and `residuals`.
- Extended grammar fixtures, expected tokens, and the token-scope contract so plot command highlighting does not fall back to scattered generic keyword coloring.

## Batch 447: Read JSON/TOML API Wording

Status: implemented after finding stale language-reference wording that implied JSON/TOML could not be structured at all.

- Reworded the read-only I/O section so `read json/toml` is described as raw UTF-8 bindings with provenance, while `promote json/toml ... as SchemaName` is the supported structured validation path.
- Updated the rule table and kept the direct-field-access rule intact so users still know to promote raw JSON before using schema fields.

## Batch 448: Native IDE Plot Semantic Highlighting

Status: implemented after comparing the VS Code plot grammar fallback with the shared LSP semantic tokens consumed by the native IDE.

- Added report-function semantic tokens for function-style plot heads such as `plot histogram(...)`, `plot parity(...)`, and `plot residuals(...)`.
- Pinned multi-series `plot <a> and <b> over <axis>` semantic coverage so native IDE and VS Code highlighting keep report variables and clause keywords colorful after the first LSP check.

## Batch 449: Current Native IDE Wording Cleanup

Status: implemented after finding current/reference docs that still described the public IDE as a Tauri/WebView tester surface.

- Reworded current status, track, roadmap, CLI, and development docs to call `eng-ide.exe` the portable native IDE.
- Left implementation-file and archived release-note wording alone where it is historical or describes the underlying UI stack.

## Batch 450: Plot Keyword Catalog Parity

Status: implemented after checking native IDE stale-buffer lexical fallback against the LSP semantic plot-function coverage.

- Added `parity` and `residuals` to the compiler-owned editor syntax keyword catalog with report modifiers.
- Regenerated VS Code editor metadata so native IDE fallback highlighting and VS Code completion fallback see the same plot report vocabulary before semantic analysis returns.

## Batch 451: Native IDE Fallback Plot Keywords

Status: implemented after comparing the native IDE initial lexical fallback with the compiler-owned plot keyword catalog.

- Added plot/report words such as `line`, `bar`, `histogram`, `distribution`, `parity`, and `residuals` to the native IDE fallback keyword list.
- Extended `ide-check` contract coverage so the fallback vocabulary keeps those report plot words while the compiler-owned syntax catalog remains the primary source after bootstrap.

## Batch 452: Workflow Member Completion Binding Fallback

Status: implemented after comparing current workflow examples with local member completion fallback behavior.

- Added VS Code current-buffer binding inference for `http ...`, `sample ...`,
  `materialize cases ...`, and `apply ... over ...` assignments so custom names
  such as `api_response.`, `training_designs.`, and `case_inputs.` get member
  completions before live LSP results arrive.
- Added matching native IDE member-completion fallback using the shared generated
  syntax catalog fields.
- Extended `ide-check` contract coverage so workflow result field completions
  stay wired in both editor surfaces.

## Batch 453: Workflow Phrase Operator Highlighting

Status: implemented after comparing public `render template ... to ...` examples with TextMate phrase highlighting.

- Added operator-token inclusion inside single-line workflow phrase bodies such
  as write, read, promote, open sqlite, export summary, and render template, so
  `to`, `as`, and other clause operators color consistently across command-style
  workflow syntax.
- Added a focused grammar fixture and smoke expectations for
  `render template args.template_source to args.rendered_output`.
- Added a grammar-test guard that keeps the `render template` phrase wired to
  operator highlighting during future TextMate refactors.

## Seed-To-Implementation Candidates

- Cache replay/invalidation: network offline-response cache
  materialization/replay is implemented with hash checks; broader process/model
  replay and explicit invalidation remain to be designed around artifact safety.
- Live network execution: live HTTP(S) GET/download is implemented with timeout,
  retry, body limit, SHA-256 verification, and cache replay; broaden request
  body/auth policy.
- Model training surface: native `train regression <table>` now feeds the
  existing model-card, metrics, and prediction-table path; future work is
  broader algorithm coverage and clearer multi-model naming.
- Case orchestration: current case manifests are materialized through workflow
  records; a native `apply/run cases` surface needs scheduler, resume, cache,
  and failure policy.
- DB query support: typed SQLite table readback is implemented; arbitrary query
  APIs, parameter binding, and query transaction policy remain to be designed.

## Native IDE Usability Candidates

- Continue improving the caret token insight with richer source range actions
  once the textarea-backed editor can expose them without fighting text
  selection.
- Continue reviewing inspector workflows for dense, repeated debugging tasks.

## VS Code Linter And Highlighting Candidates

- Promote the VS Code extension from on-demand live editor checks to a
  long-running editor client when the protocol surface is stable.
- Broaden cross-file go-to-definition beyond static file imports once bundled
  module symbols expose definition URI/range metadata.
- Continue expanding compiler-backed semantic token coverage for richer workflow
  step references as additional source spans become first-class metadata.
- Continue expanding snapshot coverage for grammar and completion vocabulary
  as new workflow phrases become public.
- Surface richer quick fixes for diagnostics that need broader semantic context.

## Docs Cleanup Candidates

- Remove or archive duplicate historical docs once their current claims are
  represented in `docs/current/status.md`, `docs/current/workflow_modules.md`,
  or reference docs.
- Keep public user docs short and task-oriented; move implementation history
  to `docs/internal` or `docs/archive`.
- Make `docs/README.md` the single navigation entry and avoid parallel indexes
  that disagree.
- Generated tables should name their source, especially module status and
  diagnostics catalogs.
- Delete stale command examples when the CLI no longer supports them.

## Batch 463: Node-Free JavaScript Structure Check

Status: implemented after `ide-check` skipped JavaScript syntax checks on a
machine without Node.

- Added a Node-free structural fallback for VS Code extension and native IDE
  JavaScript files so `ide-check` still catches unbalanced brackets, braces,
  parentheses, strings, and block comments when Node is unavailable.
- Kept `node --check` as the authoritative syntax check whenever Node is
  installed and executable; actual Node syntax failures now remain failures
  instead of being reported as skipped checks.

## Batch 464: Semantic Highlight Debug Contract Guard

Status: implemented after the VS Code highlight inspection command gained a
structured debug payload.

- Extended `ide-check` so the VS Code highlight inspection command title must
  stay user-facing as `EngLang: Inspect Highlight Tokens (Semantic)`.
- Added contract coverage for the structured debug JSON sections: `summary`,
  `legend`, `samples`, normalized `tokens`, `raw`, and the legacy compatibility
  fields consumed by older docs or scripts.

## Batch 465: Diagnostics Mode Internal Naming

Status: implemented after auditing VS Code diagnostics setting wording for stale
Problems-source/backend names.

- Renamed the VS Code extension's internal diagnostics selector helpers from
  `problemsSource`/`diagnosticsBackend` to `diagnosticsMode` and
  `diagnosticsRuntime`, while keeping old settings as code-only compatibility
  aliases.
- Kept output-panel wording on user-facing `file` and `live editor` labels so
  runtime keys such as `eng-cli` and `lsp-snapshot` stay internal.

## Batch 466: Native IDE Wording Cleanup

Status: implemented after auditing public and maintainer docs for stale tester
IDE and implementation-framework wording.

- Reworded README, development layout notes, internal walkthroughs, and dev help
  from stale tester/framework terminology to `portable native IDE` and
  `eng-ide.exe`-oriented language.
- Left real package/runtime dependency names such as `WebView2Loader.dll` and
  Tauri config filenames intact where they describe actual files.

## Batch 467: Block Opener Scope Consistency

Status: implemented after reviewing VS Code first-paint highlighting for block keywords.

- Gave general and validation block openers phrase-level `meta.block.*` scopes while keeping keyword and brace captures separate.
- Updated grammar smoke expectations so `args`, `report`, `where`, `on`, `constraints`, and `missing` are tested as explicit keyword captures instead of loose header substrings.
- Documented the block opener scope contract so future grammar work does not re-flatten these headers.

## Batch 468: Native IDE Doc Comment Toggle Guard

Status: implemented after reviewing native IDE comment-toggle behavior against the doc-comment policy.

- Changed native IDE Ctrl+/ detection so ordinary `//` comments are recognized without treating `///` documentation comments as normal line comments.
- Added an `ide-check` guard rejecting the stale regex that would strip two slashes from `///` and leave an invalid `/` prefix.
- Preserved the canonical `#` insertion behavior for newly commented lines.

## Batch 469: Empty Interpolation Quick Fix

Status: implemented after reviewing string-format diagnostics for quick-fix gaps.

- Added VS Code local and eng-lsp code actions for `E-PRINT-FMT-002` and `E-WRITE-FMT-002` that remove empty `{}` interpolations.
- Added LSP stdio regression coverage for the new quick fix.
- Extended `ide-check` and VS Code README wording so empty interpolation repairs remain part of the editor contract.

## Batch 470: Unresolved Interpolation Quick Fix

Status: implemented after reviewing string-format diagnostics that still required manual cleanup.

- Added VS Code local and eng-lsp code actions for `E-PRINT-FMT-004` and `E-WRITE-FMT-004` that convert unresolved `{...}` placeholders to literal text.
- Added LSP stdio regression coverage for the quick fix.
- Extended `ide-check` and VS Code README wording so unresolved-interpolation repair stays in the editor contract.

## Batch 471: LSP Interpolation Unit Quick Fix Parity

Status: implemented after comparing VS Code local quick fixes with eng-lsp code actions.

- Added an eng-lsp code action for `E-PRINT-FMT-003` and `E-WRITE-FMT-003` that removes incompatible interpolation display units while preserving valid precision format prefixes.
- Added stdio regression coverage so the LSP code-action path matches the VS Code local fallback for interpolation unit repairs.
- Extended `ide-check` coverage so future LSP quick-fix work cannot drop the format-unit repair contract.

## Batch 472: LSP Unterminated Interpolation Quick Fix Parity

Status: implemented after comparing string interpolation local quick fixes with eng-lsp code actions.

- Added an eng-lsp code action for `E-PRINT-FMT-001` and `E-WRITE-FMT-001` that inserts the missing `}` before the closing string quote.
- Added stdio regression coverage for the unterminated interpolation close action.
- Extended `ide-check` coverage so the LSP string-format repair set stays aligned with the VS Code local fallback.

## Batch 473: Workflow Fixture Wording Cleanup

Status: implemented after re-checking workflow 01/02/03 docs against the no-Python native workflow contract.

- Reworded workflow 03 expected review wording from a CSV fixture to a checked CSV input.
- Extended `workflows-test` public-doc guards so workflow docs cannot reintroduce that fixture-first wording.

## Batch 474: TimeSeries Semantic Token Consistency

Status: implemented after reviewing VS Code semantic coloring gaps for TimeSeries workflow helpers.

- Added the `timeseries` semantic modifier to `integrate`, `der`, `delay`, `sum`, `check coverage`, `fill missing`, `align`, and `resample` token paths.
- Marked command-style TimeSeries operands and clause keywords with the same modifier so source values, properties, and helper keywords color consistently.
- Added the missing VS Code `keyword.timeseries` fallback scope mapping and extended LSP tests so new semantic token pairs cannot lose theme fallback coloring.

## Batches 475-528: Compact Current-Backlog Archive

Status: archived from the current usability backlog to keep the active file focused on open work and the most recent changes.

- Batch 475: Broadened VS Code semantic fallback scopes for keyword workflow/model/timeseries clauses and added contract guards.
- Batch 476: Added VS Code highlight inspection semantic selector and TextMate fallback-scope debug output.
- Batch 477: Added observed base semantic selector fallback scopes for VS Code highlighting consistency.
- Batch 478: Added VS Code cursor-specific highlight token inspection.
- Batch 479: Added lsp-check coverage for observed VS Code semantic fallback selector mappings.
- Batch 480: Added structured workflow 02 native sampler/model/prediction/DB artifact guards.
- Batch 481: Trimmed completed editor batch notes from the token scope contract doc.
- Batch 482: Reworded user-facing editor highlight docs away from internal token metadata terms.
- Batch 483: Reworded the native IDE caret highlight empty state away from semantic-token terminology.
- Batch 484: Broadened VS Code TextMate operator-word fallback for workflow glue words and added grammar smoke expectations.
- Batch 485: Added workflow 02 smoke coverage for native typed SQLite readback structured reads.
- Batch 486: Reworded user tutorial execution headings away from `Run Command` and added a docs-check guard.
- Batch 487: Added nearest same-line highlight hints to the native IDE caret insight and Highlight panel.
- Batch 488: Added a VS Code reinstall preflight so open VS Code windows are caught before release packaging.
- Batch 489: Added Native IDE Problems copy actions for shareable diagnostic details.
- Batch 490: Added Native IDE Copy visible diagnostics for filtered Problems results.
- Batch 491: Tightened VS Code TextMate validation highlighting for `check coverage` clause words.
- Batch 492: Broadened workflow 01/02/03 native-only source guards to every `.eng` file in each workflow directory.
- Batch 493: Split VS Code TextMate TimeSeries command verbs from call-style helper highlighting.
- Batch 494: Reclassified command-style VS Code TextMate workflow verbs as workflow keywords while preserving call-style helper function coloring.
- Batch 495: Aligned LSP semantic token types and VS Code keyword fallback scopes for command-style workflow verbs.
- Batch 496: Added Native IDE Copy visible highlights for filtered Highlight panel token rows.
- Batch 497: Documented VS Code `keyword.defaultLibrary` fallback intent for command-style builtins.
- Batch 498: Clarified VS Code highlight inspection wording and fixed Tooling Status diagnostics-source output.
- Batch 499: Expanded VS Code grammar smoke coverage for sampling, DB mode, boolean/nullish, and plot keyword variants.
- Batch 500: Covered every generated VS Code syntax keyword at least once in grammar smoke expectations.
- Batch 501: Implemented native `collect results <CaseOutput>` as CaseResultCollection tables and wired workflow 02/editor metadata coverage.
- Batch 502: Added VS Code grammar smoke guards for generated keyword expected-token coverage.
- Batch 503: Reworded current solver diagnostics and docs away from seed-only implementation language.
- Batch 504: Added semantic highlighting coverage for function-style `plot line(...)` and `plot bar(...)`.
- Batch 505: Made unsupported `apply run_case over ...` scheduling explicit instead of inferring CaseOutput.
- Batch 506: Added Native IDE highlight selector visibility for VS Code semantic-token parity debugging.
- Batch 507: Reworded external model/DB adapter sample metadata away from fixture terminology.
- Batch 508: Added Native IDE caret highlight quick filters for semantic selectors.
- Batch 509: Added Native IDE Highlight selector count summary and selector filtering hints.
- Batch 510: Added VS Code fallback scope mapping for deprecated function semantic tokens.
- Batch 511: Added VS Code highlight inspection selector counts and selector sample groups.
- Batch 512: Tagged VS Code legacy/deprecated diagnostics with the VS Code Deprecated diagnostic tag.
- Batch 513: Added VS Code Problems diagnostic-code links to the relevant EngLang reference docs.
- Batch 514: Broadened native workflow public-doc wording guards to every docs/workflows page.
- Batch 515: Added TextMate first-paint highlighting for `args { ... }` argument declarations.
- Batch 516: Scoped TextMate declaration colons for args and field declarations.
- Batch 517: Added TextMate first-paint highlighting for typed const declarations.
- Batch 518: Backed generic function-call named argument highlighting with compiler workflow options plus function-style aliases.
- Batch 519: Added TextMate first-paint highlighting for schema collection types.
- Batch 520: Added schema collection types to the LSP/editor public type catalog.
- Batch 521: Added VS Code semantic fallback coverage for array suffix type scopes.
- Batch 522: Added editable VS Code insert snippets for generic type completions.
- Batch 523: Extended Rust workflow native-only guards to every workflow `.eng` source.
- Batch 524: Added VS Code insert snippets for common helper and workflow completions.
- Batch 525: Moved completion insert text/snippets into LSP editor metadata.
- Batch 526: Covered the full LSP semantic legend with VS Code fallback scopes.
- Batch 527: Made uncertainty-source quick fixes infer units from the diagnostic line.
- Batch 528: Made Native IDE completions consume LSP insert snippets and select the first editable placeholder.

## Batches 529-570: Compact Current-Backlog Archive

Status: archived from the current usability backlog to keep the active file focused on open work and the most recent changes.

- Batch 529: Added optional VS Code EngLang Dark/Light themes with explicit role-aware semantic colors.
- Batch 530: Reworded VS Code quick-fix docs away from skeleton language and added a wording guard.
- Batch 531: Reworded current workflow track scope away from skeleton language and added it to docs wording guards.
- Batch 532: Added portable package and VSIX smoke coverage for VS Code grammar, snippets, generated editor metadata, and EngLang color themes.
- Batch 533: Clarified Native IDE Problems and Terminal placeholder/help wording for supported commands and one-line EngLang statements.
- Batch 534: Added `completion_items` editor metadata as the preferred completion catalog API while retaining `completion_seed` as a compatibility alias.
- Batch 535: Added version-aware LSP document cache and versioned publishDiagnostics coverage for persistent editor sessions.
- Batch 536: Renamed VS Code extension completion provider wiring from completionSeed to completionItems while keeping generated `completion_seed` as a metadata-only legacy alias.
- Batch 537: Added explicit VS Code EngLang Dark/Light base semantic token colors so semantic highlighting does not fall back to host theme defaults for core token types.
- Batch 538: Archived compact summaries for batches 475-528 from the current usability backlog so the active file stays task-oriented.
- Batch 539: Guarded VS Code live stdin requests against stale document versions and fixed each request to the source text captured at launch.
- Batch 540: Added stale-document guards to VS Code completion, hover, symbols, definition, folding, semantic-token, formatting, and code-action providers before using live or cached editor results.
- Batch 541: Extended native workflow gates so public workflow docs and expected summaries reject Python/notebook markers and run-command wording for workflows 01/02/03.
- Batch 542: Expanded VS Code TextMate fallback highlighting for native workflow command verbs, validation verbs, and sampling method literals outside full phrase matches.
- Batch 543: Ran VS Code extension install through an ignored temporary working directory so CLI debug logs do not dirty the checkout, and documented the reinstall behavior.
- Batch 544: Added summary-first VS Code tooling status output with clearer executable source, fallback, availability, diagnostics, and role-coloring wording.
- Batch 545: Aligned VS Code TextMate fallback colors for TimeSeries quality verbs and added partial-edit fallback coverage for `require_one`.
- Batch 546: Renamed the top-level output manifest label to generated output list across CLI, VS Code commands, and docs.
- Batch 547: Made VS Code diagnostics output show the selected diagnostics source/tool path and point editor-JSON failures to Tooling Status.
- Batch 548: Added a Tooling Status action and output-panel hint when VS Code highlight inspection cannot obtain semantic highlight data.
- Batch 549: Scoped VS Code quick-fix computation to Quick Fix requests so refactor/source-action menus stay clean.
- Batch 550: Added VS Code and native IDE fallback coloring for solver Jacobian and uncertainty policy literals.
- Batch 551: Reworded advanced solver example docs so implemented narrow solve fixtures do not read as seed-only paths.
- Batch 552: Promoted editor constants and operator words into generated LSP metadata so VS Code grammar and native IDE lexical coloring can stay aligned.
- Batch 553: Switched VS Code TextMate operator-word fallback generation to the LSP syntax catalog with compatibility aliases for legacy clause words.
- Batch 554: Added TextMate grammar build and smoke guards so generated constants and operator words cannot silently drift from LSP editor metadata.
- Batch 555: Moved VS Code TextMate keyword-group fallback lists into generated LSP editor metadata so first-paint keyword scopes share the compiler-owned catalog.
- Batch 556: Added compiler-owned block-opener keyword groups so partial `args`, `where`, `with`, and `on` edits keep block-keyword coloring before full parse context is available.
- Batch 557: Mapped semantic keyword declaration/local fallbacks to block-opener TextMate scopes so `args` and `where` retain block coloring after semantic overlay.
- Batch 558: Made VS Code last-run artifact pickers and review-panel artifact links share availability state so existing outputs sort first and missing optional artifacts are labeled clearly.
- Batch 559: Added plain status summaries to VS Code highlight inspection JSON so token absence and missing fallback-scope coverage are visible without reading raw rows first.
- Batch 560: Aligned VS Code and native IDE caret-near highlight distance checks with half-open token ranges so token-end positions no longer read as inside the previous token.
- Batch 561: Added a plain Native IDE Highlight panel status summary so stale checks, empty highlight results, and filters that hide all ranges are visible before reading token tables.
- Batch 562: Added per-token copy actions to the Native IDE Highlight table so individual highlight text and source ranges can be copied without using the full visible-highlight export.
- Batch 563: Made the bundled VS Code EngLang Dark/Light themes directly color every semantic selector contributed by the extension and guarded that coverage against drift.
- Batch 564: Made native case-template apply outputs report rendered CaseOutput status/counts after files and render manifests are actually written, replacing workflow 02's planned-count surface with rendered-count evidence.
- Batch 565: Made CaseResultCollection aggregate status report collected/partial/missing/blocked/empty so workflow 02 no longer shows collected rows as status=complete.
- Batch 566: Extended native workflow smoke gates to reject process/run-command/Python metadata in saved static and runtime run graphs, not just source text and process_results.json.
- Batch 567: Made VS Code and native IDE fallback member completions recognize function-style `apply(..., over=...)` CaseOutput bindings and property-source `collect results` bindings.
- Batch 568: Aligned VS Code fallback member completions with the native IDE for CaseResultCollection-like receivers such as `case_results.` and `case_result_collection.`.
- Batch 569: Updated VS Code and native IDE CaseOutput fallback receiver heuristics to recognize rendered/blocked wording alongside planned/input/output/manifest names.
- Batch 570: Moved shared starter snippets such as top workflow, args block, schema csv, test block, promote csv, plot line, and log info into LSP-generated completion metadata so VS Code and the native IDE use the same catalog.

## Batches 571-650: Compact Current-Backlog Archive

Status: archived from the current usability backlog to keep the active file focused on open work and the most recent changes.

- Batch 571: Made the native IDE lexical fallback preserve compiler-owned keyword groups and reuse role colors before semantic-highlight data is available.
- Batch 572: Removed VS Code static snippets whose prefixes duplicate generated completion labels and added package guards so compiler-owned snippet insert text remains the single source for those suggestions.
- Batch 573: Made Native IDE Highlight panel category, detail, and selector chips clickable filters so users can inspect role-aware colors by token type or semantic modifier directly.
- Batch 574: Clarified current workflow docs so implemented CaseTable/CaseOutput materialization is not confused with the still-planned general run-case scheduler/resume/cache policy.
- Batch 575: Extended VS Code highlight inspection to report direct semantic selector coverage, so generic fallback coloring can be distinguished from fully mapped role colors.
- Batch 576: Documented the implemented native network request-body and secret redaction contract in public reference docs and CLI diagnostic code lists.
- Batch 577: Clarified cache invalidation wording across stdlib docs, side-effect policy, generated editor metadata, and current backlog so implemented manifest-path deletion is not described as planned.
- Batch 578: Added LSP semantic tokens for string interpolation variables, member fields, format precision, and format units so VS Code role-aware highlighting does not flatten workflow output strings.
- Batch 579: Added `row_preview` with case IDs, display values, numeric values, and units to `typed_payload.sample_tables[]` so native sampling exposes generated rows directly instead of only metadata and hashes.
- Batch 580: Exposed `samples.row_preview` as a runtime sample-table metadata binding and added matching compiler typing, LSP member completion, semantic-token coverage, and docs.
- Batch 581: Split VS Code TextMate dotted paths into path and member scopes, added first-paint coverage for `samples.row_preview`, and colored member segments in the bundled themes.
- Batch 582: Moved member-path TextMate fallback ahead of broad dotted-path regexes in interpolation, validation, function-call, and `with` expression contexts, with a grammar guard for ordering drift.
- Batch 583: Added `case_inputs.expected_count` as the preferred CaseOutput count binding, kept `planned_count` as a compatibility field, and guarded public workflow docs against stale planned-count wording.
- Batch 584: Added case/workflow status literals `planned`, `rendered`, and `collected` to the compiler-owned editor constant catalog, TextMate status-condition fallback, and grammar fixtures so native case statuses color consistently.
- Batch 585: Gave native workflow `status = planned/rendered/collected/missing` option values workflow-step semantic modifiers, with LSP snapshot coverage so semantic overlay keeps the same role-aware coloring after first paint.
- Batch 586: Aligned native case collection status literals `partial` and `empty` with the editor constant catalog, TextMate status-condition fallback, grammar fixtures, and workflow-step semantic-token coverage.
- Batch 587: Added LSP semantic-token context for `status ==`/`status !=` workflow conditions so condition keys and status literals keep workflow-step coloring after semantic overlay.
- Batch 588: Added TextMate grammar expected-token guards for `status == partial` and `status != empty` so first-paint workflow status condition coloring cannot drift from the fixture coverage.
- Batch 589: Moved workflow status-condition literal generation to LSP editor metadata via `syntax_catalog.workflow_status_literals`, removing the hardcoded TextMate status list and adding build/test guards against drift.
- Batch 590: Made the native IDE lexical fallback consume `syntax_catalog.workflow_status_literals` and color `status =`, `status ==`, and `status !=` literals as workflow-step tokens before semantic results arrive.
- Batch 591: Updated workflow 02 to expose native sampler `row_preview` bindings in console output, reports, and `sampling_summary.txt`, with runtime contract coverage so the workflow shows generated sample rows rather than only seed/count metadata.
- Batch 592: Documented `syntax_catalog.workflow_status_literals` in the editor token-scope contract and added a VS Code extension contract guard so workflow status literal coloring stays generated across TextMate and native IDE fallback paths.
- Batch 593: Removed the native IDE hardcoded workflow-status literal fallback list so `status =`, `status ==`, and `status !=` coloring uses only the LSP-generated `syntax_catalog.workflow_status_literals` catalog.
- Batch 594: Routed generated `syntax_catalog.units` labels into VS Code local quick fixes so missing-unit repairs only suggest compiler-owned units when editor metadata is available.
- Batch 595: Removed the native IDE hardcoded unit lexical fallback list so unit coloring uses generated `syntax_catalog.units` as the source of truth.
- Batch 596: Removed the native IDE hardcoded operator-word fallback list so operator-word coloring uses generated `syntax_catalog.operator_words`.
- Batch 597: Made native `collect results <CaseOutput>` require rendered CaseOutput evidence before reporting rows as collected; planned output paths now remain missing.
- Batch 598: Removed the native IDE hardcoded constant fallback list so constant coloring uses generated `syntax_catalog.constants`.
- Batch 599: Removed the native IDE hardcoded keyword fallback list so keyword coloring uses generated `syntax_catalog.keywords`, keyword groups, and workflow builtin catalogs.
- Batch 600: Archived compact summaries for batches 529-570 from the current usability backlog so the active file stays task-oriented.
- Batch 601: Promoted `unit x` and `unit y` into the generated workflow-option catalog and routed that catalog into VS Code/LSP alias quick fixes so plot option repairs cannot drift from public metadata.
- Batch 602: Routed VS Code and LSP option-value quick fixes through the generated workflow-option catalog so stale hardcoded option names are filtered before repair actions are shown.
- Batch 603: Clarified the workflow 01/02/03 native-only contract in public workflow docs, including the `workflows-test` guard against Python/notebook markers, `run command`, process-run artifacts, and process counts.
- Batch 604: Extended the VS Code language word pattern to select the compiler-owned `latin-hypercube` workflow builtin as a whole word while preserving dotted EngLang symbol selection.
- Batch 605: Added a generated TextMate `status = <workflow-status>` pattern and expanded grammar fixtures plus LSP semantic-token snapshots so the full workflow status catalog colors consistently in `status =` and `status ==/!=` contexts.
- Batch 606: Moved the long solver implementation ledgers from `docs/current` into `docs/internal/solver` and updated current-track links so public current docs stay focused on status and reader-facing scope.
- Batch 607: Moved the standalone post-1.0 implementation issue backlog from `docs/current` to `docs/internal` and linked it from the internal documentation index.
- Batch 608: Added a VS Code grammar smoke guard that keeps generated `status = <workflow-status>` option highlighting ahead of generic with-block fallbacks and preserves its property/operator/literal captures.
- Batch 609: Made the VS Code metadata loader consume `completion_items` as the required runtime completion catalog and validate `completion_seed` only as an exact legacy compatibility alias, with package/readme guards to reduce generated API naming confusion.
- Batch 610: Deprecated the Rust `editor_completion_seed()` helper in favor of `editor_completion_items()`, kept an alias regression test, and clarified the static editor metadata reference so `completion_seed` reads as compatibility-only.
- Batch 611: Tightened workflow 01/02/03 native-only guards for `python2`/`python3`, `.ipynb`, and `jupyterlab` markers in CLI smoke and dev workflow checks, with a unit test for notebook/process marker detection.
- Batch 612: Expanded bundled VS Code theme TextMate first-paint colors for EngLang leaf scopes such as imports, deprecated keywords, operators, punctuation, interpolation markers, namespace/type declarations, and role variables, with a grammar smoke guard that keeps both bundled themes covering every non-meta expected scope.
- Batch 613: Reworded public release-note repository-only fixture bullets so implementation-track solver/model fixtures are not described as seeds, and extended docs-check wording guards to keep those stale seed phrases out of public workflow/release docs.
- Batch 614: Extended the VS Code language word pattern so slash/exponent engineering units such as `kg/s`, `J/kg/K`, `W/m^2`, and `people/m2` are selected as whole tokens alongside dotted EngLang symbols.
- Batch 615: Reworded generated sampling completion details from seeded-table language to deterministic sampling behavior and added a VS Code package guard so those seed-only phrases cannot return in public editor metadata.
- Batch 616: Moved TextMate-only unit aliases into generated `syntax_catalog.legacy_unit_aliases` and routed both VS Code grammar and native IDE lexical fallback through that catalog so `%`, byte-size, and compatibility unit colors do not drift.
- Batch 617: Clarified the VS Code README editor-metadata contract so `syntax_catalog.legacy_unit_aliases` is documented as highlight-only compatibility metadata, with a package guard to keep that wording from drifting.
- Batch 618: Moved legacy workflow builtin and option highlight aliases into generated `syntax_catalog.legacy_workflow_builtin_aliases` and `syntax_catalog.legacy_workflow_option_aliases`, then routed VS Code grammar and native IDE lexical fallback through those catalogs without re-adding the aliases to completions.
- Batch 619: Added `api_response.response_source` as the preferred HttpResponse field for live/cached/offline response origin, kept `status` as a compatibility alias, and updated workflow 01 plus editor metadata so HTTP status code/class are no longer mixed with response-origin wording.
- Batch 620: Added a compiler/LSP warning and rename action for `response.status` so users are guided toward `response.response_source` while `status_code` and `status_class` stay reserved for HTTP status semantics.
- Batch 621: Removed `response.status` from generated HTTP response member completion catalogs and package guards while preserving it as a typed compatibility alias with warning/code-action guidance toward `response.response_source`.
- Batch 622: Broadened VS Code `keyword.solver` semantic fallback scopes so solver command words, clause words such as `over`, and solver method literals such as `fixed_step` keep consistent keyword/operator/constant coloring across themes.
- Batch 623: Broadened VS Code `keyword.db` and `keyword.cache` semantic fallback scopes so DB/cache command words, clause words, and status literals keep consistent keyword/operator/constant coloring across themes.
- Batch 624: Added explicit package-contract guards for `keyword.defaultLibrary` semantic fallback scopes so compiler-owned builtin command words keep workflow/operator/validation/report/solver/constant coloring if the VS Code package map drifts.
- Batch 625: Added copy-ready text/range/selector fields to the VS Code cursor highlight inspection payload so users can report or compare the exact semantic token under the caret without manually reconstructing source ranges.
- Batch 626: Added role-aware semantic modifiers and VS Code fallback scopes for `state`, `input`, and `output` declaration keywords so semantic highlighting preserves the same modifier-style coloring as TextMate first paint.
- Batch 627: Hid the compatibility-only `case_inputs.planned_count` alias from generated editor case-output field suggestions while keeping `expected_count` and rendered/blocked/manifest fields visible.
- Batch 628: Hid compatibility-only model option aliases `x`, `y`, `test_fraction`, and `layers` from generated editor workflow-option suggestions while keeping canonical `features`, `target`, `test`, and `hidden` visible and preserving the aliases as highlight-only compatibility scopes.
- Batch 629: Aligned compiler, LSP, and VS Code local quick-fix comment stripping for `#` and `//` comments so legacy helper mentions inside comments or strings no longer produce row-selection warnings or migration actions.
- Batch 630: Shortened generated module completion details by using completion-only status labels such as `Native:` and removing planned-scope tails from native module purpose text, while keeping full registry status labels in docs/review payloads.
- Batch 631: Added a VS Code package-contract guard that keeps generated native module completions on the short `Native:` detail wording and prevents full status labels or planned-scope tails from returning.
- Batch 632: Routed native IDE module status helpers through compiler-owned `status_label`/`status_detail` fields and shortened VS Code/native fallback-only `native_preview` labels to `Native` so UI fallback wording does not drift from completion wording.
- Batch 633: Removed compatibility-only model option aliases from VS Code and LSP model quick-fix candidate tables so repairs keep using canonical `test` and `hidden` option names even if legacy aliases remain highlight-only metadata.
- Batch 634: Added the missing VS Code local rename action for `response.status` diagnostics so fallback quick fixes now match LSP guidance and rewrite the compatibility alias to `response.response_source`.
- Batch 635: Fixed VS Code TextMate `with { ... }` fallback ordering so option-block constants/operators keep their expected colors before generic local identifiers, including nested option maps.
- Batch 636: Extended `workflows-test` so workflow 01/02/03 runtime artifacts fail if Python/notebook markers or `run command` wording reappear after native execution, not just in source/docs and process counts.
- Batch 637: Reworded VS Code and native IDE network boundary tables to show `response_source` as response source instead of generic status, while preserving compatibility status fields in artifacts.
- Batch 638: Added operator-token fallback includes to VS Code workflow phrase scopes for print/log, standard text writes, run command, summarize, and HTTP request lines so operators color consistently across native workflow statements.
- Batch 639: Reworded current/internal docs that still described implemented tracks as implementation seeds, and added a docs-check guard so those stale implementation-seed phrases do not return outside archives.
- Batch 640: Renamed the compiler internal net request/download response-origin field from `status` to `response_source` while keeping emitted artifact `status` as a compatibility alias.
- Batch 641: Kept the VS Code last-run artifact picker in registry workflow order instead of resorting available artifacts alphabetically, so report, review, result, and run-graph artifacts stay in predictable positions.
- Batch 642: Reordered native IDE side tabs around the review workflow and added a dedicated Units tab that surfaces review unit records and unit conversions before Schema.
- Batch 643: Suppressed empty display-unit labels in LSP and VS Code hover markdown so string/API fields no longer render as blank unit metadata.
- Batch 644: Added native SQLite connection summary bindings such as `db.tables_written`, `db.table_count`, `db.row_count`, and `db.status`, then replaced workflow 02's hardcoded DB table summary with actual DB write/readback metadata.
- Batch 645: Propagated semantic token modifiers from typed workflow receivers onto their public member fields, so DB/sample/case/HTTP fields color consistently instead of falling back to generic property coloring.
- Batch 646: Added `db.summary` as the preferred native SQLite connection summary binding, keeping detailed table/count/row/status fields as drill-down APIs.
- Batch 647: Cleaned the public native surrogate workflow guide so it names `db.summary` alongside DB manifests instead of documenting only the lower-level DB write artifacts.
- Batch 648: Added TextMate first-paint coloring for compiler-catalog public workflow member fields, using generated HTTP/sample/DB/case field metadata instead of another hardcoded member list.
- Batch 649: Extended TextMate public workflow member coloring through dotted receivers such as `study.designs.row_preview` and `args.designs.row_preview`, so member fields do not fall back to generic property coloring when the table/model source is nested.
- Batch 650: Labeled VS Code Problems diagnostics by source as `eng/file` or `eng/live`, making saved-file and live-buffer linter results distinguishable without opening the EngLang output panel.
- Batch 651: Applied the same `eng/file` and `eng/live` Problems source labels to fallback diagnostics emitted when editor JSON is unavailable.
- Batch 652: Added VS Code package-contract guards so file/live Problems source labels and fallback diagnostic source labels cannot silently drift out of `diagnosticsProvider.js`.
- Batch 653: Extended VS Code local member completions through dotted receivers, including generated field-map lookup by the terminal receiver segment, so nested sample/schema/workflow member APIs complete consistently with TextMate coloring.
- Batch 654: Extended LSP/native IDE member completion parsing through dotted receivers and terminal binding fallback, with sample-table coverage for nested receiver paths.
- Batch 655: Tightened LSP semantic-token coverage so nested sample-table member paths prove the specific dotted-receiver line receives workflow-step property highlighting.
- Batch 656: Added exact LSP hover metadata for compiler-catalog public workflow member accesses, including nested paths such as `study.samples.row_preview`, so hover does not fall back to unrelated same-label bindings.
- Batch 657: Aligned VS Code fallback and LSP option-value quick fixes to strip full EngLang line comments before computing replacement ranges, preserving trailing `#` and `//` notes while still allowing comment markers inside strings.
- Batch 658: Made `vscode-install` run the VS Code CLI with an ignored temporary user-data directory while explicitly targeting the normal user extension directory, reducing local install failures from VS Code AppData log permissions and keeping reinstall guidance accurate.
- Batch 659: Aligned raw `read json`/`read toml`/`read text` highlighting so TextMate first paint and LSP semantic tokens mark the phrase keywords as external boundaries while preserving workflow-step role metadata.
- Batch 660: Added LSP external-boundary semantic tokens for `promote csv/json/toml` source operands, including file helpers and dotted raw-source bindings, so typed promotions show where external workflow data enters the schema layer.
- Batch 661: Reworked TextMate `promote json records` highlighting to use phrase patterns with member-aware source-path fallbacks, and guarded all `promote csv/json/toml` phrase scopes so dotted sources stay colorful before LSP semantic tokens arrive.
- Batch 662: Improved `vscode-install` preflight guidance so an open VS Code window still reports the existing built VSIX path when available, making local linting/highlighting reinstall recovery less ambiguous.
- Batch 663: Reworked TimeSeries quality TextMate phrase scopes for `check coverage`, `fill missing`, `align`, and `resample` to use member-aware source-path fallbacks so dotted series operands stay colorful before semantic tokens arrive.
- Batch 664: Added member-aware TextMate fallbacks for command-style `integrate <series> over <axis>` and `mean/max/min <series> over <axis>` phrases while keeping call-style integrate/stat patterns separate.
- Batch 665: Reworked TextMate `plot distribution(...)` and `plot <series> over <axis>` phrase scopes to use member-aware report operand fallbacks, with grammar guards so dotted report paths stay colorful before LSP semantic tokens arrive.
- Batch 666: Extended the TextMate `plot` command fallback for multi-series and named plot functions with member-aware report operand fallbacks, guarded so dotted report paths do not collapse into broad property scopes.
- Batch 667: Reworked TextMate `summarize <series> by ...` and `show <value>` report phrase scopes to use member-aware fallbacks, so dotted report operands split into receiver/member scopes before semantic tokens arrive.
- Batch 668: Added member-aware TextMate fallbacks to I/O and external-boundary workflow phrases including `read`, `write`, `export`, `download`, `http`, `render template`, and file operations so dotted source/target operands stay split before semantic highlighting.
- Batch 669: Reworked DB/table TextMate phrase scopes for `open sqlite`, `read sqlite <db>.table(...)`, `write <table> to <db>.table(...)`, and `select <table> columns ...` so nested receivers use member-aware first-paint highlighting.
- Batch 670: Added member-aware TextMate fallbacks to model call phrase scopes including `train_test_split(...)`, `regression_table(...)`, `evaluate(...)`, and `model_card(...)`, keeping nested model/table operands split before semantic tokens arrive.
- Batch 671: Added member-aware TextMate fallbacks to uncertainty distribution calls such as `measured(...)`, `interval(...)`, `propagate(...)`, and `probability(...)`, completing the broad workflow fallback gap scan.
- Batch 672: Reworked table and case operation TextMate phrase scopes such as `filter`, `derive`, `sort`, `join`, `require_one`, `materialize cases`, and `collect results` so dotted operands use member-aware first-paint highlighting.
- Batch 673: Reworked `predict`, `train regression`, and `apply` TextMate phrase scopes so dotted model/table/step/case operands use member-aware first-paint highlighting while local workflow-step coloring is preserved.
- Batch 674: Reworked `integrate(...)`, statistical axis calls, and summary export field TextMate scopes so dotted series, axis, and summary operands use member-aware first-paint highlighting.
- Batch 675: Added a TextMate grammar regression guard requiring workflow property fallback scopes to include `#members`, with only fixed `status` key/literal scopes allowed as exceptions.
- Batch 676: Aligned VS Code local args/schema field completions with quick-fix parsing so `#` and `//` inside strings are not mistaken for comments.
- Batch 677: Added executable model and prediction public member fields such as `model.rmse` and `predictions.output_column` across compiler typing, runtime interpolation, LSP hover/completion/semantic tokens, generated VS Code metadata, and local completion fallback.
- Batch 678: Documented compiler-owned model and prediction public member catalogs in LSP/VS Code references and added a package guard so executable public member fields are not described as seed-only editor suggestions.
- Batch 679: Made TextMate `print` and `log` workflow phrase scopes member-aware so public fields such as `model.rmse` and `predictions.output_column` stay colorful in runtime message statements before semantic tokens arrive.
- Batch 680: Made TextMate `run command` phrase scopes member-aware so external-boundary command operands such as `args.simulator` split into parameter/member tokens before semantic highlighting arrives.
- Batch 681: Added a TextMate grammar guard requiring begin/end workflow phrase scopes to include `#members`, preventing print/log/run-style operand highlighting gaps from returning.
- Batch 682: Improved VS Code unavailable-diagnostics UX so Problems entries include a short `Tool failure:` reason when the selected checker exits without editor JSON, while detailed stderr/stdout stays in the EngLang output channel.
- Batch 683: Added a VS Code command registration guard so every package-exposed command has an `extension.js` handler and the only registered-only command is the legacy `englang.switchProblemsSource` compatibility alias.
- Batch 684: Added the Problems source label (`eng/file` or `eng/live`) to the VS Code tooling status payload so diagnostics mode and Problems-column source wording stay aligned.
- Batch 685: Standardized VS Code tooling status wording on `live editor checks` instead of `live editor requests`, keeping live Problems, hover, completion, and highlight wording aligned.
- Batch 686: Implemented `resample <series> by <duration>` as a native TimeSeries resampling hook, with runtime artifact coverage and VS Code TextMate first-paint highlighting aligned to the new step-only form.
- Batch 687: Aligned LSP semantic highlighting for `resample <series> by <duration>` so the `by` clause keeps workflowStep/timeseries/validation role coloring after semantic overlay, while duration units are not treated as workflow identifiers.
- Batch 688: Tightened LSP semantic highlighting for supported report `summarize <series> by [...]` statements so the source series keeps report/timeseries role coloring and statistics such as `duration_above(5 kW)` color only the statistic function, not the unit argument.
- Batch 689: Stopped VS Code TextMate report phrase scopes from highlighting unsupported bound report commands such as `arg_summary = summarize ...`, added compiler diagnostic `E-REPORT-BINDING-001`, and guarded grammar tests against those seed-only RHS forms.
- Batch 690: Replaced the report language reference placeholder example (`show summary`, `plot heat over Time`) with concrete supported `Q_coil` bindings and added a docs-check guard so abstract report examples do not return.
- Batch 691: Reworded the VS Code editor-metadata README so compiler-owned public member catalogs promise executable API fields, not `seed-only suggestions`, and added a package guard against that wording returning.
- Batch 692: Added `E-VALIDATE-BINDING-001` so `bad = validate ...` no longer falls through to unknown-function or ambiguous-quantity diagnostics when validation is used as a bound value.
- Batch 693: Anchored VS Code TextMate validation phrase scopes so `bad_validate = validate ...` no longer receives first-paint validation highlighting before the compiler reports `E-VALIDATE-BINDING-001`.
- Batch 694: Extended `E-VALIDATE-BINDING-001` to the full validation statement family so bound `assert` and `golden` forms no longer pass or degrade into unrelated warnings.
- Batch 695: Added `E-SIDE-EFFECT-BINDING-001` for statement-only side effects used as bound values and anchored matching VS Code TextMate scopes to top-level side-effect statements.
- Batch 696: Extended bound statement diagnostics and TextMate anchoring to `print`, `log`, and `report { ... }` so output/report blocks cannot masquerade as bound values.
- Batch 697: Added `E-BLOCK-BINDING-001` for declaration/block headers used as bound values and anchored declaration plus validation-block TextMate scopes to statement starts.
- Batch 698: Added `E-STATEMENT-BINDING-001` for `return`, `use`/`import`, and `connect` used as bound values, plus a TextMate guard for bound `return` statements.
- Batch 699: Extended `E-BLOCK-BINDING-001` and TextMate anchoring to block-member declarations such as `state`, `input`, `equation`, `port`, and `conservation` when they are incorrectly used as bound values.
- Batch 700: Anchored the dedicated TextMate `args { ... }` block scope to statement starts so bound `bad_args = args {` no longer receives args-block first-paint highlighting.
- Batch 701: Extended bound header diagnostics to metadata/member keywords such as `index`, `package`, and `version`, and narrowed TextMate `index` highlighting to schema-field positions.
- Batch 702: Added `E-OPTION-BINDING-001` for workflow option assignments such as `unit y = kW` used as bound values, and narrowed root TextMate unit-option highlighting to line-start option positions.
- Batch 703: Tightened native workflow guards so workflow 01/02/03 and their artifacts reject additional Python toolchain markers such as `.pyw`, `poetry`, `pyenv`, `tox`, `nox`, `mypy`, and `ruff`.
- Batch 704: Reworded the Plotting reference so runtime workflow PlotSpec points are described as materialized TimeSeries data, with sample renderer points limited to report-only smoke tests.
- Batch 705: Added VS Code semantic fallback coverage and a package-contract guard for the schema `index` modifier scope so TextMate and semantic-highlight inspection stay aligned.
- Batch 706: Aligned bundled VS Code semantic theme selectors with package fallback mappings by adding readonly/deprecated property and variable selectors plus a package guard against theme-only selectors.
- Batch 707: Clarified VS Code highlight-inspection status text so fallback-scope gaps and direct-selector mapping gaps are both named in the first summary line.
- Batch 708: Added VS Code local quick fixes for statement-only binding diagnostics so bound report, validation, side-effect, block/header, statement, and workflow-option forms can remove the invalid `name =` prefix directly from Problems.
- Batch 709: Added matching eng-lsp code actions and stdio coverage for statement-only binding diagnostics so native/LSP clients can remove invalid binding prefixes without relying on VS Code local fallbacks.
- Batch 710: Added a VS Code package contract guard comparing compiler lexer keywords against generated editor metadata so future keyword additions cannot lose TextMate/IDE catalog coverage silently.
- Batch 711: Renamed workflow 01 public HTTP replay arg from `offline_response_file` to `pinned_response_file` and guarded the native workflow smoke so API examples read as pinned native network/cache boundaries instead of fixture plumbing.
- Batch 712: Archived compact summaries for batches 571-650 from the current usability backlog so the active docs stay focused on recent IDE/workflow work and open cleanup candidates.
- Batch 713: Reworded the VS Code editor metadata public-member API docs and package guard so compiler-owned member catalogs are described as runtime-backed public fields, not editor-only placeholders.
- Batch 714: Aligned VS Code diagnostics output-panel source wording with the Problems source labels, so saved-file and live-buffer checks report `eng/file` and `eng/live` consistently.
- Batch 715: Added the `eng/file` and `eng/live` Problems source labels to VS Code diagnostics mode change messages and Tooling Status summaries so users see the active linter source without opening raw JSON fields.
- Batch 716: Split VS Code first-paint TextMate scopes for system/interface member keywords so `state`, `input`, `output`, `parameter`, `operator`, `port`, `across`, and `through` receive role-specific colors before semantic tokens arrive.
- Batch 717: Added VS Code string escape first-paint coverage so `\\n`, `\\"`, and `\\\\` escape sequences receive `constant.character.escape.englang` theme colors and grammar smoke protection.
- Batch 718: Added VS Code grammar smoke and theme coverage for `punctuation.separator.parameter.englang` so function/method parameter-list separators stay colored on first paint.
- Batch 719: Added a VS Code grammar-smoke guard requiring every non-meta TextMate leaf scope to appear in expected-token coverage, preventing future untested first-paint scopes.
- Batch 720: Removed the duplicated `completion_seed` alias from the editor metadata API, bumped the metadata format to v2, and kept VS Code/package guards on the single `completion_items` catalog.
- Batch 721: Aligned native IDE local member completions with generated DB/model/prediction public field catalogs and dotted-receiver fallback lookup.
- Batch 722: Added Native IDE source-column jumps for source-span buttons and extended docs-check guards for generated public field member completions.
- Batch 723: Preserved checked source lines in `CheckReport` and emitted first-token source-span columns for component graph IDE navigation.
- Batch 724: Made the VS Code review panel source-line buttons column-aware, matching Native IDE `L:C` navigation for `source_span.column` metadata.
- Batch 725: Added `source_span.column` metadata to normalized review-document fallback and risk rows so IDE review panels can jump to precise source columns.
- Batch 726: Archived compact summaries for batches 651-700 from the current usability backlog so the active file stays focused on recent IDE/workflow work.
- Batch 727: Made Native IDE source-column jumps interpret compiler/LSP columns as UTF-8 byte offsets, preserving precise `L:C` selection on non-ASCII source lines.
- Batch 728: Aligned VS Code review-panel source-column conversion with Native IDE byte-offset semantics for consistent non-ASCII source navigation.
- Batch 729: Made VS Code Problems diagnostics consume review `source_span`/source-column metadata and convert UTF-8 byte columns into precise editor ranges.
- Batch 730: Added top-level compiler review diagnostic `source_span` metadata so saved-file VS Code Problems can use precise source columns, not only line ranges.
- Batch 731: Added normalized review-document `source_span` metadata for Symbols and Units rows so IDE review tables can jump to precise source columns.
- Batch 732: Added normalized review-document `source_span` metadata for derived-value and binding-calculation rows, extending precise IDE review-table source jumps.
- Batch 733: Added normalized review-document `source_span` metadata for Inputs rows, including args, schemas, and environment dependency inputs.
- Batch 734: Added normalized review-document `source_span` metadata for Schemas rows so the VS Code review table opens schema declarations at precise columns.
- Batch 735: Added normalized review-document `source_span` metadata for Time Axes rows so review panels jump to TimeSeries declarations precisely.
- Batch 736: Added normalized review-document `source_span` metadata for Caches rows so review panels jump to cached boundary declarations precisely.
- Batch 737: Added normalized review-document `source_span` metadata for External Boundaries rows so boundary review actions open exact declarations.
- Batch 738: Added normalized review-document `source_span` metadata for Side Effects rows across exports, writes, file operations, and network downloads.
- Batch 739: Added normalized review-document `source_span` metadata for Table Transform rows so review-table clicks open transform declarations precisely.
- Batch 740: Added normalized review-document `source_span` metadata for TimeSeries calculation and Report Outputs rows covering summaries, integrations, and plot candidates.
- Batch 741: Added normalized review-document `source_span` metadata for Validation rows covering top-level validate commands and class validations.
- Batch 742: Added normalized review-document `source_span` metadata for remaining Calculation rows: uncertainty, modeling, and system equations.
- Batch 743: Tightened LSP semantic highlighting for process and network with-block options so process policy keys carry side-effect/external modifiers and network cache keys carry cache/external modifiers.
- Batch 744: Clarified workflow 01 docs so `args.pinned_response_file` is the public pinned-response API while `offline_response` remains the language-level HTTP replay option, with a guard against regressing to fixture-style wording.
- Batch 745: Made LSP semantic highlighting propagate network/process owner context onto `cache = true` option values, not only the cache option keys.
- Batch 746: Added LSP and VS Code local quick fixes for `E-NET-BODY-POLICY` so unsupported secret request bodies can be replaced with an explicit string-literal body from either editor backend.
- Batch 747: Added LSP and VS Code local quick fixes for `E-SOLVE-SOLVER-UNSUPPORTED`, using `solver = fixed_point` so solve-block solver diagnostics are actionable like simulation solver diagnostics.
- Batch 748: Added `dev.bat vscode-status` so local VS Code extension install/package readiness can be checked without triggering a reinstall or failing on open VS Code windows.
- Batch 749: Expanded `dev.bat vscode-status` with built-VSIX version, size, update time, and installed extension package version summaries.
- Batch 750: Added LSP and VS Code local quick fixes for `E-WRITE-STANDARD-TEXT-OUTPUT`, inserting the native `output = join(args.output, "standard_weather_file.txt")` option when `write standard_text` lacks an output path.
- Batch 751: Added LSP and VS Code local quick fixes for `E-WRITE-STANDARD-TEXT-001`, changing scalar `write standard_text` statements to `write text` when the writer target is not a typed table.
- Batch 752: Added LSP and VS Code local quick fixes for `E-WRITE-002`, replacing unsupported `write <format>` tokens with `text`, `json`, or `standard_text` without touching export-to-CSV syntax.
- Batch 753: Restored the Celsius `degree-C` alias text in compiler tests and public syntax docs, and added a docs-check guard against recurring Celsius mojibake.
- Batch 754: Extended VS Code TextMate unit highlighting from ASCII-only labels to all compiler-owned unit labels, including degree-C aliases, with fixture/golden coverage.
- Batch 755: Added VS Code TextMate first-paint unit highlighting inside function parameter and return type annotations such as `Conductance [W/K]` and `HeatRate [W]`.
- Batch 756: Tightened `dev.bat workflows-test` so workflow 02 native LHS sample tables must expose generated row hash previews and row value previews with per-parameter numeric payloads.
- Batch 757: Added LSP and VS Code local quick fixes for `E-ML-SOURCE-001/002`, inserting native ML source-chain skeletons or split adapters when model workflows reference missing or wrong-type sources.
- Batch 758: Added LSP and VS Code local quick fixes for `E-SAMPLING-RANGE-UNIT` when one `uniform(lower, upper)` endpoint is missing the other endpoint's unit.
- Batch 759: Added stdio, VS Code contract, and module-registry coverage for `W-NET-RESPONSE-STATUS-ALIAS` so `response.status` consistently quick-fixes to `response.response_source`.
- Batch 760: Exposed `E-LOG-LEVEL-001` through the `eng.log` module registry, current workflow-module table, and CLI diagnostics reference instead of hiding it as `none_current`.
- Batch 761: Added `E-PROCESS-BINDING-002` to the `eng.process` module registry and generated workflow-module table so process binding collision diagnostics are visible in docs and IDE module metadata.
- Batch 762: Added `E-GOLDEN-001` LSP/VS Code quick fixes and exposed the full `eng.test` assertion/golden diagnostic set in registry and public diagnostics docs.
- Batch 763: Removed placeholder/status words from module-registry diagnostic lists and added registry/docs-check guards so diagnostics must be real `E-`/`W-` codes.
- Batch 764: Added CLI reference coverage for every module-registry diagnostic and a docs-check guard so future registry diagnostics cannot lack public CLI wording.
- Batch 765: Exposed the real file-operation syntax diagnostics `E-FS-001/002/003` through the `eng.fs` module registry, workflow-module table, and public CLI/syntax diagnostics docs.
- Batch 766: Exposed write/export diagnostics through `eng.io` module metadata and filled the missing public syntax/CLI wording for those codes.
- Batch 767: Exposed the legacy `select_first_row` compatibility warning through `eng.table` module metadata and public syntax diagnostics docs.
- Batch 768: Added LSP and VS Code local quick fixes for simple `E-CMD-UNKNOWN-VERB` diagnostics, converting clause-bearing command-style calls such as `median Q_plot over Time` into `median(Q_plot, over=Time)`.
- Batch 769: Added `solver_plan.jacobian_sparsity` as the preferred solver-plan artifact field while keeping `jacobian_seed` as a compatibility alias, and reworded component residual source reasons away from seed-only terminology.
- Batch 770: Extended the preferred `jacobian_sparsity` solver-plan name into compiler/report Rust structs while retaining `jacobian_seed` as a compatibility field.
- Batch 771: Expanded VS Code TextMate grammar smoke coverage so generated keyword, operator, and constant catalogs must have exact scoped token expectations, reducing first-paint highlighting gaps.
- Batch 772: Aligned LSP semantic highlighting with the generated VS Code syntax catalog, added `index` as a schema modifier completion, and guarded keyword/operator/constant catalog labels against semantic-token gaps.
- Batch 773: Promoted `solver_plan.jacobian_sparsity` to the required artifact-schema field, kept `jacobian_seed` as an optional compatibility alias, and taught artifact golden checks to validate both names separately.
- Batch 774: Replaced Workflow 01's token-only native API/cache smoke with structured JSON assertions for HTTP query metadata, response hashes, cache records, output-manifest network entries, and run-log events.
- Batch 775: Added direct VS Code `method.cache` selector coverage and tightened cache semantic fallback/theme guards so cache helpers, keys, option values, and records stay consistently colored.
- Batch 776: Archived current backlog batches 701-745 into the historical log so active docs stay focused on recent workflow/API/IDE cleanup.
- Batch 777: Clarified network replay wording so workflow args use pinned response files, language syntax uses `offline_response`, and legacy `fixture` is described only as a migration alias.
- Batch 778: Split Native IDE semantic highlight colors for axis vs TimeSeries, validation vs report, and side-effect vs external roles, with a guard against regrouping those role colors.
- Batch 779: Expanded Native IDE lexical completion fallback coloring for property, method, variable, constant/value, operator, and module completion kinds so options and public fields stay colored before semantic tokens arrive.
- Batch 780: Added a Native IDE per-token Copy Selector action in the Highlight panel so users can report or compare exact semantic selector mappings without copying the full highlight table.
- Batch 781: Added `dev.bat vscode-status` install freshness reporting so local VS Code users can see whether the built VSIX is newer than the installed EngLang extension before closing editor windows.
- Batch 782: Added `dev.bat vscode-status` package freshness reporting so source or release-binary changes that require rebuilding the local VSIX are visible separately from install freshness.
- Batch 783: Made `EngLang: Switch Diagnostics Mode...` refresh the active EngLang editor immediately after changing file/live Problems mode so live linting starts without waiting for another edit.
- Batch 784: Made `dev.bat workflows-test` print an explicit native workflow Python/process guard summary so users can see workflow 01/02/03 source and public docs were scanned before smoke execution.
- Batch 785: Cleared stale `eng/live` Problems and semantic/risk decorations when switching an unsaved active editor back to file diagnostics mode, so VS Code linter state matches the selected mode.
- Batch 786: Cleared cached live review data when switching dirty editors back to file diagnostics mode so stale risk or semantic decorations cannot reappear from `reviewCache`.
- Batch 787: Routed direct VS Code diagnostics setting changes through the same active-editor refresh/clear path as `EngLang: Switch Diagnostics Mode...`, keeping Problems aligned with `diagnosticsMode`, `lintOnSave`, and `lintOnChange`.
- Batch 788: Split VS Code EngLang theme colors inside model, DB, and cache semantic role families so keywords, helpers, bindings, and public members remain visually distinct after semantic tokens arrive.
- Batch 789: Reworded public uncertainty docs away from seed-centered Monte Carlo workflow phrasing while preserving explicit seed option policy, and added docs-check guards against that wording returning.
- Batch 790: Linked native IDE caret highlight actions to related inspector tabs, so checked schema, TimeSeries, validation, side-effect, external, model, DB, unit, and variable tokens can jump from the editor meta bar into the matching review panel.
- Batch 791: Reworded VS Code hover kind display from raw payload ids such as `model_field` and `db_connection_field` into user-facing role labels while keeping payload matching unchanged.
- Batch 792: Aligned Native IDE hover titles and Highlight-panel Hover rows with VS Code by showing user-facing role labels instead of raw hover kind ids.
- Batch 793: Reworded hover status display in VS Code and Native IDE from raw ids such as `domain_compatible` into user-facing labels while keeping snapshot payloads unchanged.
- Batch 794: Reworded LSP hover Markdown kind/status lines to user-facing labels while keeping raw `kind` and `status` JSON fields stable for editor clients.
- Batch 795: Gave the `empty` workflow status literal the same `workflowStep` semantic modifier as the other generated status literals, so VS Code TextMate first paint and LSP semantic coloring do not disagree.
- Batch 796: Colored `distribution(kind=normal|uniform)` literals as `uncertain` semantic tokens while preserving `sample uniform` as a workflow-step keyword.
- Batch 797: Aligned LSP semantic colors for `print`, `log`, and log-level literals with the VS Code TextMate side-effect scopes instead of repainting them as report tokens.
- Batch 798: Treated dotted `args.*` paths as parameter/property semantic tokens and stopped keyword overlays on their segments, aligning LSP coloring with VS Code TextMate first paint.
- Batch 799: Stopped LSP keyword overlays on declaration, assignment, and named-argument labels such as `input:`, `model =`, `mode =`, and `test=...` while leaving comparison constants highlighted.
- Batch 800: Anchored `check coverage` command semantic keywords to the command phrase so a same-line `coverage = ...` binding stays colored as a variable.
- Batch 801: Removed duplicate `function.defaultLibrary` semantic tokens from command-style verbs, keeping call-style helpers as functions and command phrases as keywords.
- Batch 802: Stopped keyword overlays on call-style helper functions such as `integrate(...)`, `mlp(...)`, and `plot histogram(...)` while preserving command-style keyword coloring.
- Batch 803: Reclassified `write text/json/standard_text` format selectors as side-effect keywords instead of helper functions, removing the last fixture-level function/keyword overlay.
- Batch 804: Stopped bare `model` value operands in `evaluate(model)`, `model_card(model)`, and `predict model using ...` from receiving lexical keyword overlays while preserving catalog keyword coverage.
- Batch 805: Removed variable overlays from `export summary to csv`'s `summary` keyword and `plot A and B`'s `and` connector, clearing the remaining fixture-level keyword/variable conflicts.
- Batch 806: Suppressed generic variable and review-risk overlays on structural declarations such as schema columns, system parameters, and component declarations, added VS Code fallback scopes and theme colors for parameter modifiers surfaced by fixture coverage, and reduced mixed-type semantic token overlaps from 27 to 9 while keeping keyword/function conflicts at zero.
- Batch 807: Cleared the remaining fixture-level mixed-type semantic token overlaps by treating dotted calls as methods, avoiding lexical type overlays on `as` schema operands, skipping variable overlays for string write literals, preserving nested member field metadata without repainting nested receivers, and ignoring unit symbols in derived-column source fields.
- Batch 808: Added VS Code highlighting pipeline and fallback scope-map coverage to `EngLang: Show Tooling Status` and the highlight-token inspector, so users can see TextMate first paint, compiler-backed semantic token routing, and missing selector coverage from one status view.
- Batch 809: Cleared cached VS Code review/highlight fallback state as soon as an EngLang buffer changes, preventing hover, completion, risk markers, or semantic symbol decorations from reusing an older snapshot after edits.
- Batch 810: Updated the workflow 01 native cache smoke contract to accept first-run `miss_materialized` cache records alongside cache hits and offline-response availability, restoring `dev.bat workflows-test` for the current native materialization behavior.
- Batch 811: Strengthened workflow 03 smoke coverage from token presence to structured JSON assertions for propagated sensor uncertainty calculations, explicit p95 metadata-only status, report computed statistic/integration values, generated output validation, and PlotSpec confidence-band point arrays.
- Batch 812: Added compiler-owned coverage result and generic table public-member editor catalogs, wired them through VS Code/native IDE completion and TextMate grammar fallback, and locked actual workflow examples such as `coverage.actual_count`, `weather.rows`, `db.tables_written`, and `sensor.rows` into grammar smoke.
- Batch 813: Strengthened CLI native workflow smoke so workflow 01/02/03 must parse both static and executed run graphs and reject process, run-command, Python, notebook, or legacy helper markers in node and edge metadata, in addition to zero-process process_results.json.
- Batch 814: Added explicit user-facing hover labels for compiler-owned coverage-result and generic table public-member fields in both VS Code and the native IDE, with dev gates preventing those new hover kinds from falling back to raw payload ids.
- Batch 815: Promoted observed semantic-token fallback coverage into VS Code packaging, so every selector emitted by real examples and grammar fixtures must have at least one fallback scope before a local VSIX is built.
- Batch 816: Archived current backlog batches 746-790 into the historical log, keeping active API/IDE/workflow cleanup docs focused on the latest implementation and open candidates.
- Batch 817: Replaced the component residual graph Jacobian status placeholder with sparsity_metadata and cleaned internal component/domain docs so current structured artifact fields are not described as placeholders or seed-only paths.
- Batch 818: Added LSP semantic-token guards for workflow 01/02/03 and the previous overlap fixture so editor highlighting cannot emit conflicting token types for the same source range.
- Batch 819: Fixed model target semantic-token placement so `train_test_split` source operands stay variables while named `target=` values are model properties, clearing conflicting token types across all 126 example sources.
- Batch 820: Routed native IDE Highlight/Caret action buttons for workflow-step, cache, case, and module/namespace semantic tokens to the matching Workflow, Network, Case, and Modules inspector panels.
- Batch 821: Added VS Code highlight inspector panel hints to semantic-token rows and cursor copy-ready payloads so users can connect confusing colors to the matching Schema, Time, Workflow, Network, Case, Model, Modules, Units, Review, or Variables context.
- Batch 822: Added native IDE Highlight table row actions that open the matching inspector panels for each semantic token, extending the token-to-context routing beyond caret and hover summaries.
- Batch 823: Added VS Code saved-file diagnostic token-range fallbacks for syntax migration and network alias diagnostics so CLI Problems underline the same `:=`, `==`, `struct Args`, `script`, and `fixture` tokens as live LSP diagnostics.
- Batch 824: Made VS Code local replacement quick fixes prefer the diagnostic range before falling back to the first same-line token, avoiding wrong edits when a line contains repeated `:=`, `==`, or migration tokens.
- Batch 825: Expanded VS Code saved-file diagnostic range parity for more live-LSP mapped warnings and errors, including sum calls, schema assignment markers, file mutation verbs, invalid URL literals, response field aliases, invalid log levels, and backtick payload fallback.
- Batch 826: Added a native IDE Highlight-panel overlap summary so confusing semantic-token range conflicts are visible with source actions, selectors, and filter chips instead of only being implicit in rendered colors.
- Batch 827: Exposed VS Code highlight range overlap counts and copy-ready overlap rows in the file and caret inspectors, matching the native IDE conflict visibility for confusing semantic-token colors.
- Batch 828: Documented VS Code highlight overlap rows in user-facing README wording and added a packaging gate so the inspector behavior stays discoverable.
- Batch 829: Strengthened LSP syntax-catalog highlight coverage so every generated keyword and constant label must be surfaced as a keyword semantic token, and made workflow builtins fall back to keyword coloring when they are editor keyword-group words rather than call-style helpers.
- Batch 830: Added VS Code highlight overlap status fields and status wording so file and caret inspectors call out overlapping ranges without requiring users to read the raw overlap arrays first.
- Batch 831: Added native IDE caret-line overlap status so the cursor summary and caret highlight table flag overlapping highlight ranges and jump directly to the Highlight panel.
- Batch 832: Added current-file highlight token and overlap probing to VS Code Tooling Status so the first diagnostic status view surfaces color-range conflicts without opening the raw highlight inspector first.
- Batch 833: Added precise native IDE Problems ranges from the shared LSP diagnostic range mapper, including range display, column-aware row jumps, filtering, and copy payloads.
- Batch 834: Made native IDE Problems row clicks select the exact diagnostic character range, falling back to column-aware line selection when range metadata is unavailable.
- Batch 835: Aligned VS Code saved-file Problems ranges with the LSP option-value mapper so retry, timeout, process, sampling, cache, model, simulation, and solver option diagnostics underline the offending value instead of a broad fallback token.
- Batch 836: Added current-file VS Code Problems probing to `EngLang: Show Tooling Status`, including diagnostic counts, source/severity counts, and range precision summaries so linter range behavior is inspectable from one status view.
- Batch 837: Added `EngLang: Inspect Problem at Cursor` so VS Code users can inspect the diagnostic source, code, severity, exact range, nearest same-line Problems, and copy-ready payload for the caret position.
- Batch 838: Added the Problems cursor inspector to the top-level `EngLang: Show Tooling Status` command summary so the status JSON exposes the linter inspection path alongside highlight inspectors.
- Batch 839: Added `.eng` editor context menu entries for the Problems-at-cursor and Highlight-token-at-cursor inspectors, with package contract coverage so linter/highlight inspection is discoverable outside the Command Palette.
- Batch 840: Reworded public user diagnostics and standalone bundle docs away from internal snapshot phrasing, using live editor analysis and source file copy wording instead.
- Batch 841: Reworded user-facing IDE/VS Code docs from executable/LSP and highlighting internals toward check/run tool, live editor tool, role-aware highlighting, and editor metadata wording.
- Batch 842: Archived current backlog batches 791-820 into the historical log, keeping the active API/IDE/workflow cleanup backlog focused on recent linter, highlighting, workflow, and docs work.
- Batch 843: Added a VS Code EngLang Problems status bar item that shows the active `.eng` file's diagnostics mode and current Problems counts, with a click-through to Tooling Status and package/doc coverage.
- Batch 844: Added `EngLang: Refresh Problems` as a VS Code command and `.eng` editor context-menu action so users can rerun the active-file linter without knowing that `Check Current File` refreshes Problems.
- Batch 845: Kept the VS Code EngLang Problems status bar scoped to the active editor when background `.eng` documents open, change, or save, so linter mode/counts do not jump to another file.
- Batch 846: Made manual VS Code Problems refresh respect the selected diagnostics mode for dirty buffers, so file mode no longer switches to live-buffer diagnostics behind the user's back.
- Batch 847: Added underlined source text and full source-line fields to VS Code Problems inspector rows and copy-ready payloads so linter reports identify the exact token/range without manual reconstruction.
- Batch 848: Added `EngLang: Copy Problem at Cursor` so VS Code users can copy the current or nearest same-line Problems payload directly from the editor context menu.
- Batch 849: Added `EngLang: Copy Highlight Token at Cursor` so VS Code users can copy current or nearest same-line role-aware highlight token details directly from the editor context menu.
- Batch 850: Listed the VS Code Problems and Highlight copy commands in Tooling Status so the summary view exposes the full inspect/copy loop for linter and coloring reports.
- Batch 851: Added `dev.bat workflow-native-status` so workflow 01/02/03 native-only source/docs guards and latest zero-process artifact evidence are visible without rerunning the full workflow smoke gate.
- Batch 852: Added native workflow source/docs and latest zero-process artifact evidence to VS Code Tooling Status so workflow 01/02/03 native-only status is visible from the editor.
- Batch 853: Added native IDE Workflow panel evidence for zero external processes, process-results status, run graph counts, graph hashes, and direct process-results artifact access.
- Batch 854: Added a native IDE Highlight coverage summary with domain counts, unmatched source-word visibility, and copy-ready summary output so inconsistent keyword/workflow/unit coloring is easier to diagnose from the IDE.
- Batch 855: Added VS Code highlight coverage summaries to Inspect Highlight Tokens and Tooling Status so keyword/workflow/option/unit/operator color gaps are visible from the editor JSON reports.
- Batch 856: Archived current backlog batches 821-840 into the historical log, keeping the active API/IDE/workflow cleanup backlog focused on the latest linter, highlighting, workflow, and docs work.

## Batches 857-1104: Detailed Current-Backlog Archive

Status: moved from the current usability backlog through Batch 1133 so current priorities and open work remain task-oriented. Git history remains authoritative for the commits behind these summaries.

- Batch 857: Reworded VS Code highlighting docs away from TextMate/semantic implementation phrasing toward first-pass syntax colors and role-aware colors, with a guard against the older wording returning.
- Batch 858: Split VS Code EngLang theme colors across unit, quantity, TimeSeries, workflow, validation, report, side-effect, external, solver, model, DB, and cache role families so role-aware highlighting is more colorful without collapsing each family into one color.
- Batch 859: Reworded VS Code and native IDE user-facing highlighting settings/docs from implementation-detail phrasing to checked-code and role-aware wording, with guards against the older wording returning.
- Batch 860: Color-coded native IDE Highlight panel chips for token categories, details, selectors, and coverage domains so the inspector mirrors the editor's role colors instead of showing mostly generic chips.
- Batch 861: Moved the native IDE Highlight tab into the primary review flow immediately after Review, with side-tab order guards and user-doc wording so color/range debugging is easier to find.
- Batch 862: Reworded VS Code Tooling Status and current docs away from implementation-detail highlighting internals toward checked-code role-aware color wording, with a package guard against the older phrasing returning.
- Batch 863: Added native IDE status-label mappings for behavior graph not-connected solver states so advanced solver panels avoid leaking raw `*_not_integrated` artifact keys.
- Batch 864: Added role-aware highlighting aliases to VS Code highlight inspector payloads and reworded remaining highlight warnings/status summaries away from semantic-highlighting implementation terms.
- Batch 865: Reworded VS Code README copy/inspect guidance from implementation-detail copy wording to copy-ready diagnostic/highlight details and advanced highlight data.
- Batch 866: Added native IDE Copy at cursor for Problems plus source-line diagnostic copy text so linter reports can be captured from the caret without reconstructing context manually.
- Batch 867: Archived current backlog batches 841-856 into the historical log so active API/IDE/workflow cleanup docs stay focused on the latest linter, highlighting, and native IDE usability work.
- Batch 868: Reworded workflow 01 API docs and printed output away from generic payload wording toward native HTTP response and API JSON contract language, with docs guards against the older phrases returning.
- Batch 869: Reworded the portable user guide away from raw artifact-file wording toward explicit JSON artifact files, with a user-docs guard against the older phrase returning.
- Batch 870: Reworded the native IDE highlight detail expander from raw JSON wording to Advanced highlight data, renamed the shared expander class/helper accordingly, and added IDE guards against the older raw label returning.
- Batch 871: Reworded LSP/VS Code read text/json/toml completion details from raw read wording to direct read wording, regenerated editor metadata, and added guards against the older completion details returning.
- Batch 872: Removed the remaining raw internal metadata wording from the native IDE how-to and guarded against that phrase returning in user-facing IDE docs.
- Batch 873: Split base VS Code EngLang theme colors for functions, methods, and properties so generic calls and member fields remain visually distinct before domain-specific role colors apply.
- Batch 874: Split VS Code first-paint theme colors for function declarations, calls, built-in helpers, member fields, and public members so code is more readable before role-aware semantic colors arrive.
- Batch 875: Added `standard_text` to shared editor workflow keyword metadata so VS Code and native IDE keyword catalogs expose the native standard-file writer consistently.
- Batch 876: Colored `write text`, `write json`, and `write standard_text` format selectors as side-effect first-paint tokens and added grammar guard coverage for those phrase captures.
- Batch 877: Made `workflow-native-status` explicitly report no Python/.py/notebook/run-command markers, no external processes, and no process/Python run-graph nodes for workflow 01/02/03 evidence.
- Batch 878: Expanded VS Code highlight coverage inspection to report Types, Quantities, and Public fields from shared editor metadata, so color gaps outside keyword/unit scopes are easier to see.
- Batch 879: Aligned native IDE Highlight coverage inspection with VS Code by adding Types, Quantities, and Public fields from the shared editor metadata catalog.
- Batch 880: Set the VS Code and native IDE Public fields highlight coverage filter to `property`, matching the semantic token selectors users actually filter in highlight tables.
- Batch 881: Promoted model workflow connectors (`from`, `on`, `using`) and model with-block options to workflow-aware highlighting in TextMate and LSP semantic tokens.
- Batch 882: Fixed CSV promotion member completion so schema columns remain reachable when generic table fields do not match the typed member prefix.
- Batch 883: Marked model workflow `with` blocks as workflow-aware semantic keyword ranges so the block keyword matches the model options it contains.
- Batch 884: Made VS Code and native IDE highlight coverage phrase-aware so split role-aware tokens still cover multi-word workflow options such as `unit x` and `unit y`.
- Batch 885: Added workflow-aware semantic modifiers to network, process, report, and solver with blocks so their options and helper values stay visible in workflow highlight filters.
- Batch 886: Made VS Code saved-file Problems fallback ranges parse print/write interpolation fields so format unit diagnostics underline the requested unit instead of the expression binding.
- Batch 887: Routed VS Code saved-file `E-WITH-UNIT-001` diagnostics through option-value fallback ranges so incompatible report display units underline the requested unit value.
- Batch 888: Made VS Code saved-file uncertainty argument diagnostics underline invalid named argument values such as `samples=many` instead of the uncertainty constructor name.
- Batch 889: Clarified workflow 02 case status wording by separating initial CaseTable manifest state from final CaseResultCollection status in bindings, prints, and docs.
- Batch 890: Marked export-summary field connectors as report-aware semantic tokens so `as` and `with` in summary CSV field rows use report role colors instead of generic keyword coloring.
- Batch 891: Made partial DB table read/write targets role-aware in LSP fallback highlighting so `write ... to args.database.table(...)`, `read sqlite ... as ...`, and copy/move `to` clauses keep DB/external colors before full type resolution.
- Batch 892: Colored `connect ... to ...` solver endpoints and `to` clauses in LSP fallback highlighting so component connection lines no longer drop to generic keyword/property colors before richer semantic context.
- Batch 893: Added role-aware fallback coloring for partial workflow/report clause keywords so `sort ... by`, `join ... with`, `summarize ... by`, repeated plot `and`, `show ... as`, and summary field `as/with` no longer fall back to generic keyword colors.
- Batch 894: Marked declaration keywords such as `schema`, `domain`, `component`, `system`, `class`, `fn`, `method`, `package`, and `version` with declaration semantic modifiers so checked-code highlighting preserves declaration colors instead of generic keyword colors.
- Batch 895: Marked equation `eq` and TimeSeries `of` operator words with solver/timeseries semantic modifiers so checked-code highlighting no longer leaves equation and series type clauses as generic keywords.
- Batch 896: Marked contextual `linear` constant literals with uncertainty/model semantic modifiers so propagation methods, regression algorithms, and uncertainty options do not fall back to generic keyword colors.
- Batch 897: Marked `use` and `import` keywords with declaration/imported semantic modifiers so file and namespace imports use the same editor color family as imported namespace tokens.
- Batch 898: Marked validation/filter condition words such as `is`, `none`, `or`, and range `and` with validation semantic modifiers so schema constraints and `where` filters no longer leave boolean condition syntax as generic keyword colors.
- Batch 899: Marked statement-leading `return` keywords with the local semantic modifier so function return lines use role-aware editor coloring without repainting catalog literals named `return`.
- Batch 900: Colored measured-vs-simulated RMSE comparison expressions so `rmse measured.T vs simulated.T` marks `vs` and both dotted operands with report/timeseries/validation semantic modifiers instead of generic keyword/property colors.
- Batch 901: Marked class/object copy-with headers so `source with {` keeps the source object and `with` in the model semantic color family, including invalid in-progress copy expressions before semantic object info is available.
- Batch 902: Marked the domain conservation `is shared at connected ports` connector as solver-colored and verified all example keyword semantic tokens now carry a role modifier instead of falling back to generic keyword colors.
- Batch 903: Added an LSP regression guard that scans every `examples/**/*.eng` source and fails if any keyword semantic token falls back to an empty modifier set, keeping role-aware keyword coloring from regressing.
- Batch 904: Extended native workflow guards so workflow 01/02/03 audit every support-file path plus README/text docs for Python, `.py`, notebook, and run-command regressions instead of only checking executable `.eng` sources.
- Batch 905: Added TextMate first-paint coverage for `rmse measured.T vs simulated.T` comparison phrases so the validation metric, `vs` operator, and dotted measured/simulated operands are colored consistently before semantic tokens arrive.
- Batch 906: Added TextMate first-paint coverage for class object construction and copy-with headers so object source names and `with` use model-colored scopes before semantic tokens arrive.
- Batch 907: Colored model workflow phrase keywords such as `predict ... using ...` and `train regression ...` with the model TextMate scope so first-pass VS Code colors match LSP model roles sooner.
- Batch 908: Added a model helper function TextMate scope so `train_test_split(...)`, `regression(...)`, `evaluate(...)`, and `model_card(...)` use model-specific first-pass colors instead of generic builtin colors.
- Batch 909: Added an uncertainty helper function TextMate scope so `measured(...)`, `uniform(...)`, `propagate(...)`, and `probability(...)` use uncertainty-specific first-pass colors instead of generic builtin colors.
- Batch 910: Added a TimeSeries/statistic helper TextMate scope so `integrate(...)`, `mean(...)`, `time_weighted_mean`, and `p90` use TimeSeries-specific first-pass colors instead of generic builtin colors.
- Batch 911: Added an external-boundary helper TextMate scope so `file(...)`, `url(...)`, `env(...)`, and `secret env(...)` use external-boundary first-pass colors instead of generic builtin colors.
- Batch 912: Split the remaining workflow-step, solver, and path helper TextMate scopes so `apply(...)`, `run_case`, `der(...)`, and `join(...)` no longer use generic builtin first-pass colors.
- Batch 913: Added local VSIX package/install freshness and install preflight guidance to VS Code Tooling Status when the active workspace is an EngLang source checkout.
- Batch 914: Renamed VS Code highlight inspector advanced payload fields from `raw` to `advanced_highlight_data` and guarded against the raw payload label returning.
- Batch 915: Reworded VS Code Tooling Status configured executable path states away from fallback wording toward explicit discovered-tool labels and guarded against the old fallback phrasing returning.
- Batch 916: Reworded the native IDE how-to Tooling Status summary from the old fallback-status phrase to configured-path/source status and guarded user docs against the old phrase.
- Batch 917: Reworded current docs away from raw JSON/source-diff phrasing toward manual JSON artifact and line-by-line source comparison wording, with docs-check guards.
- Batch 918: Reworded VS Code highlight-inspector README coverage wording from mapped/missing fallback status to theme fallback coverage state, with an ide-check guard.
- Batch 919: Reworded VS Code planned/internal stdlib import hover text away from workflow-surface/internal-boundary wording toward explicit public stdlib API status, with an ide-check guard.
- Batch 920: Added theme_coverage_status and theme_fallback_scope_count to VS Code highlight inspector/copy payloads while keeping fallback_status compatibility fields, with README and contract coverage.
- Batch 921: Reworded internal_planned stdlib module labels/details from Internal planned and target-surface wording to Internal target and explicit public stdlib API boundaries, then regenerated VS Code editor metadata.
- Batch 922: Added theme fallback scope summary aliases to VS Code highlight inspector and Tooling Status probe payloads, keeping legacy fallback_scope_status fields for compatibility.
- Batch 923: Reworded VS Code README model source-chain quick-fix coverage from skeleton repairs to starter-code repairs and guarded against skeleton-repair wording returning.
- Batch 924: Reworded VS Code README quick-fix merge and cache invalidation text away from fallback-repair/state wording toward local quick fixes and cached review/highlight data, with a contract guard.
- Batch 925: Colored exists(...) as an external-boundary TextMate helper instead of the last generic builtin first-paint helper, with grammar smoke and token-scope docs updated.
- Batch 926: Colored parent(...), stem(...), and extension(...) as path helper TextMate calls alongside join(...), including interpolation coverage, grammar smoke, and token-scope docs.
- Batch 927: Mirrored domain helper TextMate scopes inside string interpolation so model, uncertainty, TimeSeries, and solver helper calls color before the generic builtin fallback.
- Batch 928: Added native primitive evidence summaries to workflow-native-status and VS Code Tooling Status so workflow 01/02/03 show concrete native API, sampling/model/DB, and uncertainty/report primitives instead of only no-Python checks.
- Batch 929: Renamed workflow case-table artifact runner status from manifest_seed_runner to native_template_runner and added smoke/runtime guards so native case execution no longer reads as seed-only.
- Batch 930: Made VS Code Tooling Status native workflow summaries explicitly say no external processes alongside process_count=0 so zero-process evidence is readable without interpreting raw counters.
- Batch 931: Split workflow docs between the implemented native materialize/apply/collect case-table path and the remaining general run-case scheduler work, and renamed internal case-manifest seed test labels to record labels.
- Batch 932: Removed the compatibility-only CaseOutput planned_count member alias from compiler/runtime member lookup and guarded the public API on expected_count.
- Batch 933: Replaced the misleading `fill_missing` editor completion with canonical `check coverage` and `fill missing` workflow snippets, so completion inserts public EngLang syntax and its explicit policy blocks instead of an internal strategy spelling.
- Batch 934: Split `fill_missing(...)` and compatibility-only `select_first_row(...)` out of generic TextMate builtin coloring into validation and deprecated helper scopes, including dark/light theme colors, semantic fallback mappings, and grammar regression fixtures.
- Batch 935: Removed the unsupported `datetime(...)` editor seed and aligned supported external, path, and `date(...)` helpers across LSP semantic modifiers, TextMate first-paint scopes, VS Code themes, native IDE colors, and regression tests.
- Batch 936: Moved builtin editor role groups into compiler-owned syntax metadata, wired native IDE first-paint calls and generated TextMate scopes to that catalog, and restricted percentile highlighting to implemented `p90`/`p95` helpers.
- Batch 937: Added debounced native IDE diagnostics and role-aware color refresh while typing, rejected stale async check/run results, refreshed Problems and highlight views without rebuilding the editor, and fixed visible status and line-count updates.
- Batch 938: Repaired dev-current packaging after the docs/tutorials removal by copying current user and workflow Markdown with source-relative structure, excluding documentation build scripts, and making portable IDE smoke use compile-time UI contracts instead of repository source paths.
- Batch 939: Isolated shared VS Code live-analysis work from individual provider cancellation, sequenced Problems checks per document so stale same-version results cannot overwrite current diagnostics, and added an executable race smoke.
- Batch 940: Protected native IDE edits with Ctrl+S, Save/Discard/Cancel for dirty tabs, native Tauri window-close interception with Save All/Discard All/Cancel, a browser unload fallback, and an executable editor safety smoke.
- Batch 941: Fixed `interpolate` first-paint coloring inside schema missing-policy rows and added an actual VS Code tokenizer audit across every example keyword occurrence and both bundled themes.
- Batch 942: Colored builtin calls in args defaults, missing-policy options before their equals signs, and supported compound derivative units such as `K/s`, with actual TextMate role assertions across all examples.
- Batch 943: Added native IDE current-file search with toolbar and Ctrl+F entry, selected-text prefill, wraparound Enter/Shift+Enter and F3 navigation, case matching, live match counts, completion-popup dismissal, and executable range/shortcut/navigation coverage.
- Batch 944: Added a compiler-backed native IDE Outline with unsaved-buffer document symbols, hierarchy and kind colors, name/kind/detail filtering, exact UTF-16 source navigation, Ctrl+Shift+O and Enter keyboard flow, and Rust/JavaScript contract coverage.
- Batch 945: Added compiler-backed native IDE go-to-definition for the current unsaved buffer with F12, Ctrl+click, and checked-token actions; current-file, imported, and stdlib targets use exact UTF-16 ranges, token-start carets resolve correctly, and already-open dirty tabs are preserved.
- Batch 946: Preserved sampled and derived typed columns through native CaseTable, CaseOutput, and CaseResultCollection stages, separated case/input/collection status columns, made workflow 02 train/select/persist from the final collection, and corrected materialized table bytecode/result objects that were mislabeled as scalars.
- Batch 947: Separated system solver `jacobian_sparsity` entries from the legacy `jacobian_seed` alias, gave each field an accurate status/schema contract, and replaced remaining report/docs seed wording for computed sparsity metadata.
- Batch 948: Implemented native sequential `apply run_case over ...` execution with typed per-case result expressions, `CaseRunResult` tables, result and run-manifest artifacts, calculation/result-hash-verified resume, collision-safe path validation, overwrite and fail/continue policies, final result collection, and workflow 02 coverage with zero external processes.
- Batch 949: Exposed native `CaseRunResult` fields and `run_case` options through compiler-owned editor metadata, added a complete native execution snippet and owner-aware option completion, colored result expressions and scheduler policies with checked-code roles, separated `case_runs` from CaseOutput/collection fallbacks in VS Code and the native IDE, and replaced stale workflow 02 `derive`/grammar evidence with executable `run_case` coverage.
- Batch 950: Added compiler-backed current-file document highlights to `eng-lsp`, VS Code, and the native IDE, including read/write ranges, unsaved-buffer requests, function-local scope isolation, string/comment/literal/unit exclusion, Shift+F12 and caret actions, exact UTF-16 rendering, and executable Rust/JavaScript/editor-contract coverage.
- Batch 951: Replaced workflow 03's remaining `p95` metadata-only uncertainty linkage with native nearest-rank percentile sensitivity propagation, including unit-aware runtime artifacts and workflow regression gates.
- Batch 952: Filled ordinary compiler-resolved expression references into role-aware semantic tokens, marked typed binding declarations explicitly, and added safe current-file semantic rename across LSP and VS Code with stale-buffer, conflict, reserved-name, member/import, and incomplete-coverage rejection.
- Batch 953: Promoted `eng.stats` from a planned placeholder to its existing compiler/runtime-backed TimeSeries summary implementation, added an explicit official import and end-to-end regression evidence, separated TimeSeries/statistics API ownership, aligned IDE completion wording and current docs, and replaced workflow 03's stale metadata-only smoke expectation with its native p95 propagation contract.
- Batch 954: Replaced seed-only case cache hit metadata with content-addressed native CaseRunResult caching, calculation-hash and expected-result-SHA validation, output resume, cache replay, invalid-entry repair, truthful per-table hit/miss counts, `not_configured` runner/scheduler state for non-executed sample tables, and editor/module wording for the verified behavior.
- Batch 955: Added standard current-file Find All References across persistent LSP and VS Code, reusing compiler semantic occurrence scopes, honoring declaration inclusion, reading the unsaved buffer, rejecting stale responses, preserving UTF-16 ranges, and documenting the explicit no-cross-file-index limit.
- Batch 956: Bumped static run plans to `eng-static-run-plan-v2` and separated execution-state wording from module maturity: the pre-execution document is `ready`, nodes are `loaded`/`declared`/`resolved`, and pending reruns are `scheduled` instead of misleading `planned`/`executed` values; tightened schema and runtime evidence accordingly.
- Batch 957: Extended standard Find All References from the current buffer to bounded workspace search for importable symbols, resolving each candidate's static import chain to the same declaration file, preferring open unsaved documents, excluding unrelated same-name symbols and generated directories, and passing the workspace root through the VS Code CLI client.
- Batch 958: Extended safe semantic rename across static file imports: the LSP now edits the importable declaration and every verified workspace reference, prefers open buffers, excludes unrelated same-name symbols, rejects truncated/unreadable/incomplete scans and conflicts as a whole, and makes the VS Code CLI client pass its workspace root while blocking when another EngLang buffer has unsaved changes.
- Batch 959: Extended native IDE References from current-file highlighting to static-import-aware workspace locations, preserving current-buffer read/write overlays, adding file/range navigation and result counts, validating every returned URI/range, and falling back to current-file results when another open EngLang tab is modified.
- Batch 960: Added compiler-backed semantic rename to the native IDE with F2 and checked-token actions, strict prepare/workspace-edit parsing, dirty-buffer preflight, workspace/path/UTF-16/overlap/stale-source validation, all-or-nothing in-memory staging across affected files, unsaved changed tabs, and a toolbar Save All action.
- Batch 961: Exposed compiler-backed linter quick fixes in the native IDE Problems panel and Ctrl+., using the current unsaved buffer, exact diagnostic matching, current-file-only URI validation, bounded UTF-16 edit validation, overlap/stale-buffer rejection, multi-choice selection, and modified-buffer review before Save.
- Batch 962: Removed the VS Code extension's 3,500-line JavaScript copy of compiler quick-fix rules after verifying all 60 explicit dispatch codes plus option/model repairs against `eng-lsp`; code actions now come only from the current unsaved buffer through the compiler-owned endpoint, with exact diagnostic binding and all-or-nothing current-file URI/range/overlap validation.
- Batch 963: Added compiler-owned workspace symbol search to the native IDE with Ctrl+T, ranked keyboard navigation, exact UTF-16 jumps, stale-response rejection, and dirty-tab preservation; added a bounded `eng-lsp --workspace-symbols-stdin` open-document contract so native IDE and VS Code searches both prefer every modified EngLang buffer over disk while rejecting malformed, duplicate, non-EngLang, and out-of-workspace inputs/results.
- Batch 964: Made workspace rename preparation, references, and rename unsaved-aware across the native IDE and VS Code: bounded compiler endpoints now receive every modified open EngLang document, resolve static imports from open text before disk (including declarations that exist only in dirty tabs), reject stale whole-request results, and let the native IDE stage verified multi-file edits atomically in memory without a save preflight.
- Batch 965: Made go-to-definition unsaved-aware across static imports in the native IDE and VS Code: a bounded compiler workspace endpoint now receives every modified open EngLang document, resolves moved or dirty-only declarations from open text throughout recursive import chains, and rejects results when any participating buffer changes.
- Batch 966: Made live diagnostics, hover, completion, semantic highlighting, symbols, and folding unsaved-aware across recursive static imports: the compiler now exposes canonical import-source overrides without changing runtime disk semantics, persistent LSP rechecks open dependents, and bounded workspace snapshot/completion endpoints let the native IDE and VS Code reject stale results whenever any participating modified buffer changes.
- Batch 967: Made already-rendered VS Code role-aware colors and review decorations follow modified static imports: an import edit or close now invalidates same-workspace editor snapshots, clears stale visible decorations, and issues one debounced semantic-token refresh instead of leaving split editors colored from an older import state.
- Batch 968: Made VS Code notice saved and closed static-import changes from Git, formatters, and other disk tools: a bounded `.eng` workspace watcher now ignores generated trees, invalidates editor snapshots, refreshes role-aware colors, and debounces dependent Problems checks according to live/file mode without running saved-file checks against dirty editors.
- Batch 969: Prevented Native IDE silent data loss during file reuse, Save, Save All, close-with-save, and Run: tabs now retain their last disk baseline, reopening an already-open path preserves the buffer, writes are confined to existing workspace files, external disk changes stop the whole preflighted save batch before any file is written, and Run executes only after the same conflict-aware save succeeds.
- Batch 970: Made Native IDE execution use the buffers it just reviewed: toolbar and terminal Run now preflight every open workspace tab in one conflict-aware batch, persist changed EngLang/import/data buffers without rewriting unchanged files, skip unrelated external tabs, cancel before runtime on any conflict or concurrent edit, and apply runtime analysis only while the complete saved snapshot remains current.
- Batch 971: Added stale-safe Native IDE document breadcrumbs: the editor meta bar now derives the caret's file/symbol ancestry from compiler document-symbol ranges, lets each segment navigate through UTF-16-safe selections, and hides symbol ancestry while the checked source is stale.
- Batch 972: Preserved Native IDE editing context across tab switches and full UI rerenders: each tab now retains its UTF-16 selection, selection direction, and horizontal/vertical viewport, restores them without stealing focus, and clamps stale offsets after source-length changes.
- Batch 973: Added source-ordered Native IDE problem navigation: F8/Shift+F8 and compact Previous/Next controls now cycle through diagnostics that match the active Problems filters, select exact UTF-16 ranges, wrap at file boundaries, reveal the active row, and refuse stale analysis.
- Batch 974: Added a fixed Native IDE line-number gutter that stays vertically aligned with the editable and highlighted source layers, remains fixed during horizontal scrolling, updates immediately as lines are edited, and widens at long-file digit boundaries without shifting completion coordinates.
- Batch 975: Added exact Native IDE line/column navigation from Ctrl+G or the clickable cursor location: the modal validates 1-based UTF-16 `line[:column]` input against the current buffer, rejects stale source, reveals distant rows and long columns, and preserves the resulting editor view per tab.
- Batch 976: Added direct Native IDE bracket feedback at the caret: matching code and string-interpolation delimiters are highlighted together, unmatched delimiters are marked in red, string literals/comments no longer distort code-bracket pairing, and a cached sparse overlay updates at most two markers without rerendering the full highlighted source on caret movement.
- Batch 977: Unified normalized validation records across static Review JSON and live editor snapshots, fixed `validation_count` to match the emitted array, added target/phase/object result and rule-source metadata, corrected the Review table contract, and added grouped VS Code object validation pass/fail decorations with observed-value hovers.
- Batch 978: Replaced metadata-only TimeSeries alignment/resampling hooks with native exact/nearest/linear materialization without extrapolation, made bound outputs usable by RMSE/statistics/reports/plots and truthful in the object store/VM steps, added compiler diagnostics and unambiguous public result fields, exposed those fields through LSP/VS Code/native IDE completion/hover/highlighting/inspectors, and converted the measured-vs-simulated workflow and golden contracts to consume the native resampled series.
- Batch 979: Added source-hash-verified VS Code TimeSeries alignment warnings from the latest native run: partial/unavailable explicit `align` and `resample` outputs now receive compact inline and overview-ruler markers with counts and runtime reasons, while complete materialization, automatic pairwise metadata, and stale artifacts remain unmarked.
- Batch 980: Added source-hash-verified VS Code fill/imputation and runtime fallback warnings from the latest native run, deduplicated coverage policy warnings when an explicit fill owns the source, made `fill missing` policy behavior explicit with compiler validation and non-preferred policy quick fixes, repaired its completion to insert a bound native interpolation output, and connected materialized fill outputs to native statistics and unit-correct HeatRate integration.
- Batch 981: Added a dedicated VS Code gutter warning icon only for compiler-proven high-risk side effects and external boundaries, while retaining the quieter line/overview markers for other review risks and clearing the icon through the existing stale-snapshot lifecycle.
- Batch 982: Split VS Code validation into focused `vscode-smoke` and `vscode-test` dev commands, so generated metadata and JavaScript contracts can be checked without packaging while the fuller gate also builds `eng-lsp` and audits semantic fallback coverage before the existing release/VSIX gate.
- Batch 983: Added a fake-`eng.exe` saved-file diagnostics backend smoke that verifies CLI routing, Problems ranges/codes/help/tags, review decoration refresh, actionable malformed JSON/exit/stderr failures, and stale document-version result rejection inside every focused and packaged VS Code gate.
- Batch 984: Added compiler-backed VS Code on-type formatting for structural `}` tokens with a current-line-only edit, string/comment filtering, stale/cancelled result guards, structural line-map rejection, focused provider smoke coverage, and shared registration with Format Document/Selection.
- Batch 985: Hardened the native persistent `eng-lsp` document cache against delayed or retried `didOpen`/`didChange` notifications by rejecting non-increasing versions before diagnostics or dependent analysis can run, while preserving same-version saves; added unit, stdio, and `lsp-check` regression coverage.
- Batch 986: Promoted `Area`/`Volume` and `m2`/`m^2`/`m3`/`m^3` from TextMate-only assumptions into compiler-owned quantity and unit registries, native inference and runtime conversion coverage, generated editor metadata, and first-pass VS Code grammar tests with a generator drift guard.
- Batch 987: Promoted `%` and `1` into the compiler-owned unit registry, added attached/spaced percentage parsing and native `%`-to-`1` conversion, constrained quantity name hints to compatible unit candidates, distinguished bare numbers from dimensionless unit contexts in LSP/native IDE/TextMate highlighting, and rejected compiler/legacy unit catalog overlap.
- Batch 988: Added compiler-owned `ThermalTransmittance` metadata and flat, exponent, and parenthesized `W/m2/K` unit spellings; preserved balanced unit parentheses through normalization/source derivation; extended runtime alias conversion and LSP/TextMate coverage; and clarified the public line/doc/block comment policy.
- Batch 989: Added persistent LSP semantic-token delta negotiation, opaque full-result IDs, bounded per-document result history, minimal integer-stream edits, unknown-result full fallback, close-time cache cleanup, and unsaved-buffer stdio reconstruction coverage.
- Batch 990: Fixed the shared semantic-token modifier bitset by removing the unused `static` entry, capping the legend at the LSP-safe 31 modifiers, moving `temporal` from the signed bit 31 to bit 30, removing stale VS Code static selectors, and adding Rust/JavaScript/protocol capacity guards.
- Batch 991: Added shared semantic-role hover fallbacks for units, quantities, declared fields, TimeSeries axes/operations, side effects, external boundaries, uncertainty, and validation; preserved richer symbol hovers ahead of fallbacks; resolved composite units through UTF-16 semantic-token ranges; and added user-facing labels plus Rust, protocol, VS Code, and native payload coverage.
- Batch 992: Added actual stale-process cancellation for invalidated shared VS Code snapshots and superseded saved-file checks, preserved same-revision request sharing, ignored callbacks after diagnostics disposal, exposed a clamped `englang.liveDiagnosticsDelayMs` setting, and added Electron/Node race coverage plus tooling-status visibility.
- Batch 993: Replaced CI's mutating Rust format step with a failing `fmt-check` command, added Markdown final-LF/trailing-whitespace hygiene across 209 source files to `docs-check`, normalized three advanced-solver READMEs, documented the gates, and reconciled stale formatting/token-acceptance checklist entries with existing example and editor coverage.
- Batch 994: Made inline and block `with` options preserve exact whole/key/value source spans, fixed top-level option splitting around nested calls, lists, objects, and quoted separators, corrected CRLF byte offsets, attached compiler-owned ranges to selected option/network/process/sampling diagnostics, and made LSP diagnostics prefer those ranges with UTF-16 conversion before legacy range inference.
- Batch 995: Restored a Rust 1.96 Clippy-clean all-targets workspace, replaced ambiguous positional compiler/runtime/LSP builders with named input contexts, simplified iterator and option handling, bounded large fixed-point enum payloads, repaired CLI item ordering, and removed stale native IDE completion/range patterns while keeping localized allowances only for the high-fanout document-symbol and run-plan serializers.
- Batch 996: Added persistent `eng-lsp` `didChange` diagnostics debounce with a bounded stdin reader queue, configurable 0-5,000 ms initialization delay, latest-version/dependent-document coalescing, immediate open/save/close handling, and protocol coverage proving editor requests remain responsive while diagnostics wait.
- Batch 997: Added persistent `eng-lsp` `$/cancelRequest` handling with reader-thread request registration, numeric/string ID isolation, standard `-32800` responses across request methods, cooperative workspace symbol/reference/rename scan interruption, completed-request cleanup, and stdio coverage proving cancellation does not poison a reused request ID.
- Batch 998: Separated declaration keyword anchors from exact const/system/state-vector name spans, preserved parser-owned name ranges in `TypedBinding` and `HoverHint`, and made LSP declaration semantic tokens prefer those exact ranges before the guarded line-search compatibility path, with CRLF compiler and repeated-name LSP coverage.
- Batch 999: Parsed function parameters from lexer token segments, preserved exact function/parameter/local name spans through `FunctionInfo`, moved their LSP declaration overlays to compiler-owned ranges, and prevented scoped reference scans from adding overlapping token types when a function and parameter repeat the same name.
- Batch 1000: Separated schema/system/domain/component/class keyword anchors from exact declaration-name spans, preserved those parser-owned ranges in schema and semantic container metadata, reset cloned component instances to their binding-name spans, and made normal plus system review-risk LSP overlays consume the same exact ranges with CRLF compiler, instance, and snapshot coverage.
- Batch 1001: Replaced the conditionally overloaded `SemanticProgram.components` field with explicit `component_templates` and `component_instances` collections, added documented `assembly_components()` and `component_symbols()` views, migrated graph/report/runtime/IDE consumers by intent, and kept both template declarations and instance bindings visible to LSP tokens, hovers, completions, references, and document symbols.
- Batch 1002: Preserved parser-owned name spans in semantic metadata for schema columns, system variables, state vectors, component parameters/inputs/locals, class fields, args fields, and class object declarations/fields, then replaced their LSP declaration line searches with validated exact ranges and CRLF regression coverage.
- Batch 1003: Split domain-variable, component-port, and class-method keyword anchors from lexer-owned name spans, preserved the exact ranges in public semantic metadata, and moved their LSP declaration overlays off same-line text search with CRLF AST/semantic/token coverage.
- Batch 1004: Preserved parser-owned type/unit, port-domain, object-class, and copy-source ranges through public semantic metadata; constrained structural reference highlighting to those ranges; split generic types into non-overlapping identifier tokens; and stopped unit fallback scanning from classifying declaration labels as units, with CRLF and repeated-name collision coverage.
- Batch 1005: Promoted top-level state-space `states`/`inputs`/`outputs` type blocks and members from private solver-only metadata to a public span-preserving semantic surface; added exact role-aware tokens, structured hovers, completions, nested outline symbols, type references/rename, review JSON, VS Code fallback selectors, and TextMate member-capture coverage without same-name token overlap.
- Batch 1006: Preserved exact system/component type, unit, and expression spans plus explicit operator name spans through public semantic metadata; made typed state-space vectors and linear-operator type expressions solver-colored from compiler ranges; and pinned vector type/initial-value/member and operator type/matrix diagnostics to their actual source expressions.
- Batch 1007: Preserved exact import-target and const name/type/unit/expression spans through public semantic metadata; pinned import/const diagnostics, namespace/readonly/type/unit semantic tokens, and outline selection ranges to compiler-owned UTF-16-safe locations; and added CRLF, repeated-name, and non-BMP path regression coverage.
- Batch 1008: Preserved exact function parameter and return type/unit spans through AST and public semantic metadata; moved signature quantity/unit colors, unknown-type diagnostics, and function/parameter/local outline selections to compiler-owned UTF-16-safe ranges; and added CRLF, repeated-name, and non-BMP signature regression coverage.
- Batch 1009: Preserved exact block and inline function return-expression spans through AST and `FunctionInfo`; pinned duplicate, missing, unresolved, dimension-mismatch, local-type, and function-purity diagnostics to compiler-owned function/local/expression ranges; and added CRLF plus non-BMP UTF-16 regression coverage.
- Batch 1010: Reconciled current workflow, uncertainty, system-solver, runtime-artifact, bytecode/result, and language-scope documentation with native implementations; separated compiler-time unsolved metadata from runtime numeric results; removed stale one-state-only, metadata-only percentile, and deferred-native-solver claims; and kept broad production solver limits explicit.
- Batch 1011: Preserved parser-owned `where`/`with` block anchors and `where` local spans in semantic metadata; constrained inline `with` option keys, list/enum values, and `file`/`dir`/`join` helpers to exact key/value ranges; moved scoped outline selections to the same UTF-16-safe spans; and added CRLF plus non-BMP collision coverage.
- Batch 1012: Preserved exact `write` source-expression spans through `WriteDecl` and public `WriteInfo`; made simple identifier sources replace lexical keyword fallback only at that compiler-owned range; merged binding, workflow, side-effect, and DB modifiers into one token; kept real uses such as `promote json records` keyword-colored; and added CRLF plus non-BMP regression coverage.
- Batch 1013: Preserved complete fast-binding RHS spans plus exact ML binding/source/prediction-input spans; used those compiler ranges for inferred soft-keyword aliases, model workflow operands, and ML source diagnostics; collapsed `model`/`records` keyword-variable overlaps into one role-rich variable token; and kept `promote json records` plus dotted member occurrences independently classified.
- Batch 1014: Audited all 133 example and grammar-fixture semantic snapshots for partial token overlaps; stopped numeric fallback from splitting identifiers and literals such as `p95`, `rk4`, `expected_sha256`, and `case_001`; emitted decimal exponents as one number token; suppressed operators inside hyphenated workflow literals and compiler-owned composite units; reduced partial overlaps from 295 to 258 and non-string number/operator overlaps from 37 to zero; and added that zero-overlap invariant to the VS Code coverage gate.
- Batch 1015: Removed the remaining 46 non-string semantic-token overlaps across import namespaces, ML operands/features, and `apply` callables; kept import targets as one atomic namespace while splitting dotted workflow paths into parameter/receiver/property/function segments; merged review-risk modifiers only at the first identifier's existing symbol range; added VS Code fallback scopes for the newly observed role pairs; and upgraded the 133-snapshot coverage gate to reject every overlapping non-string token pair.
- Batch 1016: Split lexical string tokens around nested interpolation parameters/properties, format precision numbers, display units, and quoted import namespaces; preserved every inner semantic role at its UTF-16 range while emitting string tokens only for uncovered fragments; added non-BMP interpolation and quoted-import regression coverage; and upgraded the 133-snapshot coverage gate to reject every overlapping semantic-token pair without a string exception.
- Batch 1017: Audited 403 diagnostics across 153 example, diagnostic, and grammar-fixture files; replaced 136 inferred LSP ranges with exact compiler-owned anchors for component assembly balance/loop, unconnected-port, and invalid port-domain diagnostics; fixed port declarations so trailing `#`/`//` comments cannot become part of the domain reference; preserved the assembly anchor through review/report artifacts; renamed executable assembly/equation metadata away from seed-only wording; and added CRLF, non-BMP, repeated-text, schema, and corpus regression coverage.
- Batch 1018: Removed nine false `E-NET-INVALID-URL` diagnostics from editor grammar fixtures by resolving declared `Url`/const/local aliases before validation and leaving unsupplied runtime `args.*` values unresolved instead of malformed; added exact request/download URL operand spans through AST, semantic network metadata, diagnostics, and normalized review boundaries; ended fast-binding and download parsing at the final lexer token so trailing `#`/`//` comments cannot enter expressions or output paths; and added CRLF, non-BMP, repeated-text, alias, dynamic-Args, review, and fixture regression coverage.
- Batch 1019: Unified inline and attached `with` ML options as structured compiler metadata with exact expression, key, value, and per-feature spans; moved every `E-ML-SOURCE-*` and `E-ML-ARGS-*` diagnostic plus ML option semantic token to those ranges; excluded trailing `#`/`//` comments from multiline option values and ignored braces inside inline-option strings/comments; and reduced the 153-file diagnostic audit from 167 to 152 inferred ranges with a permanent non-regression gate.
- Batch 1020: Parsed uncertainty constructor positional and named arguments into exact compiler-owned binding, expression, source, key, and value spans; moved every `E-UNC-SOURCE-*` and `E-UNC-ARGS-*` diagnostic plus uncertainty source/option semantic token to those ranges; preserved nested calls, CRLF, non-BMP text, dotted values, repeated names, and trailing-comment boundaries; and reduced the 153-file diagnostic audit from 152 to 139 inferred ranges without claiming the separate uncertainty-validation expression diagnostics.
- Batch 1021: Preserved exact sampling binding, RHS, distribution key, and distribution value spans through public semantic metadata; anchored missing `count` and missing `uniform(lower, upper)` diagnostics to the owning `sample <method>` expression; moved sampling declaration/distribution semantic tokens and Outline selections off same-line search; added CRLF, non-BMP, repeated-text, trailing-comment, overlap, and corpus coverage; and reduced the 153-file diagnostic audit from 139 to 129 inferred ranges.
- Batch 1022: Preserved exact command expression, target, clause key/value, and assertion operand/operator/tolerance spans through public semantic metadata; anchored direct uncertainty comparison, percentile threshold, probability-expression, and generic validation-unit diagnostics to the offending expression; made command semantic colors plus command/assert Outline selections source-owned; made the direct-comparison quick fix honor the diagnostic range before legacy text search; added CRLF, non-BMP, repeated-text, trailing-comment, UTF-16, overlap, and corpus coverage; and reduced the 153-file diagnostic audit from 129 to 125 inferred ranges.
- Batch 1023: Anchored every simulation and algebraic/component-solver contract diagnostic to compiler-owned source: unknown targets select the target name, missing required options select the owning `simulate`/`solve` RHS, and malformed supplied options select their exact value. Added CRLF, non-BMP, repeated-text, UTF-16, quick-fix, and corpus coverage; made option repairs prefer the Problems range and insert a missing single option into an attached or new `with` block; and reduced the 153-file diagnostic audit from 125 to 106 inferred ranges.
- Batch 1024: Preserved class field-default, validation-expression, method return type/unit/expression, and object-field expression spans through public semantic metadata; anchored every `E-CLASS-*` diagnostic to the offending class/object/call occurrence; colored method return quantities and units from those spans; moved class, validation, method, object, and explicit object-field Outline selections to compiler-owned ranges while hiding copied fields that point into the source object; added CRLF, non-BMP, repeated-text, UTF-16, overlap, and corpus coverage; and reduced the 153-file diagnostic audit from 106 to 98 inferred ranges.
- Batch 1025: Preserved domain generic kind/name, domain variable type/unit, conservation, component parameter type/unit/default, component-local expression/equation, constructor argument, connect endpoint, and equation-side spans through public semantic metadata; anchored domain contracts, connect compatibility, component parameter/equation/boundary/behavior, and physical-equation diagnostics to the failing declaration, endpoint, call, argument, unit, or equation side; added domain/component quantity/unit and connection endpoint colors plus source-owned Outline selections while removing synthesized residual children; added CRLF, non-BMP, UTF-16, fixture, and corpus coverage; and reduced the 153-file diagnostic audit from 98 to 70 inferred ranges.
- Batch 1026: Replaced ad hoc `promote csv/json/toml` and `promote json records` string parsing with lexer-token `PromotionDecl` metadata that accepts ordinary whitespace variation and preserves exact binding, expression, source, source-path segment, `as`, and schema spans; exposed promotion spans through `CsvPromotion`/`ConfigPromotion`; anchored schema lookup, CSV/JSON source, missing-column, Args-source, and config validation diagnostics to the schema or source operand; suppressed missing-column/field cascades when the external source could not be read; moved promotion semantic roles and Outline selection to those ranges; added CRLF, non-BMP, repeated-name, UTF-16, fixture, and corpus coverage; and reduced the 153-file diagnostic audit from 70 to 49 inferred ranges.
- Batch 1027: Replaced side-effect and database target string reconstruction with lexer-token metadata for print/log interpolation, CSV export fields, writes, DB reads/writes, nested file operations, and process runs; exposed exact keyword, operand, format, path, connection, table, and interpolation spans through the public semantic model; made native runtime DB reads/writes consume the same structured targets instead of reparsing expression text; anchored 18 process, DB, export, write, print, and file diagnostics plus their semantic roles and Outline selections to those ranges; added CRLF, non-BMP, repeated-name, UTF-16, fixture, and overlap coverage; and reduced the 153-file diagnostic audit from 49 to 31 inferred ranges.
- Batch 1028: Preserved exact function-name and argument byte ranges while parsing calls; anchored quantity ambiguity, HeatRate sum, dimensionless addition/subtraction, and function-call diagnostics to the unit, `sum`, operator, function name, or failing argument; stopped strings and function arguments from being misread as a binding's returned quantity; clarified that compatibility highlighting does not make context-only helpers public top-level calls; added CRLF, non-BMP, repeated-text, UTF-16, and fixture-corpus coverage; and reduced the 153-file diagnostic audit from 31 to 15 inferred ranges.
- Batch 1029: Anchored the remaining derivative-duplicate, legacy row-selection, table-join, run-case, deprecated root, test/assert/golden, and implicit TimeSeries-fill diagnostics to compiler-owned source ranges; exposed the legacy struct name span; removed the duplicate missing-results error from `apply run_case`; added exact source-slice and non-BMP UTF-16 coverage; and tightened the 153-file diagnostic audit from 15 inferred ranges to zero.
- Batch 1030: Added source ownership IDs to lexer/parser spans so current-document Outline cannot apply imported-file ranges to the root buffer; exposed exact table-transform and network-request binding spans plus args/test/golden/expectation container spans; moved every active Outline path to compiler-owned selection start/end coordinates; removed same-line symbol-name search and display-name-length selection inference; excluded import-owned definitions from the current document Outline; and added CRLF, non-BMP, repeated-text, synthetic-name, import, and full source-corpus range coverage.
- Batch 1031: Extended compiler source ownership from Outline into current-document diagnostics, semantic declaration overlays, structural token classification, review-risk assembly overlays, and hover fallback; made root hover metadata win same-name import collisions while retaining imported symbols for completion/reference/definition and imported-reference hover; labeled hover origin explicitly; preserved root object versus imported class-rule ownership in review validation spans; and added adversarial same-line/name import coverage with CRLF and non-BMP root text.
- Batch 1032: Retained a compiler-owned root/import source-file registry behind every source ID; exposed path lookup without serializing unsafe numeric IDs; projected portable import paths into validation spans and hover payloads; and made the VS Code Review panel distinguish result versus rule locations and open imported class rules in their owning `.eng` file.
- Batch 1033: Replaced per-provider VS Code `eng-lsp` subprocesses with one dependency-free persistent stdio JSON-RPC client; synchronized open/change/save/close buffers and watched files; consumed versioned publishDiagnostics; routed hover, completion, navigation, symbols, folding, formatting, quick fixes, and protocol semantic tokens through the shared process; retained bounded CLI endpoints only as compatibility fallbacks; added an in-session `englang/snapshot` request for review decorations; and covered framing, UTF-8 byte lengths, cancellation, crash restart, direct semantic-token use, and graceful shutdown.
- Batch 1034: Added bounded, byte-identical VS Code and native IDE visual-acceptance workspaces; removed a planned `eng.stats` dependency exposed by the real native check; captured and inspected EngLang Light, EngLang Dark, and native IDE full-window baselines with clean language/diagnostic state; added screenshot manifest integrity plus semantic/diagnostic fixture coverage to `editor-visual-check` and `lsp-check`; and documented the intentional manual pixel-review boundary.
- Batch 1035: Re-audited the completed AST, semantic-symbol, diagnostic, semantic-token, and Outline source-range contracts; added an exhaustive public `AstItem::primary_span()` accessor with explicit anchor-versus-full-extent wording; added a 153-source parser corpus gate for non-empty UTF-8 ranges, exact byte line/column metadata, and root/import ownership; and reconciled the two stale parent checklist items without changing their already-complete child claims.
- Batch 1036: Replaced full-text persistent editor changes with LSP Incremental sync; made the Rust server apply ordered UTF-16 range edits transactionally while rejecting malformed line, reversed, and surrogate-splitting ranges; made the VS Code client send one minimal Unicode-safe diff with full-text fallback for older servers and CRLF-boundary changes; added unit, stdio, client, and package-contract coverage; and kept compiler parse/semantic recomputation explicitly separate instead of claiming full incremental analysis.
- Batch 1037: Replaced the native case runner's hardcoded sequential metadata with an explicit validated `scheduler = sequential|parallel` and bounded `workers` contract; executed case result expressions on real scoped worker threads with deterministic balanced static partitions and source-order results; preserved dependent output evaluation per case; added configured/effective worker counts, worker slots, lifecycle events, scheduler-aware cache identity, unified `native_expression_runner` wording, artifact/schema/IDE/LSP/VS Code exposure, actual-concurrency and uneven-partition regressions, and Workflow 02 end-to-end evidence with 8 native cases on 4 workers and zero external processes.
- Batch 1038: Added a shared exact-source compiler-analysis cache to each persistent LSP document; made diagnostics, completion, hover, semantic tokens, Outline, folding, navigation, references, rename, and the extension snapshot request reuse one `CheckReport` plus a lazy `LspSnapshot`; retained cached analysis across same-text saves/version changes; invalidated changed documents and recursive open import dependents while preserving unrelated document caches; cleared all open analyses for watched-file changes; and added hit/miss/lazy-projection regressions without claiming within-document incremental parse or semantic recomputation.
- Batch 1039: Added an executable Light/Dark/native IDE screenshot comparator for supplied full-window captures; enforced baseline dimensions, significant per-channel RGB deltas, changed-pixel and mean-channel thresholds; emitted machine-readable summaries plus magenta diff PNGs; integrated a zero-diff decoder self-check into `editor-visual-check`; verified a fully altered capture fails; and retained manual capture/state review instead of claiming cross-platform pixel equivalence or automated GUI control.
- Batch 1040: Added a compiler-owned report retarget path for changed open documents whose complete token stream, absolute token spans, and token-bearing source lines remain identical; reused prior parse/semantic results for safe comment-only and blank-line edits; rebuilt source-dependent editor snapshots lazily; retained hard invalidation for recursive import dependents; and proved cache-bearing, semantic-token, anchored-line, and source-position changes use fresh full analysis without claiming general incremental parsing.
- Batch 1041: Added the first token-changing within-document compiler fast path for clean top-level numeric-binding documents: reparsed and semantically reanalyzed only the changed final logical line with absolute source spans, verified the isolated old result owned the final report records, patched the inferred/type/hover/unit records and syntax token count, rebuilt the editor snapshot lazily, and proved report/review/bytecode/LSP equivalence with fresh full checks while earlier-line, renamed, dependent, diagnostic, import, cache, and richer-language edits retain full-analysis fallback.
- Batch 1042: Expanded the token-changing compiler fast path from the final line to any one independent numeric binding in a clean binding-only document; preserved the unchanged report prefix; reparsed and semantically reanalyzed the changed line plus every later binding whose absolute spans shifted; validated unchanged line endings, stable names, unique numeric records, and isolated old suffix ownership; proved variable-width non-terminal edits and trailing spans equal a fresh full report/LSP snapshot; and retained full fallback for multi-line, renamed, dependent, diagnostic, import, cache, richer-language, line-count, and line-ending changes.
- Batch 1043: Added a prefix-aware semantic analysis boundary for token-changing scalar binding suffixes; expanded the compiler/LSP fast path from independent numeric literals to backward alias chains; propagated changed source units and alias targets through later inferred/type/hover/unit records while preserving the unchanged prefix; renamed the public compiler/LSP path around its scalar-suffix contract; proved report/review/bytecode/LSP equivalence with fresh checks; and retained full fallback for unresolved aliases, compound expressions, multi-line edits, diagnostics, imports, caches, line-count/ending changes, and richer language constructs.
- Batch 1044: Expanded scalar binding suffix reanalysis from exactly one changed line to coordinated multi-line binding edits; reparsed and reanalyzed once from the first changed binding; allowed declaration and alias renames when line identity, global name uniqueness, and backward source-order resolution remain valid; proved atomic rename/type propagation equals fresh compiler review/bytecode and LSP snapshots; and retained full fallback for changed trivia lines, incomplete or duplicate renames, unresolved aliases, compound expressions, diagnostics, imports, caches, line-count/ending changes, and richer language constructs.
- Batch 1045: Expanded scalar suffix reanalysis across variable-width token-free trivia edits; preserved records before the first binding at or after the first changed standalone comment or blank line; reparsed absolute spans and reanalyzed the affected numeric/backward-alias suffix once; proved compiler report/review/bytecode and persistent-LSP snapshot equivalence with fresh checks; and retained full fallback for binding layout changes, token-bearing non-binding lines, compound expressions, diagnostics, imports, caches, line-count/ending changes, and richer language constructs.
- Batch 1046: Replaced same-line-count and same-line-ending scalar suffix matching with a byte-exact raw-line common-prefix boundary; reparsed old/new scalar suffixes independently so standalone trivia insertion/removal and LF/CRLF shifts update absolute spans, line numbers, and syntax line counts without full analysis; proved chained compiler report/review/bytecode and persistent-LSP snapshot equivalence with fresh checks; and retained fallback for changed binding cardinality, token-bearing non-binding lines, unresolved/compound expressions, diagnostics, imports, caches, and richer language constructs.
- Batch 1047: Expanded scalar suffix reanalysis across binding cardinality changes; allowed middle/final binding insertion, multi-binding removal, complete clearing, and restart from a trivia-only report; atomically patched inferred/type/hover/unit vectors, token/AST/binding/line counts, and the first top-level workflow line; proved compiler report/review/bytecode and persistent-LSP snapshot equivalence with fresh checks; and retained fallback for forward/unresolved aliases, duplicate names, compound expressions, token-bearing non-binding lines, diagnostics, imports, caches, and richer language constructs.
- Batch 1048: Expanded strict scalar suffix reanalysis from literals and backward aliases to compiler-validated pure `+`, `-`, `*`, and `/` arithmetic over registered-unit literals, parentheses, and earlier typed scalar bindings; reused the component parameter arithmetic grammar to reject malformed, unresolved, dimensionally incompatible, call, and workflow forms; proved input type propagation through arithmetic and aliases plus compiler report/review/bytecode and persistent-LSP snapshot equivalence with fresh checks; and retained full fallback for diagnostics, imports, caches, token-bearing non-binding lines, and richer language constructs.
- Batch 1049: Added a compiler-owned incremental path for declaration-only scalar documents with registered explicit quantity annotations and pure scalar RHS expressions; preserved the prefix before changed trivia/declarations; atomically patched expected-type, typed-binding, hover, type-info, unit-derivation, syntax-count, and workflow-line records across type/unit/RHS edits, declaration addition, complete clearing, and trivia-only restart; integrated the path into the persistent LSP cache; proved report/review/bytecode and LSP snapshot equivalence with fresh checks; and retained full fallback for mixed fast/explicit declarations, unresolved/forward references, calls, non-scalar types, diagnostics, imports, caches, and richer constructs.
- Batch 1050: Added the unified public `recheck_scalar_declaration_suffix_incrementally` compiler API for clean top-level scalar documents; allowed fast bindings and registered explicit declarations to interleave and switch style inside the affected suffix; tracked independent inferred, expected, and shared typed/hover/type/unit prefix indexes while patching syntax counts and the workflow line atomically; moved the persistent LSP cache from two homogeneous probes to the unified path; proved style transitions, suffix growth, complete clearing, trivia-only restart, compiler report/review/bytecode equality, and LSP snapshot equality against fresh checks; retained the existing homogeneous APIs as compatibility boundaries; and kept full fallback for unresolved/forward references, duplicate names, incompatible dimensions, calls, diagnostics, imports, caches, token-bearing non-declaration lines, and richer constructs.
- Batch 1051: Consolidated the three scalar incremental compiler APIs onto one mode-driven suffix engine; reduced the fast-only and explicit-only entry points to compatibility wrappers that enforce their original declaration-kind policy; removed duplicate raw-line boundary detection, suffix parsers, report-shape validators, semantic analyzers, patch logic, and temporary compatibility aliases; added trivia-only cross-style rejection coverage; and retained all homogeneous, mixed, strict-fallback, fresh-equivalence, and persistent-LSP cache behavior while removing more code than the cleanup added.
- Batch 1052: Made compatibility-only `regression_table(...)` and `train_regression(...)` visibly non-preferred across compiler diagnostics, exact call-name ranges, model-plus-deprecated semantic tokens, TextMate first-paint scopes, VS Code diagnostic tags, and documentation; added a bounded single-line migration action to `train regression <table>` plus canonical attached options; corrected alias-specific ML error wording; clarified that native linear regression computes real model metrics and artifacts without Python; and reconciled stale backlog wording that still listed bounded parallel case scheduling as unimplemented.
- Batch 1053: Expanded the unified scalar declaration suffix engine to pure top-level `const` declarations with registered scalar quantity types; allowed constants to interleave with fast and explicit declarations and participate in backward aliases and pure scalar arithmetic; patched `ConstInfo`, expected, typed, hover, type, unit, syntax-count, and workflow records together across value/type/unit/name edits, additions, removals, complete clearing, and trivia-only restart; kept the homogeneous compatibility APIs const-free; proved compiler report/review/bytecode and persistent-LSP snapshot equality against fresh checks; and retained full fallback for calls, non-scalar constants, forward/unresolved references, duplicates, diagnostics, imports, caches, and richer constructs.
- Batch 1054: Extended scalar declaration suffix rechecks across unchanged supported `use/import eng.*` module prefixes; reparsed and validated the preserved prefix, matched its exact import semantic records and syntax/token/declaration counts against the prior report, retained imports while changing, clearing, and restarting the scalar suffix, proved compiler report/review/bytecode and persistent-LSP snapshot equality against fresh checks, and kept full fallback for import-line edits, supported imports inside the affected suffix, planned/internal/unknown modules, file imports, diagnostics, calls, caches, and richer constructs.
- Batch 1055: Extended bounded scalar declaration suffix rechecks across unchanged static file imports when every recursively imported semantic definition is a pure registered scalar `const`; separated imported constants from root declaration-mode counts, validated unique source ownership plus source-aware expected/inferred/constant/typed records, preserved imported environments across root edits, clearing, restart, and all three public APIs, proved compiler report/review/bytecode and persistent-LSP snapshot equality against fresh checks, invalidated recursive dependents when an imported open buffer changed, and retained full fallback for import edits, functions or other imported definitions, diagnostics, calls, caches, and richer constructs.
- Batch 1056: Closed a full-analysis IDE metadata gap for pure scalar arithmetic over typed aliases; reused the compiler's structured component-parameter arithmetic parser to evaluate result dimensions, disambiguated registered quantities from declaration names such as `dT` and `ratio`, preserved an operand type when a result dimension remained ambiguous, and now emits inferred declarations, typed bindings, hover hints, type information, and unit derivations for alias-only arithmetic without requiring a unit literal. Applied the same inference to top-level, scoped `where`, and class-field expressions; strengthened static-import compiler and persistent-LSP fixtures so imported const arithmetic retains editor hover metadata through suffix reuse and recursive import invalidation; and limited the structured path to resolved registered scalar operands and representable result dimensions without broadening general incremental-analysis eligibility.
- Batch 1057: Extended bounded scalar suffix rechecks across unchanged static imports that contribute pure registered scalar functions; exhaustively validated imported function ownership, source spans, unique names, registered parameter/return dimensions and canonical units, and local-record shape; allowed a fast-binding RHS to directly call one of those functions with exact arity and dimension-compatible scalar arguments; preserved imported constants and function contracts across root edits, clearing, restart, persistent-LSP cache reuse, and recursive import invalidation; proved compiler report/review/bytecode and LSP snapshot equality against fresh checks; and retained full fallback for non-scalar functions, edited imports, invalid arguments, annotated or `const` calls, nested calls, call arithmetic, diagnostics, and richer constructs.
- Batch 1058: Extended direct imported scalar-function suffix reuse from fast bindings to registered explicit scalar declarations; factored one strict function-call contract for exact arity, dimension-valid scalar arguments, registered parameter/return quantities, and unit-consistent functions; added explicit return-dimension matching against the declared quantity both during suffix analysis and prior-report validation; proved explicit-only and mixed persistent-LSP reuse against fresh compiler snapshots; and retained full fallback for mismatched returns, invalid arguments, `const` calls, nested calls, call arithmetic, diagnostics, and richer constructs.
- Batch 1059: Completed direct imported scalar-function suffix reuse across all three scalar declaration forms by extending the strict annotated-expression contract to root `const` declarations; required exact arity, dimension-valid scalar arguments, registered unit-consistent function contracts, and return dimensions matching explicit or `const` annotations; admitted unchanged imported scalar constants that directly call an eligible imported function; proved compiler report/review/bytecode and persistent-LSP equality against fresh checks through repeated edits and import invalidation; and retained full fallback for wrong arity or return dimensions, nested calls, call arithmetic, built-ins, diagnostics, and richer constructs.
- Batch 1060: Extended scalar function-call support from direct RHS values to one or more atomic call operands inside pure `+`, `-`, `*`, and `/` arithmetic across fast, explicit, and `const` declarations plus unchanged imported constants; reused the structured component scalar tokenizer/parser for precedence, parenthesis, unit, malformed-operator, arity, and argument-dimension validation; separated declaration-signature trust during full semantic inference from final `unit_consistent` trust during incremental report reuse; fixed direct-call parsing so `f(a) + g(b)` is not misread as one call; preserved inferred type/hover/unit metadata for valid call arithmetic; proved compiler report/review/bytecode and persistent-LSP equality through repeated edits and import invalidation; and retained full fallback for nested calls, mismatched dimensions, unsupported functions, diagnostics, and richer constructs.
- Batch 1061: Extended registered pure scalar calls to recursively nested call arguments in full semantic inference and bounded imported-scalar suffix rechecks; reused the same structured token resolver for direct, arithmetic, explicit, `const`, and imported-constant forms; accumulated and validated every nested call contract under declaration-signature trust for fresh analysis and final `unit_consistent` trust for report reuse; prevented invalid or unknown nested calls from being accepted through legacy unit-only fallback; improved `E-FN-CALL-003` guidance for scalar call arguments; and proved compiler report/review/bytecode plus persistent-LSP equality through nested-call edits, clearing, restart, and import invalidation while retaining fallback for invalid, non-scalar, workflow, and richer expressions.
- Batch 1062: Made nested user-function diagnostics recurse through direct scalar-call arguments; mapped each child call through its compiler-owned source span; changed inner dimension mismatches to underline the failing inner argument and unknown inner calls to underline the inner function name; reused the known inner return dimension for the outer contract; suppressed duplicate outer `E-FN-CALL-003` diagnostics after an inner failure; preserved built-in math-call handling; and added compiler source-slice plus CRLF LSP range regressions.
- Batch 1063: Extended recursive user-function diagnostics from direct call arguments into parenthesized scalar arithmetic operands and built-in-call arguments; mapped every traversed operand through compiler-owned source spans; kept the generic unresolved-argument diagnostic only when no nested call explains the failure; made the traversal quote/escape-aware so call-like string contents remain inert; aligned dimensionless math helpers with built-in classification; limited percentile built-ins to `p` plus digits so arbitrary `p`-prefixed calls report as unknown; added compiler source-slice and CRLF LSP range regressions; and corrected public incremental API comments that still described valid nested calls as unsupported.
- Batch 1064: Made shared top-level expression splitting quote/escape-aware across function and object calls, component/behavior arguments, process `env` objects, sampling ranges, and scalar dimension helpers; kept commas, semicolons, parentheses, and arithmetic symbols inside quoted values inert; preserved source-slice argument ranges; removed false process-environment diagnostics for quoted delimiters; and added parser, compiler, and LSP regressions covering quoted commas, parentheses, escaped quotes, and workflow options.
- Batch 1065: Promoted the compiler's nine dimensionless scalar math functions into one public catalog consumed directly by LSP semantic scanning, completion, generated editor metadata, and TextMate grammar generation; changed `sqrt`, `exp`, `ln`, trigonometric, and inverse-trigonometric calls from generic user-function coloring to built-in `defaultLibrary` coloring; added missing `predictor(...)` completion and solver coloring; made call-style `predict(...)` use the same solver role while preserving command-style model prediction; and expanded LSP plus first-paint grammar fixtures from 982 to 993 token expectations.
- Batch 1066: Replaced four divergent percentile recognizers with one compiler-owned `parse_percentile_fraction` contract shared by semantic analysis, runtime materialization, uncertainty propagation, and JIT planning; bounded built-ins to integer `p1` through `p100` while retaining leading-zero forms such as `p05`; exported the same bounded pattern through editor metadata; added dynamic TimeSeries built-in coloring for LSP, native IDE first-paint, call-style TextMate, and bare `summarize ... by [...]` statistics; kept `p0`, `p101`, decimal forms, and unrelated `p`-prefixed calls out of built-in coloring; and expanded first-paint grammar fixtures from 993 to 999 token expectations.
- Batch 1067: Separated parser-lowered command expressions from user-written function calls in the compiler AST; kept bound `render template ...` commands typed as `TemplateFile`; removed `render` from the callable built-in set; added `E-RENDER-CALL-001` with command-syntax recovery guidance and an exact compiler-owned function-name range; propagated the diagnostic unchanged through LSP UTF-16 ranges; made Native IDE embedded-source smoke contracts normalize Windows CRLF before multiline checks; and documented the command-only public API across current status, language, CLI, workflow-module, and VS Code references.
- Batch 1068: Reconciled the public external-value helper catalog with compiler and runtime behavior: made `url(...)` and non-secret `env(...)` real top-level and Args-default built-ins instead of editor-only colors/completions; added typed `Url`/`String` inference, normalized Args values, native print/write value evaluation, environment fallback and explicit missing-value failure, provenance statuses, and run-lock invalidation from environment/existence observations; added precise constructor diagnostics and LSP ranges for bindings and Args defaults; clarified completion wording and the `env` versus `secret env` boundary; and added compiler/runtime/LSP regressions including ordinary whitespace before call parentheses.
- Batch 1069: Reconciled the public `rmse(left, right)` API with native execution: registered `rmse` as a compiler built-in; made the compatibility `rmse left vs right` command parse and lower to the same canonical call; added shared compiler-owned operand parsing used directly by runtime metric materialization; preserved quantity-aware result typing for known TimeSeries inputs and native display-unit conversion; added exact `E-RMSE-CALL-001` ranges; switched the measured-vs-simulated fixture to the preferred call; classified RMSE as a validation builtin for TextMate first-paint while applying report/timeseries/validation semantic roles to both call operands; expanded grammar coverage to 1000 tokens; and updated the eng.quality registry, completion wording, CLI/language/TimeSeries/status documentation, compiler/runtime/LSP regressions, and generated editor metadata.
- Batch 1070: Reconciled the globally completed and colored `duration_above` and `sum` APIs with native behavior: added compiler-owned structured statistic-call parsing; made `duration_above(series, threshold)` a typed `Duration [s]` value call with exact source/threshold/unit diagnostics; implemented sample-sum execution in runtime, uncertainty propagation, and JIT reduction; reused one runtime statistic kernel for report and print/export evaluation; materialized computed statistic bindings into `typed_payload.numeric_values[].value`; made explicit computed bindings printable through that payload; and aligned completion wording, semantic coloring tests, module symbols, CLI/language/TimeSeries/status/editor documentation, and generated metadata.
- Batch 1071: Unified explicit computed-scalar declarations with the native call path: explicit `duration_above` and `rmse` expressions now receive the same compiler-owned validation and exact ranges as inferred bindings; explicit statistic, RMSE, and integration expressions remain available to runtime materialization; member-path integration sources record runtime-resolved metadata; and `typed_payload.numeric_values[].value` now converts native statistic, integration, and metric results from their kernel units into each declaration's display unit before print/export reuse.
- Batch 1072: Removed duplicated status wording from the user-facing `eng.case`, `eng.db`, `eng.template`, and `eng.ml` completion descriptions; made module purposes start directly with the capability instead of producing labels such as `Native: Native ...` or `Internal: Internal ...`; and added a registry validation/test that rejects `Supported`, `Native`, `Planned`, or `Internal` purpose prefixes when the module status already supplies that label.
- Batch 1073: Removed planned and internal stdlib modules from ordinary LSP, VS Code fallback, and native IDE completion while preserving explicit-import diagnostics and semantic coloring; centralized the public API status boundary in the module registry; added Rust and generated-metadata guards proving public modules remain discoverable while `eng.building`, `eng.system`, and `eng.ml` are not advertised as usable APIs; and documented the distinction between completion availability and explicit-source recognition.
- Batch 1074: Exposed the existing native ReviewDocument comparison engine as `eng review diff <old-review.json> <new-review.json>` with concise and JSON stdout modes plus optional `semantic_diff.json` output; reused the same reader, diff payload, and artifact writer as `eng review --against`; fixed section comparison to use the union of old/new section hashes so removed sections and their items are reported; added parser, removal, equivalence, and built-binary smoke coverage; and reconciled CLI, reviewability, status, maturity, artifact, and CI documentation that still called the standalone command planned.
- Batch 1075: Moved ReviewDocument extraction, validation, and semantic diff into one compiler-owned Rust API; routed both CLI diff forms and a new bounded Native IDE Tauri command through it; rejected malformed review JSON instead of silently treating it as changed; added a Review-tab baseline picker with automatic post-run refresh, section hashes, item-level added/removed/changed rows, and advanced payload inspection; and closed the stale native IDE diff-panel documentation gap.
- Batch 1076: Projected resolved Args, schema/table evidence, scalar and TimeSeries values, calculation/output results, table-transform counts, and validation outcomes into normalized ReviewDocument `runtime_result` rows; added runtime evidence/status plus deterministic changed-section rehashing while preserving unchanged static hashes; closed missing `symbols` and `config_promotions` hash coverage; preserved full command-validation clause expressions instead of truncating `between` rules; exposed runtime columns in the native IDE and source-hash-matched VS Code Review panel; and aligned artifact, CLI, status, maturity, workflow, tutorial, and CI documentation.
- Batch 1077: Added a validated `eng_report` API for full or bare ReviewDocument input; moved runtime HTML generation after final review enrichment so `report.html` and saved `review.json` share one semantic fingerprint; rendered core runtime values, source/hash evidence, status, and full validation expressions from normalized rows instead of parallel ReportSpec validation data; rejected incomplete review input; and added report/runtime tests plus artifact and three-workflow fingerprint gates.
- Batch 1078: Completed normalized runtime projection for materialized tables, TimeSeries, explicit coverage checks, and source-derived time axes across matching units/quantity, symbol, derived-value, and calculation rows; added TimeSeries/coverage counts, coverage sample summaries, and source table/column/axis evidence to Runtime Review HTML; and added focused Rust plus Workflow 03 gates for the previously empty core rows.
- Batch 1079: Normalized generated-file and native SQLite write side effects into ReviewDocument `runtime_result` rows; resolved `standard_text` targets from their accepted `with.output` option and exposed structured DB table targets in static review; added artifact/database/manifest hashes, transaction/schema status, table and row evidence, Runtime Review rows/counts, public schema definitions, focused Rust regressions, and a six-row Workflow 02 gate.
- Batch 1080: Replaced unavailable numeric fallbacks on native model, model-card, metric, and prediction ReviewDocument rows with typed runtime results carrying computed coefficients, metrics, train/test counts, model/training/prediction hashes, prediction schema/outputs/case IDs, and distinct provenance; added model/prediction evidence counts and Runtime Review summaries; documented the discriminated JSON Schema contract; surfaced normalized rows in the native IDE Model Review panel; and added Rust plus three-workflow regression gates.
- Batch 1081: Repaired the VS Code TextMate audit so current ASAR-based VS Code installs are discovered instead of silently skipped; generated one compiler-owned semantic snapshot bundle for examples and grammar fixtures; made modifier-specific fallback scopes mandatory instead of accepting a generic token-type match; cross-checked 2,083 role-bearing semantic tokens against first-paint scopes across 127 examples; repaired report/test/solver blocks, `connect ... to ...`, standalone `with {`, call-style `predict(...)`, DB `.table(...)`, policy constants, and `apply ... over` operands; removed the dead operator modifier scope; and added LSP, grammar, theme, and example-wide regression coverage.
- Batch 1082: Made `mlp(...)` the only neural-network constructor advertised by completion while retaining executable `ann(...)` source compatibility; added an exact `W-ML-ANN-ALIAS` compiler range, LSP/VS Code deprecated diagnostics, a range-only `ann` to `mlp` quick fix, deprecated first-paint and checked-code coloring, generated metadata guards, and canonical public/internal documentation.
- Batch 1083: Made `sample grid`, `sample random`, and `sample lhs` the only advertised sampling methods while retaining executable `sample uniform`, `sample latin_hypercube`, and `sample latin-hypercube` compatibility; added exact method-token compiler warnings, range-only LSP quick fixes, canonical method-context completion in Rust and VS Code fallback, context-specific deprecated semantic/TextMate coloring, generated metadata guards, diagnostic links/tags, and canonical public/internal documentation without deprecating `uniform(...)` distributions.
- Batch 1084: Canonicalized uncertainty constructor arguments across compiler, LSP, VS Code, examples, and docs; retained executable compatibility names with exact-key warnings and quick fixes; removed alias completion noise; and added deprecated first-paint plus semantic coloring.
- Batch 1085: Centralized uncertainty compatibility argument aliases, canonical replacements, and valid constructor contexts in one compiler-owned registry; routed LSP quick fixes, VS Code diagnostics, generated TextMate first-paint rules, and native IDE lexical fallback through that metadata; removed context-sensitive aliases from the broad legacy workflow-option list; made TextMate uncertainty regions preserve nested call/parenthesis context; and added actual-tokenizer regressions so equal spellings outside their supported constructors are not colored as deprecated.
- Batch 1086: Made native IDE lexical highlighting carry uncertainty-constructor call stacks across source lines; ignored parentheses inside strings and comments; preserved original line offsets when lexical fallback fills gaps around semantic tokens; and added multiline, nested-call, unrelated-call, and split-token regressions for deprecated uncertainty argument aliases.
- Batch 1087: Replaced behavior-node seed/pending/integrated artifact wording with one compiler-owned declaration/execution vocabulary; made exact behavior-call parsing reject identifier-suffix false positives while preserving nested arguments and whitespace; distinguished declaration-only fixtures from native runtime execution; added explicit graph-not-executed solver failures; and synchronized report, IDE, CI guards, examples, and artifact docs.
- Batch 1088: Removed the redundant checked-in user-guide monolith and two obsolete internal tutorial notes; made editor wording checks read the canonical user-doc tree; repaired solver-context and side-effect-policy paths; replaced ambiguous solver/runtime seed language with actual native execution or constraint wording; refreshed crate ownership documentation; and added docs-check guards for load-map entries, code-form document references, retired files, and seed-only implementation wording.
- Batch 1089: Extended the unified scalar suffix recheck beyond scalar-only roots by preserving a verified unchanged rich prefix, including root scalar helpers and `print`, while reparsing and semantically reanalyzing only the final supported scalar suffix; required a clean cache-free/axis-free report, registered preserved bindings, exact semantic-vector tail ownership, and old-suffix equivalence; retained narrow compatibility APIs and full fallback for rich-prefix edits or token-bearing changed tails; reconciled stale LSP documentation; and proved fresh report/review/bytecode plus persistent-LSP equality.
- Batch 1090: Allowed strict final scalar suffix reuse after unchanged non-scalar rich-prefix bindings such as file and directory inputs; moved the scalar requirement from every preserved binding to every old and new suffix result and dependency; rejected direct aliases to non-scalar prefix values; preserved exact prefix records, workflow ownership, and semantic-vector tails; proved compiler and persistent-LSP equality with fresh analysis plus full fallback; and reconciled editor documentation.
- Batch 1091: Extended strict final scalar suffix reuse to declaration-only non-scalar prefixes plus unchanged axis-bearing and cached rich prefixes; selected the root-only, import-free rich contract when a syntactically declaration-only prefix fails the scalar-only contract while keeping imports on their stricter path; verified and regenerated TimeSeries axis metadata; rekeyed cache records with the changed source hash; split typed, hover, type-info, and unit-derivation tail offsets so prefix metadata need not be cardinality-aligned; retained full fallback for non-scalar dependencies and tampered derived metadata; and proved compiler report/review/bytecode plus persistent-LSP equality.
- Batch 1092: Extended rich-prefix scalar suffix reuse across unchanged supported `eng.*` module imports; reparsed only those import lines to verify each compiler record against its exact unchanged root source line, target span, kind, and declared status while preserving other richer-prefix constructs; preserved module metadata alongside file/path, TimeSeries, cache, helper, and command records; retained the stricter scalar-only contract for static file imports and full fallback for stale import metadata; and proved compiler plus persistent-LSP equality against fresh analysis.
- Batch 1093: Extended rich-prefix scalar suffix reuse across unchanged static file imports containing recursively imported schemas, constants, and functions; verified exact root import lines/statuses, replayed the complete canonical path-to-source-ID registry, and validated internal definition plus parallel constant-metadata ownership before reuse; rejected imported system/domain/component/class definitions and scalar-only shape bypasses; preserved workflow-line and other prefix metadata while allowing validated scalar suffix dependencies; kept import edits behind existing open-dependent and watched-file invalidation; added fresh compiler/review/bytecode plus persistent-LSP equality and stale-definition/registry fallbacks; and reconciled the public import-environment contract.
- Batch 1094: Allowed rich-prefix scalar suffix reuse to preserve unchanged recursively imported generic domain definitions; validated registered source ownership across each domain header, type parameter, across/through variable name/type/unit, and conservation line/expression/status; made a domain-only import report enter the rich contract without weakening scalar-only shape checks; added fresh compiler/review/bytecode equality, three tampered-owner fallbacks, and persistent-LSP coverage through a recursive domain/schema import; kept imported systems, components, and classes on full analysis; and reconciled API, status, maturity, LSP, and VS Code documentation.
- Batch 1095: Extended rich-prefix scalar suffix reuse to unchanged recursively imported class definitions; validated registered source ownership and line/status invariants across class headers, field names/types/units/defaults, validation expressions, and method names/return types/units/expressions; made class-only import reports enter the rich contract while keeping imported class objects, components, and systems on full analysis; added fresh compiler/review/bytecode equality, three tampered-owner fallbacks, and persistent-LSP coverage through a recursive class/domain/schema import; and reconciled API, status, maturity, LSP, and VS Code documentation.
- Batch 1096: Replaced the static system solver plan's stale `metadata_only`/`source_order_symbolic_seed`/milestone-`deferred` vocabulary with `ready`, `source_order_residual_plan`, and `not_executed`; changed the static `unsolved` boundary reason to `numeric solve has not been executed`; preserved runtime promotion to actual `computed` method/status/reason values; retained `jacobian_sparsity` as the preferred field and `jacobian_seed` only as its documented compatibility alias; updated compiler/report regressions, review/result/report schemas, the system artifact golden, and canonical status, maturity, architecture, runtime, and artifact documentation.
- Batch 1097: Extended rich-prefix scalar suffix reuse to unchanged recursively imported basic system definitions; made system-bearing reports enter the rich contract; validated registered ownership and exact parallel expected/typed/hover/type/unit records for parameter/state/input/output variables; cross-checked equation spans, residuals, dependency and derivative IR, `ready`/`not_executed` solver plans, Jacobian sparsity, and the compatibility seed alias; retained full analysis for imported state-space structures, components, and class objects; added fresh compiler/review/bytecode equality, four tampered-metadata fallbacks, and persistent-LSP coverage through a recursive system/class/domain/schema import; and reconciled API, status, maturity, LSP, and VS Code documentation.
- Batch 1098: Replaced source-system JIT `interface_only`/deferred-RHS seeds with executable Rust scalar kernel lowering over compiler-normalized residuals; exposed deterministic scalar, derivative, and state/output-unknown layouts; added registered-unit literals plus unary dimensionless functions; implemented fixed-context partial finite-difference Jacobians and single dense Newton steps for square algebraic systems; connected all three candidates to `jit-bench` executor samples and target coverage; added JIT and CLI example regressions; and reconciled CLI, architecture, status, maturity, track, and internal JIT documentation without claiming native code generation or an integrated solver loop.
- Batch 1099: Replaced the remaining deterministic-named-scalar uncertainty gap with native canonical-unit scalar evaluation for literals, backward aliases, pure arithmetic, and dimensionless math; materialized actual values in `typed_payload.numeric_values` and scalar object-store numeric links; fed those values into measured, interval, distribution, and ensemble arithmetic; normalized constructor deviations, mixed-unit offsets, and propagation samples through the unit registry; replaced prefix-biased modulo resampling with full-range midpoint selection; upgraded the internal uncertainty fixture and smoke gate; and reconciled status, maturity, architecture, artifact, and uncertainty documentation.
- Batch 1100: Split static TimeSeries uncertainty planning from runtime calculation results in the exposed artifact API; renamed the review field to `timeseries_uncertainty_plans`, replaced ambiguous metadata method/status fields with `propagation_model = independent_pointwise_sensor_std` and `execution_status = not_executed`, advanced the top-level contract to `eng-review-preview-2` / `review_schema_version = 2`, kept runtime numeric calculations under `typed_payload.timeseries_uncertainty_calculations`, and updated compiler/schema regressions, workflow gates, IDE inspector projection, goldens, examples, architecture, status, maturity, CLI, and artifact documentation.
- Batch 1101: Added a native IDE Uncertainty panel that separates scalar runtime results and actual TimeSeries uncertainty calculations from static TimeSeries plans; exposed `typed_payload.uncertainties[]` and `typed_payload.timeseries_uncertainty_calculations[]` through distinct inspector keys; added sensor declarations, review summaries, policies, propagation notes, human-readable statuses, source navigation, semantic-token panel jumps, and an actionable empty state; and covered the UI contract plus real workflow 03 plan/result projection in JavaScript, Rust, IDE smoke, and documentation gates.
- Batch 1102: Split solver review out of the overloaded native IDE Checks panel; kept metrics, validations, failure counts, and time alignment in a task-focused Checks view; added a separate advanced System panel with solver-result, operator, and equation badges, an actionable empty state, source-linked result tables, and direct system/state-space/solver semantic-token navigation; gave system declarations, state-space type declarations, and `simulate` targets one solver role across compiler semantic tokens, TextMate first paint, VS Code themes, and the native IDE; and guarded the panel boundary, tab order, interaction behavior, grammar parity, LSP behavior, smoke contract, and current IDE documentation.
- Batch 1103: Preserved imported state-space type blocks, typed and legacy vectors, and both operator declaration forms instead of silently dropping vector/operator items at the static-import boundary; extended rich-prefix scalar suffix reuse through imported state-space systems; verified exact source ownership, parallel editor metadata, lowered members, vector layouts, operator endpoints/shapes/compatibility/canonical matrices, equations, residuals, and solver plans; exposed `TypedBinding.is_top_level` provenance and rebuilt the incremental scalar environment from root-scope declarations and importable constants so duplicate or fast system-local names do not block reuse or leak into root expressions; added fresh compiler/review/bytecode equality, stale-metadata fallbacks, persistent-LSP coverage, and current architecture/status/maturity/CI documentation.
- Batch 1104: Preserved component-context fast bindings at the static-import boundary so imported templates retain local calculations and behavior calls; made root component instances clone those complete templates into actual assembly metadata; extended rich-prefix scalar suffix reuse through verified imported component templates and root-owned instances/connections; reconstructed port-domain resolution, sequential local signal contracts, constructor overrides, connections, and complete assembly graphs before reuse; retained non-importable imported system-scoped instances/connections and full fallback for imported class objects or stale ownership/contracts/assemblies; and added compiler report/review/bytecode, persistent-LSP, and current architecture/status/maturity/CI coverage.
- Batch 1105: Imported constructor-shaped component instance bindings and top-level/system connections with their owning system definitions instead of dropping executable component graphs at the static-module boundary; retained arbitrary system-local bindings as non-importable; recorded connect parse context; lowered imported instances, connections, residual assemblies, and a real fixed-point solve through the native runtime; extended rich-prefix scalar reuse with same-source system/instance/connection ownership and exact graph reconstruction; added stale-owner fallbacks plus persistent-LSP fresh-equivalence coverage; documented the remaining compilation-wide instance namespace; and reconciled architecture, status, maturity, track, and CI contracts.
- Batch 1106: Made immutable top-level class object literals and copy-with values cross static file-import boundaries with exact source ownership; added collision diagnostics for duplicate imported/root object bindings; rebuilt object construction, explicit and inherited fields, overrides, copy provenance, class validations, and parallel typed/hover/type metadata before scalar-suffix reuse; added root field-access, review/bytecode fresh-equivalence, five stale-metadata fallbacks, and persistent-LSP coverage; and reconciled architecture, status, maturity, track, CI, and class-object documentation.
- Batch 1107: Threaded exactly verified immutable class/object metadata into the bounded scalar suffix analyzer; allowed a changed fast binding to switch between a registered-scalar direct object field and zero-argument method call and let its typed result feed later suffix arithmetic; retained full fallback for unknown, argument-bearing, non-scalar, or composite member expressions; added compiler report/review/bytecode equality plus persistent-LSP reuse regressions; and reconciled architecture, status, maturity, track, CI, and class-object documentation.
- Batch 1108: Added standard compiler-derived LSP/VS Code signature help for local and statically imported user functions plus zero-argument class-object methods; resolved nested and multiline calls, active parameters, strings, comments, and UTF-16 positions from the unsaved buffer; reused the persistent analysis cache; added stale-result-safe VS Code conversion and Rust/stdio/JavaScript regressions; and documented the remaining compiler-owned built-in API signature catalog work.
- Batch 1109: Replaced the remaining built-in call-signature seed with a compiler-owned typed API catalog; validated module `symbols` into names, overloads, required/optional parameters, types, return types, and display units; completed callable contracts for path, date, network, TimeSeries/statistics, quality, uncertainty, model, solver behavior, and dimensionless math; materialized valid `p1` through `p100` signatures without accepting invalid names; fed the catalog into LSP signature help, completion detail, generated editor metadata, and VS Code validation; removed completion labels that inserted literal `(...)`; preserved user-function shadowing and path snippets; and added compiler, LSP, stdio, JavaScript, and extension-contract regressions.
- Batch 1110: Added compiler-backed call signature help to the native IDE for local/imported user functions, zero-argument class-object methods, and compiler-owned built-in overloads; reused an exact path/source/open-document analysis for two seconds so signature requests and live checks do not immediately duplicate compilation; added nested-call, string/comment, declaration, UTF-16, dirty-import, overload-rendering, and stale-result guards; and documented the shared native IDE/VS Code call-help boundary without treating command-style workflow verbs as callable APIs.
- Batch 1111: Shared native IDE call-help and live-check analysis beyond exact inputs by routing token-stable standalone trivia and supported final scalar-declaration suffix edits through the compiler-owned incremental APIs; canonicalized dirty-document ordering; kept path, open-import, unsupported-edit, and non-sliding two-second TTL changes on full analysis; serialized cache updates to avoid duplicate concurrent compilation; and added fresh-report-equivalence plus strict fallback regressions and current IDE documentation.
- Batch 1112: Closed the gap between dimensionless-math coloring and executable semantics: made `sqrt`, `exp`, `ln`, `sin`, `cos`, `tan`, `asin`, `acos`, and `atan` produce compiler-owned `DimensionlessNumber [1]` bindings for direct, nested, and arithmetic scalar expressions; added exact arity, unresolved-argument, argument-dimension, and annotated-result diagnostics without misleading inferred metadata; preserved user-function shadowing; admitted valid fast, explicit, and `const` math edits to bounded scalar-suffix reanalysis; clarified generated signatures from generic `Number` to `DimensionlessNumber [1]`; and proved fresh-report equivalence, persistent-LSP reuse, UTF-16 ranges, typed hover/completion, and actual native runtime numeric materialization.
- Batch 1113: Replaced the editor-only/table-local `date(year, month, day)` gap with a compiler-owned Gregorian Date value contract: typed valid fast, explicit, `const`, and alias bindings; added exact arity, Int-argument, calendar-value, and annotated-result diagnostics while preserving user-function shadowing; validated runtime Args overrides; materialized ISO values in `typed_payload.temporal_values[]` and scalar object-store temporal links; reused those values for print output and table comparison; unified leap-year/month-length validation; and added compiler/runtime/LSP UTF-16, hover, completion, artifact, and documentation regressions.
- Batch 1114: Replaced quantity Args provenance-only strings with an end-to-end typed input path: preserved optional unit annotations and exact spans in the AST/semantic model; validated declared units; normalized compatible defaults and CLI overrides into each field's display unit, including affine temperatures and ratios; exposed numeric Args to native scalar arithmetic, formatting, uncertainty constructors, propagation parameters, and dynamic sample counts; revalidated resolved uncertainty constraints; added `display_unit` to result/review/report Args artifacts and standalone help; colored Args units as semantic unit tokens; enriched Outline details; and added compiler/runtime/LSP/schema/documentation regressions.
- Batch 1115: Extended bounded compiler reanalysis through an unchanged typed Args prefix: verified root Args block, field, resolved-value, type, unit, redaction, and span ownership; admitted registry quantity `args.<field>` aliases and arithmetic into changed fast/explicit/const scalar suffixes; preserved normalized CLI/default values without leaking pseudo-bindings into semantic vectors; routed persistent LSP and native IDE live checks through the same path; retained full analysis for edits inside Args or unsupported suffix forms; and added fresh report/review/bytecode, cache-selection, fallback, and TTL regressions.
- Batch 1116: Broadened within-document compiler reanalysis from an unchanged Args prefix to a changed root Args block: parsed the block line-by-line with absolute spans; rebuilt fields, units, defaults, and resolved values; replayed verified non-secret CLI overrides across display-unit changes; reanalyzed the complete dependent fast/explicit/`const` scalar suffix; patched Args, scalar, syntax, workflow, axis, cache, review, and bytecode state atomically; added Args-only, field-addition, invalid/default, redacted-CLI, stale-metadata, persistent-LSP cache-selection, and native-IDE hard-TTL regressions; and retained full analysis outside the strict imports + one Args block + scalar suffix shape.
- Batch 1117: Added the second strict multi-line compiler reanalysis path for unchanged supported imports plus one root pure registered scalar function and an optional dependent scalar suffix: reparsed function headers, signatures, units, fast locals, returns, and shifted lines at absolute spans; reanalyzed dependent fast/explicit/`const` declarations; patched function/scalar semantics, syntax, workflow, axis/cache, review, and bytecode state atomically; added a distinct persistent-LSP cache-selection counter and native-IDE reuse without sliding the hard TTL; proved fresh report/snapshot equality and strict invalid-return, side-effect, multiple-function, import, stale-metadata, and unsupported-shape fallbacks; and left schema/workflow block reanalysis for later.
- Batch 1118: Added the third strict multi-line compiler reanalysis path for unchanged supported imports plus one root schema and an optional scalar suffix: reparsed columns and nested constraints/missing blocks at absolute spans; rebuilt SchemaInfo and the matching expected/typed/hover/type/unit records; supported schema names, types, units, defaults, policies, additions/removals, schema-only documents, static imports, and line shifts; patched schema/scalar semantics, syntax, workflow, axis/cache, review, and bytecode state atomically; added a distinct persistent-LSP cache-selection counter and native-IDE reuse without sliding the hard TTL; proved fresh report/snapshot equality and strict invalid-policy, additional-schema, promotion, import, collision, stale-metadata, and unsupported-shape fallbacks; and left schema-dependent promotions and workflow block reanalysis for later.
- Batch 1119: Added the first strict native workflow-block compiler reanalysis path for one stable `sample lhs|random|grid` binding, its attached flat multi-line `with` options, and an optional independent scalar suffix: reparsed owner/options at absolute spans; reran count, seed, distribution-bound, quantity, and unit analysis; replaced exact inferred/typed/hover/type/unit, `SampleGenerationInfo`, and `WithBlockInfo` tails; patched syntax, workflow, axis/cache, review, and bytecode state atomically; added distinct persistent-LSP cache selection and native-IDE hard-TTL reuse; proved fresh report/snapshot equality plus method/count/seed/distribution/unit/line-count edits; rejected invalid counts, compatibility aliases, nested options, binding renames, additional workflow statements, member-dependent suffixes, prefix edits, and stale records; and retained schema-dependent promotions and general workflow-chain reanalysis for later.
- Batch 1120: Extended the strict native sampling-block reanalysis path through direct primitive sample-table metadata aliases: passed verified root `Table[Sample]` owners separately from the scalar environment; retyped `sample_count`, `parameter_count`, `row_hash_count`, `method`, `generation`, `seed`, `status`, `source_hash`, `case_id_column`, and `row_preview` aliases without admitting non-scalar workflow operands; preserved full fallback for members embedded in compound expressions and for downstream workflow statements; and proved complete fresh compiler report, persistent-LSP snapshot/cache-selection, and native-IDE hard-TTL equality with those aliases present.
- Batch 1121: Added `recheck_sampling_block_incrementally` as the editor-facing sampling API and extended strict sampling edits through an unchanged native workflow tail: located the exact old inferred/typed/hover/type/unit, `SampleGenerationInfo`, and `WithBlockInfo` records instead of truncating semantic vectors; preserved downstream native case-run, model, prediction, write, and database ownership; regenerated axis/cache/source identity; retained the narrow scalar-suffix API for compatibility; routed persistent LSP and native IDE caches through the integrated entry point; and proved complete fresh report/review/bytecode equality against workflow 02 plus editor cache selection. The tail-preserving path requires identical outside lines, block line and byte range, option keys, parameter names/order/kinds/units, and clean exact prior metadata; byte-shifting edits, parameter-contract changes, and changed workflow statements still use full analysis.
- Batch 1122: Removed the equal-byte-width restriction from unchanged native workflow-tail sampling reuse: introduced a checked root-source span rebaser that validates every old tail slice against the new source before applying positive or negative byte deltas; covered scalar parallel metadata, later sampling blocks, table transforms, case outputs, model arguments/features, print formatting, CSV exports, file/DB writes and reads, command clauses, and where/with blocks; retained full fallback for unsupported source-ranged network/process/system/uncertainty and other semantic families; and proved workflow 02 fresh report/review/bytecode equality for both expansion (`count = 8` to `count = 12`) and contraction (`seed = 42` to `seed = 7`), stale downstream-span rejection, persistent-LSP cache selection, and native-IDE hard-TTL reuse.
- Batch 1123: Extended unchanged native workflow-tail sampling reuse through token-free line-count edits inside the sampling block: compared the old and new tails from independent block boundaries; rebased checked root-source byte offsets, source lines, span lines, parallel semantic line fields, syntax line counts, review projections, and bytecode; retained full fallback for option/parameter-contract changes, static file-import ownership during line shifts, unsupported source-ranged tails, and changed outside lines; and proved workflow 02 fresh equality for blank-line insertion and removal plus persistent-LSP and native-IDE cache reuse with simultaneous byte/line movement.
- Batch 1124: Made VS Code live diagnostics health explicit instead of allowing a stopped or restarting editor process to look `clean`: added persistent client lifecycle notifications and last-error/restart state, showed starting/restarting/offline states in the EngLang Problems status bar while retaining saved-file diagnostics independence, exposed the same health in Tooling Status, added `EngLang: Restart Live Editor` for manual recovery, and covered status presentation plus crash/restart transitions in JavaScript and packaging gates.
- Batch 1125: Repaired and compacted the current usability backlog: restored the H1 as the first line, kept only the 25 preceding recent batches beside this entry, moved detailed Batch 857-1099 records into the historical archive, and placed priorities plus open candidates before implementation history so the current task surface is visible without scanning 117 KB of completed work.
- Batch 1126: Replaced the exposed model split seed's metadata-only behavior with an executable native partition: built train/test rows from complete materialized data, applied deterministic seeded shuffling when requested while preserving ordered behavior without a seed, trained regression and MLP paths from that exact partition, and hashed the selected training row indices and values. Added explicit `declared_seed`, `split_strategy`, and `split_seed` model members across compiler typing, runtime bindings, report/review/model-spec artifacts, LSP/VS Code completion metadata, workflow 02 output, tests, and docs; kept an MLP constructor's declared seed distinct as its weight-initialization seed; and retained zero Python/process execution.
- Batch 1127: Replaced model evaluation and multilayer prediction metadata shells with executable native behavior: `evaluate(model, split=...)` now rebuilds the requested held-out partition, invokes the trained predictor, and recomputes metrics/parity/residual evidence; `mlp(..., hidden=[...])` now trains every declared bounded hidden layer and retains its exact network for prediction tables instead of substituting linearized coefficients. Added separate evaluation source/data hashes, normal `ModelMetrics` member typing/completion/runtime access, model-review IDE evidence, artifact/schema/workflow contracts, explicit MLP local-sensitivity wording, and end-to-end zero-Python workflow gates.
- Batch 1128: Made native model outcomes inspectable without exposing runtime plumbing vocabulary: separated trained models, model cards, held-out evaluations, and prediction tables from the generic VS Code Symbols table; added a dedicated Model Results view with target units, train/held-out partitions, split strategy, distinct split/model seeds, metrics, and training/evaluation/model/prediction evidence hashes; aligned the native IDE Model Review badges, tables, statuses, and empty state to the same task-oriented language; removed raw provenance and deprecated `regression_table` wording; and strengthened renderer, inspector, IDE contract, documentation, and full editor regressions.
- Batch 1129: Replaced silently non-executable table filters with compiler-owned predicate plans: parsed nested parentheses, `not`, direct Boolean columns/literals, `and`/`or`, comparisons, and `is [not] none`; made the runtime execute that plan instead of reparsing condition strings; rejected unsupported conditions with an exact `E-TABLE-PREDICATE-UNSUPPORTED` source range instead of `metadata_only`; preserved ordinary `where` bindings; fixed promoted CSV `Bool`, `Date`, and `DateTime` cells being treated as numbers; added Boolean normalization plus Gregorian calendar diagnostics; and covered compiler plans, actual row selection, malformed conditions, logical words inside strings, typed materialization, and end-to-end result evidence.
- Batch 1130: Made executable table comparisons schema-aware instead of comparing display strings: rejected unresolved value expressions and incompatible String/Bool/numeric/temporal operands on exact source ranges; restricted Bool ordering to equality; resolved typed Args and native Date bindings; compared finite numeric values in canonical units; made missing cells fail every ordinary comparison; excluded invalid Date/DateTime cells; preserved resolved predicate evidence; and added compiler/runtime regressions for numeric spelling equality, unit conversion, Bool normalization, null semantics, Date bindings, temporal validity, and unsupported values.
- Batch 1131: Closed silent temporal-value failures at the Args and table boundaries: moved exact Gregorian Date and zoned second-precision DateTime parsing into one compiler-owned contract shared by runtime; normalized and rejected invalid Date/DateTime defaults and CLI overrides; rejected invalid quoted timestamps plus direct or bound `date(...)` values resolved from Int Args/bindings with `E-TABLE-PREDICATE-VALUE`; narrowed supported table type/value diagnostics to their exact RHS, including Unicode-correct LSP ranges; and added compiler, runtime, registry, and documentation coverage.
- Batch 1132: Replaced join pair metadata plus display-string equality with executable typed joined tables: preserved exact multiline/inline `on` expression spans and exact RHS schema diagnostics; accepted compatible numeric units and compared canonical values; normalized Bool and UTC-equivalent temporal keys; prevented missing/invalid cells from matching; materialized content-hashed joined object-store tables for downstream transforms; defined deterministic right-column collision names; duplicated remapped parse/conversion evidence correctly for many-to-many rows; and added compiler/runtime/LSP, fixture, registry, and documentation coverage.
- Batch 1133: Replaced global cross-table TimeSeries pair expansion with relation-scoped alignment evidence: retained executable `align`/`resample` outputs; emitted comparison-only records only for direct RMSE operand pairs without a matching explicit alignment; renamed the ambiguous `auto_pairwise` strategy to `rmse_comparison`; preserved the metric declaration line; moved component TimeSeries input lineage into structured solver `input_sources[]` records and native IDE rows instead of relying on unrelated alignment records; prevented unrelated weather, sampling, case, model, prediction, and DB columns from creating synthetic rows; reduced workflow 02 result/report artifacts by roughly one megabyte each; and added runtime, workflow, schema, golden, native IDE, VS Code, and documentation coverage.
- Batch 1134: Replaced the native prediction table's synthetic all-`1.0` confidence column with an executable `estimated_error` column populated from the model's actual held-out RMSE; labeled it with the target quantity/display unit and converted absolute predictions plus error deltas into the correct canonical unit; exposed traceable `error_estimate_column`, `error_estimate_method`, `error_estimate_value`, `error_estimate_unit`, and `evaluation_data_hash` records while retaining nullable confidence only for external manifests that genuinely provide it; renamed Table[Prediction] members and LSP/VS Code completion/highlighting to `error_estimate_*`; updated Workflow 02 typed SQLite readback, Runtime Review, native IDE Model Review, schemas, docs, and generated editor metadata; and added row-value, canonical-unit, SQLite, workflow, IDE, and external-compatibility regressions with zero external processes.
- Batch 1135: Replaced free-form schema constraint strings and runtime reparsing with compiler-owned `SchemaConstraintPlan` records; rejected unsupported forms, unknown columns, invalid target types, incompatible units, and reversed converted ranges on exact source spans; normalized explicit compatible thresholds into each column's display unit, including affine absolute-temperature and offset-free temperature-delta conversion, before native row checks; exposed structured execution fields in review JSON; colored constraint targets, operators, and units in VS Code; preserved explicit conversion-failure evidence for unregistered source units; and added compiler, runtime, LSP, artifact-schema, and documentation regressions.
- Batch 1136: Replaced expectation-suite metadata strings and runtime reparsing with compiler-owned typed execution plans and exact target/operator/unit spans; rejected unsupported forms, unknown columns, invalid target types, incompatible units, non-positive continuity steps, and reversed converted ranges; executed continuity, monotonicity, ranges, and bounds against actual promoted, filtered, selected, sorted, derived, or joined table columns with affine absolute-temperature and scale-only delta conversion; removed policy-result substitution; exposed structured expectation values in result/review artifacts; added a discoverable table-expectation completion snippet plus precise LSP/TextMate coloring and diagnostics; and added compiler, runtime, LSP, artifact-schema, workflow, and documentation regressions.
- Batch 1137: Replaced filter/select/sort transform row-index records and expectation-only table views with first-class native `RuntimeTable` outputs; preserved executed filter/sort row order and declared select-column order; remapped parse/conversion evidence; added deterministic content hashes; unified the compiler's materialized-table gate so `.rows`, standard-text and DB writes, model inputs, bytecode `LoadTable`, object-store inspection, and later transforms all accept filter/select/derive/sort/join outputs; preserved schemas through chained filters; removed the duplicate expectation materialization path; corrected stale join-only and planned-derive documentation; and added compiler, runtime model, SQLite, object-store, and standard-text regressions.
- Batch 1138: Replaced the single early table-transform pass with idempotent source-stage materialization after promoted/generated tables, each native case stage, and prediction tables; moved final table diagnostics, selections, and transform evidence after prediction outputs; made Workflow 02 filter completed case results before native model training and simulation-result persistence, then sort/project predictions before SQLite persistence; exposed all four late transform outputs as content-hashed object-store tables; and added runtime workflow regressions for actual rows, declared column order, model evaluation source, final transform status, DB source bindings, and zero external processes.
- Batch 1139: Replaced free-form schema missing-policy strings and row-index-only interpolation with compiler-owned `MissingPolicyPlan` records and exact column/method/option/duration/unit spans; rejected unsupported methods, unknown or non-numeric targets, invalid/non-positive/non-Duration `max_gap`, and `max_gap` without a DateTime index; executed contiguous-run interpolation from actual timestamp coordinates with full bounding-gap enforcement and no extrapolation; preserved invalid numeric cells and unfillable runs as row-level violations; synchronized display and canonical values plus missing counts; exposed normalized execution kind and typed duration metadata in review JSON; moved LSP coloring from line searches to exact spans; and added compiler, runtime, LSP, registry, workflow, artifact, and documentation regressions while retaining zero external processes in workflows 01/02/03.
- Batch 1140: Replaced the official class/object metadata shell with native immutable runtime values: materialized literal/default/nested-reference fields, preserved complete source values through copy-with, executed direct field access and zero-argument `self.<field>` methods, evaluated simple validations, and exposed deterministic object hashes plus actual values in the object store, result, Runtime Review, and native IDE. Added explicit class-object artifact schemas, compiler/runtime/IDE regressions, actual-value example output, and bounded support wording while retaining mutation, inheritance, argument methods, polymorphic dispatch, and simulation lowering as unsupported.
- Batch 1141: Promoted `eng.building` from a planned namespace marker to a source-backed native module: bundled executable `Construction`, `Zone`, `WeatherData`, and `Building` class declarations; made `use eng.building` load those definitions through the ordinary compiler/runtime class path; corrected the public `Construction.u_value` contract from whole-object `Conductance [W/K]` to area-normalized `ThermalTransmittance [W/m2/K]`; moved the module into public LSP/IDE/VS Code completion and native semantic coloring; updated the official example, class snippet, registry, diagnostics index, and module/class docs; and added compiler, runtime, and LSP regressions while retaining mutation, inheritance, polymorphism, and simulation adapters as unsupported.
- Batch 1142: Made source-backed standard-library navigation work outside the source checkout: resolved imported class constructors, fields, and zero-argument methods to their owned `.eng` declarations; selected class members from the receiver object's actual class instead of a same-named declaration; discovered stdlib sources beside portable binaries and above VSIX `bin`; added the complete 61 KB stdlib source tree to the VSIX; fixed `eng.building` module navigation; and added LSP plus package-layout regressions and install documentation.
- Batch 1143: Extended Find All References from static file imports to source-backed bundled standard-library top-level symbols: resolved compiler hover source ownership to the exact `.eng` declaration, searched open and saved workspace files from either a user-code use or the opened stdlib declaration, included declarations outside workspace roots, excluded unrelated same-name local classes, preserved bounded lazy analysis for ordinary static imports, and kept bundled stdlib uses plus declaration files explicitly read-only for prepareRename and rename. Added CLI, direct-declaration, declaration-filter, rename-safety, and source-layout regressions plus precise VS Code/LSP support wording; namespace and member references remain document scoped.
