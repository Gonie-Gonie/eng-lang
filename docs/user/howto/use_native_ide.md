# Native Tester IDE

The release ships `eng-ide.exe` as a portable native engineering review
cockpit. Rust remains the authoritative compiler/runtime backend, while the
frontend is static HTML/CSS/JS embedded into the executable.

The primary IDE experience is inspection of engineering meaning:

- variables
- quantities and units
- schemas and data-boundary failures
- TimeSeries axes, ranges, statistics, and plots
- metrics and validation results
- report/review artifacts
- provenance and side-effect artifacts

Solver, component graph, residual, and dependency panels are advanced
inspection panels. They support implementation and debugging, but they are not
the first IDE story.

## Portable User Flow

Download and extract the EngLang portable zip, then run:

```bat
eng-ide.exe
```

For a non-GUI smoke check:

```bat
eng-ide.exe --smoke
```

The smoke path checks that examples are discoverable, compiler completion
metadata is available, and core runtime artifacts can be inspected. It also
covers advanced solver/component inspector data for regression coverage.

The target user PC does not need Node, npm, Python, Rust, or Visual Studio Build
Tools after the portable package has been downloaded. On Windows, the GUI uses
the system WebView2 runtime.

## Development Flow

From the repository root:

```bat
.\dev.bat setup
.\dev.bat ide-check
.\dev.bat ide
```

`setup` installs the pinned local Rust/MinGW/Python tooling. The native IDE
frontend is static, so setup does not install Node/npm.

## Interface

Top toolbar
  Compact icon-backed Run, Check, Save, Save All, Report, and Plot actions,
  diagnostic counts, execution profile selection for `normal`, `safe`, and
  `repro`, output folder opening, and current status. Editing refreshes
  diagnostics after a short pause; Check forces an immediate refresh.

Workspace bar
  Shows the resolved workspace root, current file path, and Run Dir. Files
  inside the workspace open from the Explorer; outside `.eng` files can also be
  dropped onto the window for editing and running.

Left Explorer
  Dense collapsible workspace browser for `examples/`, `stdlib/`, and `docs/`,
  plus Open Editors. The compiler-backed Outline lists declarations and local
  symbols from the current unsaved buffer; filter by name, kind, or detail and
  select a row to jump to its exact source range. Ctrl+Shift+O focuses the
  Outline filter, and Enter opens its first result. Files open into editor tabs,
  and the active Run Dir is highlighted.

  Ctrl+T opens compiler-backed workspace symbol search. It searches `.eng`
  declarations across the workspace, prefers the current contents of every
  modified open EngLang tab over its saved file, and supports arrow-key
  selection, Enter navigation, and Escape. Opening a result preserves modified
  tabs and selects the compiler's exact UTF-16 source range.

Editor
  Multi-file tabs support switching and closing files. The editor keeps dirty
  state per tab and shows completion suggestions near the caret from current
  symbols, keywords, snippets, quantity kinds, units, and stdlib workflow
  module surfaces such as `eng.path`, `eng.io`, `eng.fs`, and `eng.process`.
  The base completion vocabulary comes from the same generated editor catalog
  used by the VS Code extension, with only larger native IDE snippets added on
  top. While the caret is inside a call, the editor shows the active typed
  parameter, overload position, and parameter documentation for local or
  statically imported user functions, zero-argument class-object methods, and
  callable built-ins such as `join(...)`, `date(...)`, `normal(...)`, and
  `sqrt(...)`.
  Scalar math help names its actual
  `DimensionlessNumber [1] -> DimensionlessNumber [1]` contract. Valid
  direct, nested, and arithmetic calls produce typed variable hover; wrong
  arity, unresolved or unitful arguments, and incompatible annotated results
  are underlined at the compiler-owned source range.
  Valid `date(year, month, day)` calls likewise produce Date hover and
  temporal coloring; wrong arity, non-Int arguments, invalid Gregorian dates,
  and incompatible annotations use exact compiler ranges.
  The request uses the current unsaved buffer and every other modified open
  EngLang tab, and a result is discarded if the caret or any participating
  buffer changes. Escape dismisses the popup. Command-style workflow verbs
  remain completion and diagnostic surfaces rather than fabricated function
  signatures. Checked files use role-aware colors for keywords, units,
  quantities, workflow operations, and review-risk highlighting. The Highlights
  inspector also lists compiler-inferred root, function-local, and `where`-local
  binding types and engineering units at their exact source locations. As the
  buffer changes,
  the editor keeps immediate shared syntax colors and automatically refreshes
  precise colors and Problems diagnostics from the unsaved buffer after a
  short typing pause. Live analysis resolves recursive static imports from
  every other modified open EngLang tab before disk, and discards a result if
  any participating tab changes during the check. Within a hard two-second
  validity window, call help and live checks share an exact analysis; edits to
  standalone comments or blank lines with unchanged token anchors and supported
  final scalar declarations use the compiler's bounded incremental recheck.
  That suffix path includes valid dimensionless scalar math in fast, explicit,
  and `const` declarations, plus registry quantity `args.<field>` values from
  an unchanged typed Args block. Args fields, units, resolved values, redaction,
  and source spans must remain consistent. When the file has only supported
  imports, one root Args block, and scalar declarations after it, changing an
  Args field, default, or unit reparses that block and rechecks every dependent
  scalar declaration without extending the two-second window. A strict document
  with exactly one root pure scalar function can likewise reparse a changed
  function name, scalar signature/unit, fast locals, return, and shifted lines,
  then recheck its dependent scalar declarations under the same original
  deadline. When the function's public name, parameter contracts, and return
  contract remain stable, function-body/local edits can also retain unchanged
  native workflow statements after the function. The compiler validates and
  moves supported downstream spans and line metadata before replacing the
  function metadata. Later root pure functions are reconstructed from complete
  headers, parameter contracts, ordered locals, inferred local types, returns,
  spans, and lines, then revalidated together. Later root top-level `const`
  declarations are likewise reanalyzed in source order. Their complete const,
  expected-type, typed-binding, hover, type-info, and unit-derivation records
  must match the prior report before the editor accepts rebuilt records at new
  positions. Later root schemas are also rebuilt as complete schema/column,
  typed constraint/missing-policy plan, and expected/typed/hover/type/unit
  column records. This supports unchanged schema tails after function, schema,
  or sampling edits, including a changed first schema before a later stable
  schema; ordered imported-schema prefixes remain untouched. A later root Args
  block is likewise rebuilt with complete field/type/unit/default/span and
  resolved-value records. Non-secret CLI overrides are reconstructed before the
  new records are accepted; changed Args text, stale default-backed values,
  secret CLI values, duplicate blocks or fields, and non-root ownership select
  full analysis. This includes unchanged native
  HTTP requests and downloads: their request binding, URL, and owner line metadata moves only
  after the old and new source slices match, and attached `with` options follow
  the same checked tail. Unchanged `copy`, `move`, `delete`, `mkdir`, and
  `run command` statements are handled similarly after their operation/path or
  binding/command spans and owner lines pass the same consistency checks. A
  strict document with one root schema can likewise reparse
  schema names, columns, types, units, defaults, constraints, missing policies,
  and shifted lines, rebuild column hover/type metadata, and recheck a following
  scalar suffix. When the schema name and complete column contract remain
  stable,
  constraint and missing-policy edits can also retain unchanged CSV/config
  promotions and supported later workflow statements after checked span/line
  movement. A native `sample lhs|random|grid` owner followed by one flat
  multi-line `with` block can likewise reparse method, count, seed,
  distribution, bound, unit, option-count, and line changes, rebuild the
  sampling metadata, and recheck independent scalar declarations plus direct
  primitive aliases of `sample_count`, `parameter_count`, `row_hash_count`,
  `method`, `generation`, `seed`, `status`, `source_hash`, `case_id_column`, and
  `row_preview`. The same sampling edit can retain unchanged native
  workflow statements after the block, including case, model, prediction,
  write, and DB metadata, when the block keeps its start line, option keys, and
  parameter names/order/kinds/units. Count, seed, method, and bound text may
  change width, and token-free blank/comment lines may be inserted or removed
  inside the block; supported downstream spans and line metadata are validated
  against the unchanged text and moved automatically. Sampling line movement
  can retain later uncertainty calculations only after every binding,
  expression, source, positional-argument, and named-argument span is checked.
  The compiler regenerates each complete uncertainty record from the moved
  typed environment, so changed text or stale method, unit, sample-count, and
  propagation metadata selects full analysis. Unchanged native `test` and
  `expect` blocks can also move after a supported edit. The editor reparses only
  their metadata and requires complete test/assert/golden and expectation
  ownership/plan/status equality before accepting the moved records; it does not
  reuse a prior runtime test result. Unchanged root class/object blocks can move
  as well, but only after complete class fields, defaults, validations, methods,
  object literals, copy-with fields, evaluated validations, and object
  typed/hover/type records reproduce from the old source and rebuild at the new
  positions. Unchanged root domain blocks can move only after complete generic,
  package/version, across/through variable, normalized unit/dimension, and
  conservation records reproduce from the old source and pass domain contract
  validation at their new positions. Root `states`, `inputs`, and `outputs` type
  blocks plus systems with scalar/generated boundaries, typed or direct vectors,
  linear operators, and physical equations can move after exact reconstruction.
  The check covers vector members/statuses, operator canonical/compatibility
  data, residual/IR and solver plans, and parallel type metadata. Root component
  templates, parameters, inputs, ports, local expressions/equations, constructor
  instances/arguments, connections, and complete assembly graph metadata can
  move under the same exact reconstruction rule. Function tails force the same
  old-report reconstruction even for same-width sampling edits; root const,
  root schema, and root Args tails force the same check. Root functions,
  schemas, or Args blocks with ambiguous source ownership,
  import-owned const/class/object/domain/state-space/component definitions,
  changed or stale function/const/schema/Args/component tails, and sampling line movement
  with static file imports use full analysis.
  Redacted CLI
  values, runtime-dependent or invalid defaults,
  invalid returns, side effects, policies or nested blocks, functions outside
  the verified later root-function tail, additional changed schemas or schemas
  outside the verified root tail, schema
  column-contract changes before workflow tails,
  changed function/schema/sampling workflow-tail text, function contract changes
  before a workflow tail, remaining unsupported source-ranged tail families, static-import
  function/schema/sampling line shifts,
  sampling parameter-contract edits, nested sampling options,
  changed sample members embedded in larger expressions, and unsupported
  expression shapes select a normal full analysis.
  A different selected file, modified import snapshot, broader syntax edit, or
  expired window receives a normal full analysis. Check and Run still force an
  immediate refresh. A fixed line-number gutter stays aligned with the editable
  and highlighted source while scrolling, updates as lines are added or
  removed, and widens automatically for long files. Ctrl+G or the clickable
  `L141:C444`-style location opens exact line/column navigation. The input accepts
  a 1-based line or `line:column`, validates it against the current buffer, and
  reveals long lines horizontally as well as vertically.
  Tab and Shift+Tab indent or outdent the current line or selected block,
  Ctrl+S saves the active buffer, and Ctrl+/ toggles `#` line comments.
  Find in the toolbar or Ctrl+F searches the current buffer, preloading a
  single-line selection when available. Enter, Shift+Enter, F3, and Shift+F3
  move through matches with wraparound; Match Case narrows the results and
  Escape closes the search bar. Enter in the editor preserves block
  indentation. F12, Ctrl+click, or Definition in the checked-token meta bar
  jumps to the compiler-resolved definition using the current unsaved buffer
  and every other modified open EngLang tab in the workspace. Definitions in
  the current file, static imports, and bundled stdlib modules open at their
  exact UTF-16 source range; changed imports and declarations are resolved from
  open text before disk, and an already-open dirty target tab is reused without
  reloading it. If any participating tab changes during lookup, navigation is
  cancelled before a file is opened. Shift+F12 or References keeps
  compiler-recognized read/write highlights in the current buffer and lists
  openable workspace locations whose static file-import chain resolves to the
  same declaration. Unrelated same-name symbols, comments, plain strings,
  literals, units, and same-named locals in other function scopes are excluded.
  References pass every modified open EngLang tab in the workspace to the
  compiler, so changed declarations and imports are resolved from open text
  before disk. F2 or Rename uses the same snapshot to prepare the symbol and
  apply verified edits for its static-import identity. Every affected file and
  UTF-16 range is validated before any buffer changes; modified target tabs are
  edited in memory and all affected files remain open and modified until Save
  or Save All. If any participating tab changes during the request, the whole
  result is discarded. Built-ins, members, reserved names, conflicts,
  incomplete semantic coverage, overlapping edits, stale source ranges, and
  cross-file edits outside the current workspace are rejected. The `{}`, `[]`, `()`, and `"`
  auto-close or wrap selections. Typing `}` on an
  indented blank line aligns the brace with its block, and Backspace removes an
  empty pair. Format applies the same compiler-owned formatter used by VS Code
  and keeps the buffer dirty until you save or run. Opening a path that already
  has a tab reuses that tab without reading the file again, so explorer and path
  navigation cannot replace an unsaved buffer. Save, Save All, close-with-save,
  toolbar Run, and terminal `run` compare their targets with the disk content
  last opened or successfully saved. Writes are limited to existing files inside
  the workspace. Run preflights every open workspace tab in one batch, writes
  only changed buffers, and then executes the current file. This keeps dirty
  EngLang imports and opened data files consistent with the source reviewed in
  the editor; unrelated external tabs are not written. If Git, a formatter, or
  another tool changed any Save All or Run target, the full batch stops before
  any file is written and runtime does not start. Every affected tab remains
  modified. Choose Discard when closing a conflicted tab and reopen it to load
  the disk version, then reapply the intended edit. Runtime analysis is applied
  only while the complete saved tab snapshot remains current. The editor meta
  bar shows a clickable file/symbol breadcrumb for the caret's checked scope,
  plus the current line, column, bracket match location, highlight category,
  and quantity/unit detail. When the caret touches a bracket, both endpoints
  are highlighted directly in the source; an unmatched bracket is marked red.
  Brackets in comments and plain string text are ignored, while format-string
  interpolation braces remain matchable. Symbol breadcrumbs disappear while
  analysis is stale, so they cannot navigate by an older buffer shape. Closing a
  dirty tab offers Save, Discard, and Cancel. Closing the IDE with dirty tabs
  offers Save All, Discard All, and Cancel. The toolbar Save All action persists
  every modified tab without closing the IDE. Each open tab retains its caret,
  selection, and horizontal/vertical editor position across tab switches and
  inspector rerenders. When the caret is between
  checked tokens, it names the nearest highlight on the same line.
  Checked-token actions can jump directly to related sidebar panels such as
  Schema, Time, Uncertainty, Checks, Effects, Network, Model, DB, Units, or
  Variables.
  Hover titles and the Highlight panel use role and status labels such as
  Model field, DB connection field, or Domain compatible instead of
  internal metadata ids.

Right Sidebar
  Variables, Units, Schema, Time, Tables, Reads, Plot, Review, Highlight,
  Quality, Uncertainty, Checks, Effects, Artifacts, and Run tabs are the primary
  review path. After a successful run, source symbols, runtime variables, Args
  values, schema summaries, unit conversions, TimeSeries ranges/statistics,
  metrics, validations, time alignments, artifact paths, and JSON artifact
  outlines are summarized in tables. The Highlight tab shows whether
  analysis is current, in progress, or unavailable, plus filtered counts,
  color-coded domain coverage, highlight categories, source ranges, and
  per-highlight copy actions from the latest buffer analysis. It also lists
  semantic references requested from the caret, reports reference/file counts,
  and lets each current-file read/write or workspace location open at its exact
  source range. After execution, the Review tab displays resolved Args,
  scalar/TimeSeries values, schema and table row counts, calculation/output
  results, validation outcomes, and runtime statuses from the normalized
  ReviewDocument. Its Semantic Diff section accepts a full
  `review.json` or bare `review_document` baseline, shows changed
  section hashes and item rows, and recomputes after each later run. The Network
  tab summarizes network boundaries, network events, cache events, hashes, and
  cache keys for workflows that use `eng.net` or `eng.cache`. Uncertain scalar
  bindings also appear in the variable view with their representation and
  summary values. The Uncertainty tab separates scalar runtime values and
  actual TimeSeries propagated results from static TimeSeries plans. It also
  lists sensor declarations, policy settings, propagation assumptions,
  warnings, execution statuses, and source-line links. The Checks tab keeps
  metrics, validation outcomes, failure counts, and time alignment together;
  solver-specific tables are not mixed into that routine review path.

Advanced panels
  Modules, Workflow, Objects, System, Assembly, Kernel, Case, Model, and DB
  panels expose implementation evidence for native workflows and scoped
  simulation paths. The System panel presents solver results, state-space
  operators, and equation dependencies; selecting system, state-space, or
  solver-colored checked code offers a direct jump to it. The Workflow panel
  shows run graph counts, process-results status, zero external process evidence,
  and graph hashes after a run. Component and DAE TimeSeries input bindings
  appear as `target <- source` rows in the Assembly table and the TimeSeries
  Solver Results table. The Model panel shows detailed model cards and
  prediction manifests together with normalized ReviewDocument model, metric,
  card, and prediction results. It labels those rows as trained models,
  held-out evaluations, model cards, or prediction tables; distinguishes the
  data-partition seed from an MLP model-initialization seed; and displays
  model runs and results with training, evaluation, model, and prediction
  evidence hashes. These
  panels should be read as review artifacts and regression coverage, not as
  proof of a broad solver platform.

Bottom Panel
  Problems and Terminal tabs. Problems can be filtered by severity, diagnostic
  code, free text, or line; clicking a row jumps to its source line. F8 and
  Shift+F8, or the Previous/Next arrow controls, cycle through the currently
  filtered diagnostics in source order, wrap at the file boundaries, and select
  the exact checked range. Navigation waits for current-buffer analysis rather
  than using stale ranges. Quick Fix...
  on a row, Quick Fix at cursor, or Ctrl+. requests compiler-provided repairs
  for the exact diagnostic from the current unsaved buffer. A single repair is
  applied immediately; multiple repairs open a choice dialog. The IDE accepts
  only bounded, non-overlapping UTF-16 edits for the current file, rejects stale
  buffers or other-file edits, and leaves the repaired buffer modified until
  Save or Save All. Copy at cursor copies the current or nearest same-line
  diagnostic, the row Copy action copies that diagnostic, and Copy visible
  copies the current filtered list with file, line, column, range, source line,
  severity, code, message, and help text for sharing or issue notes.
  The Terminal uses an EngLang prompt, supports `clear`, `reset`, `check`,
  `run`, and one-line top-level commands. Terminal history is append-only
  during normal use, so diagnostics and prior output do not disappear when the
  next command runs. `cd <dir>` changes the terminal Run Dir without changing
  the open file.

Reports and artifacts remain runtime objects by default. The Report toolbar
button, Output toolbar button, Plot tab artifact button, and artifact-path rows
save/open artifacts on demand after a successful run. This keeps the IDE
focused on code, terminal output, variables, diagnostics, and plot viewing while
still making `review.json`, `report_spec.json`, `output_manifest.json`,
`run_log.json`, `process_results.json`, `test_results.json`, PlotSpec, and
plot manifest outlines inspectable, including `output_manifest.json`
`artifact_registry` sections.

## Recommended Smoke Files

Recommended first user-test examples:

```text
examples/official/01_csv_plot/main.eng
examples/official/09_command_where_with/main.eng
examples/official/16_test_assert_golden/main.eng
```

Recommended advanced/internal inspection examples:

```text
examples/internal/17_measured_vs_simulated/main.eng
examples/internal/04_uncertainty_core/main.eng
examples/internal/05_data_driven_modeling/main.eng
examples/internal/06_domain_port/main.eng
```

Solver-heavy smoke paths under `examples/advanced_solver` are useful for
implementation coverage, but they are not first-user walkthroughs.

## Roadmap Order

1. TimeSeries, schema, unit, report, and review panels.
2. Side-effect and provenance panels.
3. Scoped system simulation result inspection.
4. Component graph, residual, dependency, and solver internals.
5. Editor parity and long-running editor integration.

## VS Code Extension

The release zip also contains a VS Code extension:

```text
tools/englang-vscode-<version>.vsix
```

From a source checkout, build and install the local VSIX with:

```bat
.\dev.bat vscode-install
```

Run `.\dev.bat vscode-status` to check the built VSIX path, installed EngLang extension folders, running VS Code processes, Package freshness and Install freshness results, and whether reinstall is currently blocked.
Use `.\dev.bat vscode-package` to only write
`dist\local-vscode\tools\englang-vscode-<version>.vsix` and install it through
VS Code's `Extensions: Install from VSIX...` command. Close all VS Code windows before reinstalling EngLang;
an open VS Code window can keep the existing extension folder locked, and
`.\dev.bat vscode-install` checks for that before starting the release build.
When a built VSIX already exists, the preflight error includes its path for
manual installation after closing or reloading VS Code. The wrapper runs the VS
Code CLI with an ignored temporary user-data directory for CLI logs while
installing into the normal user extension directory.

After installing, run `EngLang: Show Tooling Status` in VS Code to open a
summary-first JSON status view with the extension version, selected check/run
and live editor tool paths, configured-path/source status, diagnostics mode,
saved-file/live Problems diagnostics toggles, and role-aware highlighting setting.

The VS Code extension defaults to quieter file checks for the Problems panel.
Run `EngLang: Switch Diagnostics Mode...` and choose `live`, or set
`"englang.diagnosticsMode": "live"`, to update Problems while typing from the
current unsaved buffer. The mode switch command refreshes the active EngLang
editor immediately; switching back to `file` clears stale live Problems for an
unsaved active buffer until the file is saved. Direct settings changes to
diagnostics mode or Problems settings also refresh or clear the active EngLang editor.

The extension shares the same checked-code diagnostics, hover, completion, and
role-aware highlighting data as the native IDE. Unannotated root bindings,
function locals, and `where` locals receive compiler-owned type and unit hints
after their names; set
`"englang.inlayHints.enabled": false` to hide them. It also shows typed parameter
help while entering local or statically imported user-function calls,
zero-argument class-object method calls, and built-in calls such as
`join(...)`, `date(...)`, `normal(...)`, `duration_above(...)`, and
`sqrt(...)`.
Built-in help comes from compiler-owned module contracts and includes overloads,
optional parameters, return types, and declared return units. Scalar math uses
the explicit `DimensionlessNumber [1]` parameter and return contract rather
than a generic `Number` label, and valid results appear in hover and
completion metadata. Live diagnostics,
hover, completion, call signature help, go-to-definition, Find All References, rename preparation,
and rename pass the current file plus every modified open EngLang file in the
workspace to the compiler. Recursive static imports use open text before disk,
and results are discarded if the participating document set, dirty state, or
version changes. Problems, role-aware colors, and review decorations in other
open editors refresh after a modified import changes or closes. Saving an open
import also refreshes its open dependents. When Git, a formatter, or another
tool creates, changes, or deletes a closed workspace `.eng` import, VS Code
refreshes those dependents automatically; generated `build`, `target`, and
`dist` trees are ignored. Saved workspace files are added when their static
file-import chain resolves the symbol to the same declaration;
unrelated same-name symbols are excluded. Rename rejects the whole operation
when a participating buffer changes, any affected file has incomplete semantic
coverage, or a conflict is found. Local variables and parameters remain
current-file operations, while built-ins and members are not renameable. The
extension is useful when you prefer VS Code,
while `eng-ide.exe` remains the primary no-install review path for the current
release.
