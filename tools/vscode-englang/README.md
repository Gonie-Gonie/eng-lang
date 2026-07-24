# EngLang VS Code Extension

This extension provides VS Code support for EngLang editing and local workflow
checks. It intentionally uses the shipped EngLang executables instead of
embedding compiler logic in JavaScript.

## Features

- `.eng` language registration and syntax highlighting for workflow keywords,
  schema/types, units, built-in functions, with-block options, and literals
- stable file diagnostics from the EngLang CLI checker, with code links,
  token-precise ranges, option-value underlines, and legacy/deprecated tags in VS Code Problems
- optional live editor diagnostics, hover, completion, typed call signature
  help, document/workspace symbols, semantic same-symbol highlights, and
  folding from the current unsaved buffer plus every modified open EngLang
  import in the workspace
- one persistent `eng-lsp --stdio` session with incremental UTF-16 document
  sync, versioned live diagnostics, cancellable editor requests, and direct
  protocol semantic tokens
- exact-source plus conservative token-free-trivia compiler report reuse across
  completion, diagnostics, hover, semantic tokens, navigation, and review
  decorations, with lazy snapshot projection and recursive open-import invalidation
- strict token-changing partial parse/semantic recheck for final scalar
  declaration suffixes containing fast, explicit, and pure scalar `const`
  declarations; clean scalar documents may retain supported module or static
  imports, while an unchanged richer prefix such as a pure scalar helper and
  `print` can be retained only when the prior report proves exact suffix
  ownership; rich static imports are limited to source-owned schemas, constants,
  functions, domains, and class definitions; the suffix supports literals,
  backward aliases, pure registered-unit arithmetic, and dimension-valid
  preserved scalar function calls, plus coordinated edits, additions/removals,
  standalone trivia changes, and line-ending shifts, with full-analysis
  fallback for edits in the richer prefix and unsupported tails
- separate strict multi-line rechecks for one root Args block, pure scalar
  function, or schema plus a following scalar declaration suffix, including
  field/default/unit, function signature/unit/local/line-count, or schema
  column/constraint/missing-policy changes; stable-contract function body edits
  and stable-column schema policy edits can also retain a verified unchanged
  native workflow tail, including CSV/config promotions and native HTTP
  request/download, file-operation/process-run boundaries, and fully
  revalidated uncertainty, native test/expectation records, and rebuilt
  root `const` plus expected/typed/hover/type/unit records, complete root schema/
  column/constraint/missing-policy records, complete root Args field/default/
  resolved-value records, class/class-object, root-domain, standalone
  state-space type, plus pure root-system, complete state-space vector/operator,
  and root component template/instance/connection/assembly metadata
- quote/escape-aware call and workflow-option diagnostics, so commas, semicolons,
  parentheses, and arithmetic symbols inside strings do not become arguments,
  process `env` entries, or scalar operators
- debounced diagnostics for unsaved buffers after a short typing pause,
  including open dependent EngLang files when an imported buffer changes
- debounced role-aware color refresh and stale decoration clearing across open
  editors when a modified EngLang import changes or closes
- automatic dependent Problems and color refresh when an open import is saved
  or a closed workspace `.eng` import is created, changed, or deleted by Git,
  formatters, or other disk tools; generated trees are ignored
- a clickable EngLang Problems status bar item showing file/live mode,
  current error/warning/info/hint counts, live editor startup/restart/offline
  health, and a Tooling Status shortcut
- role-aware highlighting for unsaved buffers, covering roles such as
  variables, parameters, properties, built-in workflow helpers, module
  namespaces, quantities, units, reports, validations, and side-effect/external
  workflow boundaries
- compiler-owned built-in coloring, `DimensionlessNumber [1]` signatures,
  typed result hover/completion, and exact argument/result diagnostics for
  dimensionless scalar math functions, plus solver-role coloring for component
  `predictor(...)` and call-style `predict(...)` without repainting
  command-style model prediction
- compiler-aligned external-value helpers: `url(...)` and non-secret
  `env(...)` are typed executable built-ins, malformed calls use exact
  constructor diagnostics in bindings and Args defaults, and completion
  wording distinguishes `env` from redacted `secret env`
- packaged role-coloring metadata so themes can color EngLang code
  consistently without custom rules
- optional `EngLang Dark` and `EngLang Light` color themes with explicit
  semantic colors for every EngLang semantic selector contributed by the
  extension
- subtle review-risk line and overview-ruler markers for high and medium risks,
  with a gutter warning icon reserved for high-risk side effects
- highlight-token inspection command for checking how the current file is
  colored
- Problems-at-cursor inspection command, available from the Command Palette or
  `.eng` editor context menu, for checking the diagnostic source, code,
  severity, and exact range under the caret
- hover from compiler review metadata
- compiler-inferred type and engineering-unit inlay hints after unannotated
  root, function-local, and `where`-local bindings, with an
  `englang.inlayHints.enabled` toggle
- position-aware completion from compiler/editor metadata
- compiler-derived signature help while typing local or statically imported
  user-function calls, zero-argument class-object method calls, and structured
  built-in calls; module-owned overloads, optional parameters, return types,
  return units, exact dimensionless-math parameter/return types, and valid
  `p1` through `p100` calls use the same catalog as generated completion
  metadata, while nested and multiline calls select the active parameter using
  UTF-16 editor positions
- owner-aware `run_case` completion and highlighting for `scheduler`, `workers`,
  sequential/parallel policy values, and CaseRunResult runner/worker/lifecycle
  fields
- compiler-backed go-to-definition for current-file, static-import, and
  source-backed standard-library symbols, preferring every modified open
  EngLang buffer over disk and resolving bundled class members to their owning
  declarations
- safe current-file semantic rename plus unsaved-aware, static-import-aware
  workspace rename for importable declarations and verified references
- compiler-backed same-symbol read/write highlighting in the current file, excluding
  strings, comments, literals, units, and same-named locals in other function scopes
- standard Find All References results for compiler-resolved occurrences in the
  current unsaved file and workspace files that resolve the same static-import
  or source-backed bundled standard-library declaration, with declaration
  inclusion controlled by VS Code and bundled sources kept read-only
- workspace symbol search across `.eng` files in the open workspace, preferring
  every modified open EngLang buffer over its saved file
- compiler-owned snippets from generated editor metadata, plus non-overlapping static snippets from `snippets/eng.json`
- quick fixes for `:=`, boolean `==`, stale `struct Args`, removable `script` wrapper
  migration diagnostics, ambiguous unit-to-quantity annotations, safe
  missing-unit suffix fixes for unit arithmetic diagnostics, unterminated/empty string
  interpolation closures, unresolved interpolation literal conversions, interpolation display-unit removals, command target
  parenthesizing, unknown stdlib module replacements, planned/internal stdlib
  import removal, schema column annotation migrations, required file-mutation
  `with` options, invalid network URL/body-method/retry/timeout/body-size policies,
  legacy network `fixture` option aliases that should be rewritten to
  `offline_response`, legacy response `.hash`/`.status` aliases,
  direct `read json` field-access promotion edits,
  HeatRate TimeSeries sum-to-integrate repairs,
  statement-only binding prefix removals for report, validation, side-effect,
  block/header, import/use/connect/return, and workflow-option diagnostics,
  process binding conflicts and command/env/cwd values, pinned
  response SHA-256 mismatches, sampling count/seed/range-unit values, missing repro-profile
  sampling seeds, simulation/solver option value repairs and missing-option
  insertion into attached or new `with` blocks, model source-chain
  starter-code repairs, model option value repairs for invalid test splits, seeds, hidden layers, and epochs,
  unsupported regression algorithm repairs, unsupported command-style call conversions,
  legacy `select_first_row` migration edits, compatibility-only
  `regression_table(...)`/`train_regression(...)` migration to the preferred
  `train regression` form,
  uncertainty constructor argument repairs, direct uncertainty comparison repairs,
  uncertainty propagation option/seed repairs, uncertainty source
  definition/conversion repairs, and golden test-block/expected path wrappers.
  Quick fixes come from `eng-lsp` using the current unsaved buffer. The extension
  accepts only complete edits for the matching current-file diagnostic and does
  not duplicate compiler repair rules in JavaScript.
- quick fixes for simple same-block `where` local ordering mistakes where a
  later local definition can be moved before its first use
- quick fixes for simple escaped `where` locals where a reused local binding
  can be promoted to a top-level binding
- commands to check, run the current file or a bundled example with saved
  artifacts, open a current-file review panel, open current-file review data,
  open the latest generated report, and inspect last-run review data, result
  data, report data, generated output lists, run logs, run graphs, reproducibility locks,
  process results, cache records, test results, plot data, plot output
  lists, and plot SVGs
- `EngLang: Switch Diagnostics Mode...` for choosing quieter saved-file checks
  or live unsaved-buffer checks from the Command Palette
- `EngLang: Restart Live Editor` for recovering live Problems, checked-code
  colors, hover, completion, navigation, and quick fixes after a tool failure
- `EngLang: Refresh Problems` for rerunning the active-file linter from the
  Command Palette or `.eng` editor context menu
- `EngLang: Copy Problem at Cursor` for copying the current or nearest same-line
  diagnostic details without opening a separate inspector view
- `EngLang: Copy Highlight Token at Cursor` for copying the current or nearest
  same-line role-aware highlight token details without opening a separate inspector view
- `EngLang: Show Tooling Status` for inspecting a summary-first JSON status view
  with the active check/run and live editor tool paths, configured-path/source labels,
  diagnostics mode, the `eng/file` or `eng/live` Problems source label,
  current-file Problems counts and range status, cursor diagnostic inspection and
  copy commands, Problems diagnostics toggles, the first-pass plus role-aware
  highlighting model, highlight inspection and copy commands, highlight coverage
  summary, theme fallback scope-map coverage, native workflow source/docs and per-workflow native primitive evidence, latest
  zero-process artifact evidence, local VSIX package freshness, install
  freshness, install preflight guidance, and extension version
- `EngLang: Switch Execution Profile...` for choosing the `normal`, `safe`, or
  `repro` profile used by `EngLang: Run Current File`

## Install From Portable Package

1. Extract the EngLang portable zip.
2. In VS Code, run `Extensions: Install from VSIX...`.
3. Select `tools/englang-vscode-<version>.vsix` from the extracted
   EngLang folder.
4. Open the extracted folder or any EngLang project folder.
5. Open a `.eng` file and run `EngLang: Check Current File`.

The packaged VSIX contains the EngLang command-line and editor tooling plus the
source-visible standard library used by module and class definition navigation,
so no Rust setup is required for diagnostics or live editor checks. The default
diagnostics mode uses stable file checks. In Settings, switch EngLang diagnostics
to live editor checks, or run `EngLang: Switch Diagnostics Mode...`, to update
Problems while typing. In `settings.json`, set:

```json
{
  "englang.diagnosticsMode": "live",
  "englang.liveDiagnosticsDelayMs": 350,
  "englang.inlayHints.enabled": true
}
```

## Install From Source

To build and install the extension from the current checkout:

```bat
.\dev.bat vscode-install
```

This builds a release `eng.exe` and `eng-lsp.exe`, packages
`dist\local-vscode\tools\englang-vscode-<version>.vsix`, and installs it with
the VS Code `code` CLI. Run `.\dev.bat vscode-status` first to see the built
VSIX path, installed EngLang extension folders, running VS Code processes,
Package freshness and Install freshness results, and whether reinstall is currently blocked. Close all VS Code windows before reinstalling EngLang;
VS Code can lock the existing extension folder while it is running, so
`vscode-install` checks for that before starting the release build. If a built
VSIX already exists, the preflight error includes its path so you can install it
manually after closing or reloading VS Code. The wrapper runs the CLI with an
ignored temporary user-data directory for VS Code CLI logs while installing into
the normal user extension directory. Reload VS Code after installation. The VSIX
remains available at the generated `dist\local-vscode\tools` path.

To build the VSIX without installing it:

```bat
.\dev.bat vscode-package
```

For focused extension validation without creating a VSIX, use:

```bat
.\dev.bat vscode-smoke
.\dev.bat vscode-test
```

`vscode-smoke` checks generated grammar/editor metadata plus the extension
JavaScript contract and smoke programs, including fake saved-file `eng.exe`
success, malformed-output, and stale-result diagnostics cases. `vscode-test`
additionally builds the debug `eng-lsp` and checks full semantic fallback
coverage across the example and grammar-fixture snapshots. Packaging retains
the same checks against the release binary before it writes the VSIX.

For the bounded real-editor fixtures and inspected Light/Dark/native IDE
baselines, run:

```bat
.\dev.bat editor-visual-check
```

The fixtures live under `tools\editor-acceptance`. This focused gate verifies
that VS Code and the native IDE use identical clean source/data, checks semantic
token and intentional diagnostic coverage, and protects the recorded PNG
dimensions and hashes. The accompanying README documents the manual full-window
capture procedure. After capturing, run
`.\dev.bat editor-visual-compare <capture-dir>` to produce thresholded RGB
comparison results and diff PNGs. CI exercises the comparison engine but does
not launch VS Code or the native IDE.

If the `code` CLI is not on PATH, run `Extensions: Install from VSIX...` in VS
Code and select the generated VSIX. For extension-host development instead of
local installation, open `tools\vscode-englang` in VS Code and launch the
extension development host. After installing, run `EngLang: Show Tooling
Status` to confirm the summary, bundled check/run tool and live editor tool
paths, configured-path/source labels, the current diagnostics mode, the `eng/file` or
`eng/live` Problems source label, current-file Problems counts, source counts,
range status, per-feature live editor routing, current-file highlight token and
overlap status, theme fallback scope-map coverage for role-aware highlighting, and the
local VSIX package/install freshness block when the active workspace is an
EngLang source checkout. If you run directly from source without packaging, set:

```text
englang.runtimePath = C:\path\to\eng.exe
englang.lspPath = C:\path\to\eng-lsp.exe
```

## Current Scope

The extension is a local editor client for the bundled EngLang tooling. It keeps
one `eng-lsp --stdio` process running, synchronizes every open EngLang document,
and uses standard LSP requests for live Problems, hover, completion, document
symbols, workspace symbols, folding, inferred type/unit hints, semantic tokens, same-symbol highlights,
source-backed standard-library and static-import definition, formatting,
static-import-aware references, semantic rename, and
quick fixes. The extension-only `englang/snapshot` request carries review and
decoration metadata over the same session. Short-lived compiler endpoints remain
only as a compatibility fallback for an older or unavailable configured server.
For an unchanged open source, the server reuses one compiler report and builds
the shared editor snapshot only when a snapshot-backed feature first needs it.
For a changed source, it can also retarget the prior report when the complete
token stream and absolute spans are unchanged and every token-bearing line is
byte-identical. This narrow path covers edits to comment-only and blank lines;
the source-dependent snapshot is rebuilt lazily. A separate strict compiler
path can recheck a final suffix of top-level fast scalar bindings, registered
explicit scalar declarations, and pure top-level scalar `const` declarations.
In scalar-only documents, unchanged supported `use/import eng.*` module
declarations or static imports whose recursively imported definitions are only
pure registered scalar constants and functions may remain before the affected
suffix. A clean report may also retain an unchanged richer prefix when every
old and new suffix result is a registered scalar and the prior report proves
independent semantic-vector tails plus reproducible cache and axis metadata.
The preserved prefix may include file or directory paths, TimeSeries values,
cached process or data boundaries, a pure scalar `fn` helper, `print`, and an
unchanged typed root Args block. After the compiler verifies each Args field's
type, unit, and source-span ownership and confirms its resolved-value/redaction
metadata agrees, registry quantity `args.<field>` values may feed direct aliases
or arithmetic in the changed scalar suffix. A separate strict changed-block
path accepts unchanged supported imports, one root Args block, and only scalar
declarations after it. It reparses changed Args fields/defaults/units with
absolute spans, rebuilds resolved values, and reanalyzes the complete scalar
suffix. Verified non-secret CLI overrides are replayed across compatible unit
changes; redacted CLI values and runtime-dependent or invalid defaults select
full analysis.
A second integrated changed-block entry point,
`recheck_function_block_incrementally`, accepts unchanged supported imports and
exactly one root brace-delimited pure scalar function. Its compatibility path
reanalyzes a following scalar declaration suffix and supports function renames,
scalar parameter/return type and unit changes, fast local additions/removals,
function-only documents, and line shifts. When the public function name,
parameter contracts, and return contract remain stable, it can instead retain
an unchanged native workflow tail. Function-body/local edits may change width
or line count; supported downstream root-source spans and line metadata are
validated against unchanged text and rebased before reuse. Later root pure
functions are reconstructed from complete parser-owned headers, parameter
contracts, ordered locals, inferred local types, returns, spans, and lines,
then revalidated together. A changed stable-contract function can therefore
retain later unchanged functions without trusting shifted metadata. Unchanged
root top-level `const` tails are semantically rebuilt in source order with their
complete `ConstInfo`, expected-type, typed-binding, hover, type-info, and
unit-derivation records. Changed const text, stale primary or parallel records,
and reports containing import-owned const metadata select full analysis.
Later root schemas are likewise regenerated with complete column/default data,
typed constraint and missing-policy execution plans, and exact expected, typed,
hover, type, and unit records for every column. A changed stable-contract schema
can retain a later unchanged schema, and ordered imported-schema prefixes remain
untouched. Changed tail text, stale plans or parallel records, duplicate schema
names, and ambiguous root ownership select full analysis. Later root Args
blocks are regenerated with complete field/type/unit/default/span records and
resolved values. Non-secret CLI overrides are reconstructed from the verified
prior report; changed Args text, stale default-backed values, secret CLI
values, duplicate blocks or fields, and non-root ownership select full
analysis. Unchanged
native HTTP request binding/URL spans and download URL/owner lines are included, with
attached `with` and dependency metadata; unspanned query/header values and
download targets remain eligible only while every outside line is byte-exact.
Native `copy`/`move`/`delete`/`mkdir` operations and `run command` records are
  also retained only after their operation/path or binding/command spans, owner
  lines, optional-span structure, and attached options pass the same checks.
  Unchanged uncertainty records validate and rebase every binding, expression,
  source, positional-argument, and named-argument span, then regenerate the
  complete `UncertaintyInfo` from the rebased typed environment. Unspanned
  method, quantity/unit, sample-count, and propagation fields must match exactly.
  Native test and expectation tails are rebuilt from parser-owned records rather
  than span-shifted blindly. Complete test/assert/golden ownership, golden
  expected paths, expectation suite bindings, typed plans, spans, and statuses
  must reproduce from the old source before records at new positions are used.
  Native root class and class-object tails are reconstructed under the same
  strict contract. Complete field/default/validation/method records, literal and
  copy-with object fields, evaluated validations, and each object's exact
  typed/hover/type records must reproduce before new-position records are used.
  Native root domain tails follow the same strict reconstruction rule for names,
  generic parameters, package/version values, across/through variables,
  normalized units/dimensions, conservation records, spans, lines, and
  statuses. Domain contracts are revalidated after rebuilding. Import-owned
  class/object/domain tails retain full analysis. Root
  `states`/`inputs`/`outputs` type declarations and systems can also be
  reconstructed after exact source comparison. The contract covers scalar and
  generated boundaries, typed/direct vectors and their members/statuses, linear
  operator endpoints/shapes/canonical matrices/compatibility, physical
  equations, residuals, equation IR, solver plans, and unique parallel
  expected/typed/hover/type/unit records. Import-owned state-space definitions
  and systems with component metadata retain full analysis.
Invalid returns,
side effects, functions outside the verified later root-function tail, changed
imports or tail text, contract changes before a workflow tail, stale ownership, unsupported source-ranged tail
families, and unsupported shapes select full analysis.
A third integrated changed-block entry point,
`recheck_schema_block_incrementally`, accepts unchanged supported imports and
exactly one root schema. Its compatibility path rebuilds columns plus nested
`constraints` and `missing` blocks and reanalyzes a scalar declaration suffix;
schema renames, column/type/unit/default changes, additions/removals,
schema-only documents, and line shifts are supported there. When the schema name
and complete column contract remain stable, the integrated path can instead
replace changed constraint and missing-policy execution plans before an
unchanged workflow tail. It validates and rebases CSV/config promotion spans
plus supported later workflow metadata. Later unchanged root schemas can remain
under the checked schema-tail contract. Additional changed schemas or schemas
outside that verified tail, invalid policies, column-contract or tail edits in
the workflow form, changed imports, stale ownership, unsupported source-ranged
tail families, and unsupported nested blocks select full analysis.
A fourth integrated changed-block entry point,
`recheck_sampling_block_incrementally`, reparses one native
`name = sample lhs|random|grid` declaration and its attached flat multi-line
`with` block at absolute spans. It reruns native count, seed, distribution,
bound, and unit analysis; replaces the exact sampling binding,
`SampleGenerationInfo`, and `WithBlockInfo` records; and reanalyzes an optional
suffix of independent scalar declarations and direct primitive aliases of
`sample_count`, `parameter_count`, `row_hash_count`, `method`, `generation`,
`seed`, `status`, `source_hash`, `case_id_column`, and `row_preview`. Canonical
method changes, option
additions/removals, distribution renames, unit changes, sampling-only
documents, and line shifts are supported while the binding name remains
stable. Invalid sampling specs, warning-producing aliases, nested option
objects, sample members embedded in larger expressions, additional workflow
statements, and stale sampling metadata select full analysis in the
scalar-suffix compatibility path. The integrated entry point can instead
preserve an unchanged native workflow tail when all outside lines, the block
start line, option keys, and parameter names/order/kinds/units remain
stable. It replaces only the verified sampling records, retaining later
case/model/prediction/write/DB ownership. Variable-width method/count/seed/bound
edits and token-free blank/comment insertion or removal inside the block
validate and rebase supported root-source tail spans and line metadata. Root
pure-function tails are reconstructed and revalidated even for same-width
sampling edits; root const, schema, and Args tails force the same old-report
verification, so stale function, const, schema, or Args metadata cannot bypass
the check.
Sampling line movement requires a root-only source registry. Remaining unsupported
source-ranged tail families, static file imports during line movement,
parameter-contract edits, changed workflow statements, diagnostics, or
ambiguous records select full analysis.
Axis metadata is rebuilt after the suffix patch, and cache records are rekeyed
with the changed source hash. Suffix expressions cannot use preserved
non-scalar values as scalar aliases or operands. Outside the strict changed-Args
shape, an edit inside that richer prefix still uses full analysis. The richer
root-edit contract may retain
unchanged supported `eng.*` module and static file imports whose compiler
records exactly match their root source lines, spans, kinds, and statuses.
Static imports additionally require the complete recursive path-to-source-ID
registry to reproduce exactly. Preserved imported semantic definitions are
limited to schemas, constants, functions, basic systems, domains, and classes
whose internal spans retain registered source ownership. Basic system headers,
variables and parallel expected/typed/hover/type/unit records, equations,
residual IR, and `ready` solver plans with sparsity metadata are verified
together. Domain headers, type parameters, across/through variables, and
conservation expressions are verified together. Class headers, fields and
defaults, validation expressions, and method return/expression metadata are
verified together. Imported state-space structures, components, and class
objects use full analysis. Only root import declaration lines are
reparsed for verification; supported imported definitions and other
richer-prefix constructs are preserved without reparsing or semantic reanalysis.
Compiler-validated suffix expressions may use
numeric or registered-unit literals, backward aliases, parentheses, and
`+`, `-`, `*`, `/` arithmetic over earlier typed bindings. The server
preserves the report before the first
declaration at or after the first change and reparses and semantically
reanalyzes that suffix once. All three declaration forms may be interleaved;
fast and explicit declarations may also switch style inside the affected
suffix. Any declaration form may use one or more preserved registered,
unit-consistent scalar calls as direct values or arithmetic operands when
argument counts and dimensions match; explicit and `const` results must match
the declared quantity. Registered scalar calls may nest recursively inside
compatible scalar arguments. The recheck repairs absolute source spans and line
numbers when comments or blank lines are resized, inserted, or removed, or when
suffix line endings change. Coordinated declaration and alias renames are
accepted when names remain unique and references resolve backward in source
order. The server verifies the old suffix against the corresponding report
records before patching inferred declarations, constants, expected types, typed
bindings, hovers, type information, unit derivations, syntax counts, and the
first workflow line together. Declarations can be inserted or removed, including
clearing all scalar declarations and restarting from a trivia-only report.
Preserved imported constants and function contracts retain their original
source ownership. Preserved scalar constants remain available to backward root
aliases and arithmetic, eligible constants may use scalar calls in arithmetic,
and eligible functions remain available to all suffix declaration forms.
Changing an open imported module invalidates the dependent report before any
further reuse.
Pure scalar arithmetic over typed aliases also keeps inferred quantity, hover,
type, and unit metadata when the expression has no unit literal. Result
dimensions use registered declaration-name disambiguation (for example,
temperature deltas and ratios), then retain a compatible operand type when the
quantity family is otherwise ambiguous.
Token-bearing non-declaration lines in the affected suffix, edits inside a
richer prefix, incomplete or duplicate renames, forward or unresolved
references, dimensionally incompatible arithmetic, invalid or unsupported
calls, non-scalar suffix declarations, workflow expressions, diagnostics,
import-line edits, imports inside the affected suffix, edited or unverifiable
cache metadata, and unverified report ownership run a full compiler analysis.
Changing an open import hard-invalidates its recursive open dependents, while
watched disk import changes invalidate all open analyses and unrelated document
analyses otherwise remain cached. These remain narrow Args, function, schema,
and scalar-suffix paths, not general incremental parse or semantic
recomputation.
The client keeps all modified open EngLang documents synchronized in that session. Static
imports resolve open text before disk, so a changed declaration or import does
not require a save. Saved workspace files are included only when their static
import chain resolves to the same declaration; unrelated same-name symbols are
excluded. Local variables, parameters, and members remain current-file results.
Workspace symbol search uses the same modified-document policy, so Ctrl+T does
not fall back to stale saved text. Rename updates an importable declaration and
every verified workspace reference. The operation is rejected as a whole for
conflicts, incomplete semantic coverage, unreadable or truncated workspace
scans, built-ins, and member fields. If any participating buffer is added,
saved, closed, or changed while the request is running, VS Code discards the
whole result instead of applying stale ranges. The default diagnostics
mode runs stable file checks on open/save and manual check. Set
`englang.diagnosticsMode` to `live` to update Problems from the current unsaved
buffer while typing, or run `EngLang: Switch Diagnostics Mode...` and choose
`live`; the command refreshes the active EngLang editor immediately. Switching
back to `file` clears stale live Problems for an unsaved active buffer and
refreshes saved-file Problems after the file is saved. Direct `settings.json`
changes to diagnostics mode or lint toggles also refresh or clear the active
EngLang editor so Problems match the selected settings. Editing an EngLang
buffer clears cached review/highlight data immediately. Protocol requests carry
the current document version, cancelled VS Code requests send
`$/cancelRequest`, and stale responses are discarded before they reach the
editor. If an
older workspace already has `englang.problemsSource` or
`englang.diagnosticsBackend`, the extension still accepts it as a compatibility
alias. New workspaces should use `englang.diagnosticsMode`.
`EngLang: Run Current File`
passes `--profile <englang.executionProfile> --save-artifacts`, so the
generated `build/result` review artifacts are available to the open-artifact
commands immediately after a successful run. Use `EngLang: Switch Execution
Profile...` to choose `normal`, `safe`, or `repro` for the workspace.
`EngLang: Run Example...` lists `examples/official/**/main.eng` and
`examples/workflows/**/main.eng`, opens the selected example, then runs it
through the same profile/artifact path.
`EngLang: Open Current File Review Panel` runs
`eng.exe review <file.eng> --json` and opens a VS Code-native summary of
inputs, symbols, schemas, units/quantities, time axes, derived values,
model results, diagnostics, external boundaries, side effects, table transforms,
calculations, validations, caches, risks, and workflow modules. Model runtime
rows are separated from the generic Symbols table and labeled as trained models,
model cards, held-out evaluations, or prediction tables. The model table shows
train/held-out counts, split and model seeds, metrics, evaluation source, and
training/evaluation/model/prediction hashes. Line cells in the panel jump
back to the matching source line. Validation result and rule locations are
separate; a rule imported from another `.eng` file opens that file instead of
reusing its line number in the root editor. The Last Run Artifacts section opens
available `build/result` outputs directly, with the same availability labels as
the artifact picker. When the last-run `review.json` source path and source hash
match the open buffer, the panel uses that runtime-enriched ReviewDocument and
shows resolved values, row/point counts, validation results, and runtime status
columns. Missing, unrelated, or stale artifacts leave the panel on the fresh
static review. `EngLang: Open Current File Review Data` runs the same
current-file review command and opens the normalized review data directly,
without requiring a prior run. `EngLang: Open Last Run Review Data` opens the
`build/result/review.json` artifact from the last saved run.
`EngLang: Open Last Generated Output...` reads
`build/result/output_manifest.json` and opens any existing file recorded by the
last run, including generated CSV/text outputs and review artifacts that are not
listed as fixed commands.

When the diagnostics mode is `live`, dirty buffers are checked after a short
typing pause, so Problems can update before the file is saved. Configure that
pause with `englang.liveDiagnosticsDelayMs` (100-5000 ms, default 350 ms).
The EngLang output
panel records whether Problems came from file diagnostics or live-buffer
diagnostics and which tool path was selected. The VS Code Problems source column
uses `eng/file` for saved-file checks and `eng/live` for live-buffer checks.
Live diagnostics are versioned per document, so a slower earlier result cannot
replace newer Problems. The server coalesces pending checks after document
changes, while request cancellation interrupts only the matching JSON-RPC
request and leaves the shared language-server session available to other editor
features.
The status bar shows the active `.eng` file's EngLang Problems mode and current
error/warning/info/hint counts. In live mode it shows `starting`, `restarting`,
or `offline` instead of reporting stale diagnostics as `clean`; click it to
open `EngLang: Show Tooling Status`. Run `EngLang: Restart Live Editor` to
restart live Problems and the shared editor features without reloading VS Code.
Use `EngLang: Refresh Problems` from the Command Palette or `.eng` editor
context menu to run the active-file check immediately. The refresh follows the
selected diagnostics mode: file mode checks the saved file, while live mode can
check the current unsaved buffer.
Saved-file open/save diagnostics
are controlled by `englang.lintOnSave`; live typing diagnostics are controlled by
`englang.lintOnChange`. Use `EngLang: Inspect Problem at Cursor` to open a
focused Problems view of diagnostics covering the caret, nearest same-line
diagnostics, source labels, codes, severity, range text, the underlined source
text, and the full source line for copy-ready reports. Use `EngLang: Copy Problem
at Cursor` to copy that current or nearest same-line diagnostic details directly
to the clipboard. If diagnostics cannot be read from the selected tool, run `EngLang: Show
Tooling Status` to inspect the selected paths. When the selected
tool exits without current editor data, the Problems entry includes a short
`Tool failure:` reason and the EngLang output channel keeps stderr/stdout
details. Set `englang.lintOnChange = false` to disable live typing checks while
keeping live open/save analysis.

Quick fixes are available for common syntax migrations, quantity/unit
annotations, schema column annotations, side-effect confirmations, and invalid
network/process/sampling options such as retry, timeout, body-size, duplicate
process bindings, process command/env/cwd, allow-failure, sample count, sample
seed values, sample range units, deterministic cache keys, cache directories, cache TTL values,
model test splits, model seeds, hidden-layer lists, model epochs, and common
simulation/solver option values such as timestep, duration, tolerance, solver,
max-iteration, and initial values.
Supplied invalid simulation/solver options are replaced at the exact Problems
range. When a required timestep, duration, or solver option is absent, the quick
fix adds it to the attached `with` block or creates a block on the owning
`simulate`/`solve` declaration.
Simple same-block `where` local ordering diagnostics can move the later
definition before its first use.
Uncertainty diagnostics can also repair common constructor mistakes such as
unsupported distribution kind, unsupported propagation method, invalid sample
count, missing constructor arguments, unknown sources, missing source arguments,
and deterministic sources that should be `measured(...)`. Constructor
completion advertises canonical uncertainty keys only; compatibility keys such
as `sigma`, `n`, `mu`, `gain`, and `bias` are marked deprecated
and have range-only rename quick fixes. Propagation `with`
blocks can repair invalid uncertainty policy, sample-count, and seed option
values, and can insert a reproducible seed for Monte Carlo propagation. A direct
uncertainty comparison can be changed to `mean(...)`; this edit uses the exact
Problems range first, so repeated operand text does not redirect the fix. The
provider only answers Quick Fix requests, so refactor and source-action menus
stay scoped to their own providers.

Hover is computed from the current unsaved buffer, so quantity, unit, and
role/status labels stay aligned with live diagnostics and role-aware highlighting.
Top-level state-space vector types and their members expose role-specific hover,
completion, outline, reference, and rename metadata from the same compiler spans.
Typed system vectors and linear operators use compiler-owned type/expression
ranges for solver colors and precise Problems underlines. System declaration
names, state-space type declaration names, and `simulate SystemName` targets use
the same solver role in TextMate first paint and compiler semantic tokens, so
their color does not change when checked-code highlighting arrives.
Import targets and const name/type/unit declarations also use compiler-owned
ranges for namespace/readonly colors, outline selection, and target/expression
Problems underlines, including CRLF and UTF-16 source positions.
Function parameter and return type/unit annotations use the same compiler-owned
ranges for quantity/unit colors and unknown-type underlines. Function,
parameter, and local outline selections stay on their exact declaration names
even when names repeat on one signature line.
Block and inline function returns also keep compiler-owned expression ranges, so
duplicate, unresolved, dimension-mismatch, and return-side-effect Problems
underline the expression rather than the function header.
Nested user-function calls are validated recursively, including calls used in
parenthesized scalar arithmetic or inside built-in-call arguments: an incompatible
inner argument underlines that argument, an unknown inner call underlines its
function name, call-like string contents remain inert, and inner failures do not
produce a duplicate unresolved Problem on the outer argument. Dimensionless math
helpers and numeric percentile calls remain built-ins; other unknown `p`-prefixed
calls produce the same undefined-function Problem as any other unknown call.
Percentile identifiers use the compiler-owned integer range `p1` through `p100`;
leading zeroes such as `p05` are supported. LSP semantic colors, native IDE
first-paint, and TextMate all classify valid dynamic forms such as `p50` as
TimeSeries built-ins, while `p0` and `p101` remain ordinary undefined calls.
Template rendering remains the command-only `render template ...` form. Writing
`render(...)` produces `E-RENDER-CALL-001`, underlines `render`, and includes the
supported command spelling in Problems guidance.
Component assembly balance and algebraic-loop Problems underline the first
source component name. Unconnected-port Problems underline the port name, and
unknown or invalid generic port domains underline the complete domain reference.
Trailing `#` and `//` comments are excluded from both the parsed domain and its
underline, including CRLF and non-BMP source files.
Domain generic parameters and domain/component quantity/unit annotations now use
their exact compiler spans for semantic colors. Connect endpoints split into
model/solver variable and port colors inside each endpoint range. Domain contract,
connect compatibility, component parameter/equation/boundary/behavior, and
physical-equation Problems underline the failing declaration, endpoint, call,
argument, unit, or equation side. Domain/component/equation/connection Outline
entries use the same source positions, while synthesized residuals stay out of
the source Outline.
Promotion bindings, source operands, and schema targets use token-parsed
compiler ranges for semantic colors and Outline selection. Repeated names in
`name = promote csv name as name` keep distinct declaration, external-source,
and schema roles. Promotion schema/source Problems underline the schema name or
complete source operand, and unreadable CSV/JSON/config inputs do not emit
secondary missing-column or missing-field Problems. The diagnostic corpus
fallback ceiling is 31.
Print/log interpolation, CSV export fields, writes, DB reads/writes, nested file
operations, and process runs now use token-parsed compiler ranges for Problems,
semantic colors, and Outline selection. DB connection/table roles come from the
same structured metadata consumed by native runtime execution, so repeated text
and spacing variation cannot redirect an underline or semantic role.
Invalid network URL Problems underline the complete request/download URL operand.
Declared URL aliases are resolved before validation; unsupplied runtime
`args.*` URLs do not create malformed-URL false positives, and trailing comments
are excluded from URL and download-target ranges.
`where`/`with` openers, `where` locals, and `with` option keys now use exact
compiler-owned ranges for semantic colors and outline selection. Inline option
list/enum values and `file`/`dir`/`join` helpers are limited to their own value
range, so matching text in an earlier option or string is not recolored.
Simple `write` source identifiers also use exact compiler-owned expression
ranges. A binding such as `records` is shown once as a workflow/output variable
at that source position, while `records` in `promote json records` remains a
workflow keyword.
Fast-binding aliases and model workflow operands use the same exact-range
policy. `model_alias = model`, `train regression records`, and `predict model
using records` keep resolved variable colors without changing grammar keywords
or dotted member fields that use the same spelling. Dotted ML operands and
features color `args`, receivers, and members independently; dotted `apply`
targets additionally color the final segment as a workflow-step function.
Inline ML arguments and attached `with` options share compiler-owned key/value
spans, and every feature path has its own range. Problems therefore underline
the malformed ML value or feature itself, while option semantic colors do not
repaint a binding declaration named `target` or `algorithm`. Trailing option
comments are outside both Problems and highlight ranges.
Sampling bindings and distribution keys also use exact compiler-owned ranges for
semantic colors and Outline selection. When a sample declaration omits `count`
or every `uniform(lower, upper)` parameter, Problems underline its complete
`sample <method>` RHS; malformed supplied options continue to underline their
own values.
Simulation and algebraic/component-solver Problems follow the same source-owned
policy. Unknown targets underline the target name, missing required options
underline the owning `simulate`/`solve` RHS, and malformed supplied options
underline only their exact value, including CRLF and non-BMP source positions.
Class and object Problems now follow that policy as well: defaults and object
assignments underline their value, validation and method-return errors underline
their expression, and method calls underline the receiver, method, or argument
that failed. Class method return quantities and units receive independent
semantic colors. Inside `validate { ... }`, declared field operands, comparison
operators, and numeric threshold units keep distinct validation colors before
and after live analysis; checked code uses exact compiler ranges and does not
recolor an unrelated bare identifier as a class field. Hover, Go to Definition,
document highlights, and Find All References resolve a validation field to the
declaration in its owning class, even when another class declares the same
field name. Across the current document and initialized workspace, the same
declaration identity also joins class declarations, validation operands,
`self.field`, object initializer fields, and field or method access through
different objects of that class. Static-import and bundled `eng.*` member
searches include the source declaration while same-spelled members backed by a
different class declaration stay separate. Dotted receivers follow each
intermediate class field type, so `building.zone.name` and
`building.zone.summary()` open the `Zone` field or method declaration instead of
an earlier same-spelled member. Class member rename remains disabled until edits
across those object/member contracts can be proven safe. Outline selects exact
class, field, validation, method, object, and explicit object-field occurrences;
inherited copy-with fields are not shown as links back to the source object, and
evaluated object validation results stay in validation metadata rather than
appearing as non-source Outline children.
Command-style targets and clause names/values now use exact compiler-owned
ranges for semantic colors, and command Outline entries select the target.
Assertion Outline children select the comparison operator. Direct uncertainty
comparisons underline the uncertain operand, percentile unit mismatches the
incompatible threshold, invalid probability forms the complete call, and
generic validation unit mismatches the right operand.
Uncertainty constructors now preserve exact positional, source, and named
key/value ranges too. `E-UNC-SOURCE-*` and `E-UNC-ARGS-*` Problems underline the
owning source or malformed value, including a nested call, while source paths,
option keys, distribution/method literals, and dotted option values receive
role-aware uncertainty colors only inside that argument. A declaration named
`method` or `kind` is therefore not repainted by its same-spelled option key.
Unquoted dotted imports remain one namespace token, so `eng.stats` does not
compete with shorter variable/property overlays.
Numeric fallback also respects identifier boundaries: percentile helpers,
solver literals, hash option names, and numbered bindings are not split into
identifier plus number colors. Decimal exponents, hyphenated workflow literals,
and compiler-owned composite units remain single semantic ranges without an
embedded operator color. The packaged LSP coverage gate checks all examples and
grammar fixtures and rejects every overlapping semantic-token pair. Strings are
emitted as fragments around interpolation parameters/properties, format precision
numbers, display units, and quoted import namespaces, preserving those nested
roles without overlapping ranges.

Role-aware highlighting also works on unsaved edits, so token colors do
not have to wait for a file save. Sample-table member completions include
runtime metadata such as `sample_count`, `row_hash_count`, and `row_preview`.
The extension declares EngLang-specific
role categories and theme fallback hints for units, quantities, axes, time
series, validation/report roles, side effects, external boundaries, inputs,
state, outputs, state-space vector types and members, built-in workflow helper functions, solver and
uncertainty policy
literals, module namespaces, model artifacts, DB/cache records, workflow steps,
string interpolation variables/properties, format precision, format units,
and review risks, so themes without EngLang-specific rules still receive stable
color hints. For stronger role separation, choose `EngLang Dark` or `EngLang
Light` from VS Code's Color Theme picker; the bundled themes split unit,
quantity, TimeSeries, workflow, validation, report, side-effect, external,
solver, model, DB, and cache role families across related colors. They define
direct colors for every EngLang role-aware selector contributed by the extension. Set
`englang.semanticHighlighting.enabled = false` to fall back to first-pass syntax
colors only; changing this setting refreshes the current editor colors and
planned/internal symbol markers immediately. Maintainer-facing color mapping
rules live in `docs/internal/editor/token_scopes.md`.
`EngLang: Inspect Highlight Tokens` opens a highlight data view with a plain
status summary, legend, selector/type/detail counts, domain coverage summary for
keywords, workflow words, options, units, constants, and operators, overall
scope-map coverage from the generated semantic legend, representative source-text
samples,
normalized highlight rows with primary selector, theme fallback coverage state,
direct selector coverage, status text that names both theme fallback-scope and
direct-selector mapping gaps, inspector panel hints, overlapping highlight ranges,
theme fallback scopes, and advanced highlight data for debugging theme or scope
mismatches. If no highlight data is available, the warning can
open
`EngLang: Show Tooling Status` so the selected live editor tool path is visible.
`EngLang: Inspect Highlight Token at Cursor` opens a cursor status summary, the
token under the caret when one exists, the nearest highlight tokens, copy-ready
text/range/selector/theme-coverage fields plus panel hints for the selected token,
line overlap rows, and the other highlight tokens on the same line. `EngLang:
Copy Highlight Token at Cursor` copies the current or nearest same-line role-aware
highlight token details directly to the clipboard; when the caret is between
tokens, the copied value is the nearest same-line highlight token details.

Review-risk decorations add a subtle left border and overview-ruler mark for
high and medium review risks without changing source text. High-risk
side-effect and external-boundary lines also receive a gutter warning icon;
high solver, data-quality, and other review categories do not. Set
`englang.reviewRiskDecorations.enabled = false` to hide those markers while
keeping diagnostics and role-aware highlighting enabled.

Evaluated class-object validation rules add one compact `validation passed` or
`validation failed` result at the end of each object declaration line. Hovering
the result shows the class, rule, and observed operands; multiple rules on the
same object are grouped, and any failure takes precedence. Rule declarations
and runtime-pending `validate` commands are intentionally not marked as passed.
Set `englang.validationDecorations.enabled = false` to hide these results while
keeping Problems diagnostics available.

After `EngLang: Run Current File`, explicit `align` and `resample` commands whose
latest source-matched native run produced `partial` or `unavailable` output get
one compact warning at the end of the command line and an overview-ruler mark.
Hovering the warning shows the source/target series, strategy, method, output
count, and runtime reason. Fully materialized output and RMSE-scoped automatic
comparison metadata are intentionally not marked. The extension verifies both
`source_path` and `source_hash` from `build/result/report_spec.json`, and clears
the marker as soon as any EngLang source in the workspace changes. Set
`englang.timeAlignmentDecorations.enabled = false` to hide these run-result
warnings without disabling Problems or role-aware highlighting.

The same run loads `build/result/review.json` for unresolved fill/imputation
outcomes and other medium/high runtime fallbacks. Partial or deferred explicit
`fill missing` commands get a compact warning with filled/missing/skipped
counts; gapped coverage gets `fill policy required` when no matching explicit
fill command already owns that source. Applied interpolation and complete
coverage remain unmarked. The extension verifies the review artifact's
`source_path` and `source_hash`, discards it when any EngLang source changes
during the run, and clears markers on the next source edit. Set
`englang.fallbackDecorations.enabled = false` to hide these warnings.

Completion uses the current unsaved buffer and compiler-owned editor metadata.
JavaScript does not maintain a separate keyword, type, quantity, or unit table.
If live completion is unavailable, the extension falls back to the generated
completion catalog from `generated/editor/englang-editor-metadata.json`. The
same generated metadata also supplies the highlight legend and syntax catalog
used by editor contract checks. Builtin first-paint roles come from
`syntax_catalog.workflow_builtin_groups`, rather than a separate JavaScript or
grammar list. Generic type completions keep their public labels
visible, but insert editable snippets such as `Array[T]` and
`LinearOperator[From -> To]` so type arguments can be replaced immediately.
Stdlib module completion includes only public `supported`,
`supported_narrow`, and `native_preview` modules. Planned and internal
modules remain recognized for precise diagnostics and semantic coloring when
they are written explicitly, but are not suggested as usable APIs.
The generated completion metadata also carries plain insert text and VS Code
snippet insert text for common helper and workflow completions such as
`file(...)`, `read text`, `http get`, `check coverage`, `fill missing`, and
`sample random`/`sample lhs`. After `sample `, completion is restricted to
`grid`, `random`, and `lhs`; executable compatibility spellings are not
suggested. Internal spellings such as `fill_missing` are not offered as
public completion labels. Static snippets remain
only for larger examples whose prefixes do not duplicate generated completion
labels.

Role-specific first-paint coloring is error-tolerant and is not by itself an
API availability claim. `duration_above(series, threshold)` is a native
`Duration [s]` value call and `duration_above(threshold)` is its compact
`summarize` selector; `delay(...)` is component behavior syntax, and
`fill_missing(...)` is compatibility-colored while public authoring uses
`fill missing ...`.

Format Document, Format Selection, and closing-brace on-type formatting use the
current unsaved buffer, so VS Code and the command-line formatter share the
compiler-owned formatting rules. On-type formatting replaces only the closing
brace line, ignores braces inside strings/comments, and discards stale or
structurally mismatched formatter results.
JavaScript does not maintain separate indentation or block-formatting rules.

Go-to-definition uses the current unsaved buffer and every modified open
EngLang buffer in the workspace. Static file imports resolve changed, moved, or
new declarations from open text throughout recursive import chains before
reading unchanged files from disk; bundled `use eng.<module>` imports still
resolve to their source files. The result is discarded if any participating
document changes while lookup is running. If live definition lookup is
unavailable, the extension falls back to document symbols from the current
  buffer for top-level symbols and nested symbols such as schema fields, class
  fields, component ports, and object members. VS Code's workspace symbol search
  scans `.eng` files under each open workspace folder. Find All References uses
  the same open-document precedence plus static-import-resolved saved files.
  Source-backed bundled standard-library top-level symbols also resolve through
  their owned `.eng` declaration from either a user-code use or the opened
  declaration. Rename covers editable static imports but rejects bundled
  standard-library uses and declarations. Unrelated same-name symbols are
  excluded; namespace/member and broader package/index identity support is not
  claimed yet.

## Grammar Maintenance

The generated TextMate grammar lives at `syntaxes/eng.tmLanguage.json`. Edit
`syntaxes/eng.tmLanguage.source.json`, then run:

```bat
.\dev.bat vscode-build-editor-metadata
.\dev.bat vscode-build-grammar
.\dev.bat vscode-grammar-test
```

The source grammar may use `{{...}}` placeholders for compiler-owned keyword,
constant, operator-word, keyword-group, type, unit, option, and highlight-only
legacy workflow alias and legacy unit alias lists. `vscode-build-grammar` expands
those placeholders from `generated/editor/englang-editor-metadata.json`.

The grammar smoke writes token-check output under
`build\editor-tests\textmate_tokens\grammar_smoke.json`.
When VS Code's bundled tokenizer runtime is available, `ide-check` also tokenizes
every `examples/**/*.eng` source and rejects catalog keywords that have no
foreground scope in either bundled theme. It also verifies role-sensitive
first-pass scopes for helpers in argument defaults, missing-policy options, and
compound derivative units. This catches include-priority gaps that isolated
regular-expression checks cannot reproduce.

## Editor Metadata

The extension loads its highlight legend and syntax catalog through
`editorMetadata.js` from `generated/editor/englang-editor-metadata.json`,
generated from `eng-lsp --editor-metadata`. Split generated files are also
written for review: `englang-semantic-legend.json`,
`englang-completions.json`, and `englang-syntax.json`. The same metadata file
provides the static completion fallback used when live completion is
unavailable. Tooling reads the `completion_items` catalog directly; the editor
metadata contract no longer publishes a duplicate completion seed alias.
`syntax_catalog.workflow_builtin_groups` supplies the shared model, uncertainty,
TimeSeries, solver, validation, boundary, path, temporal, deprecated, and
workflow-step first-paint lists used by the generated grammar and native IDE.
`syntax_catalog.legacy_workflow_builtin_aliases` and
`syntax_catalog.legacy_workflow_option_aliases` contain highlight-only compatibility
spellings that are not added back to completions.
`syntax_catalog.uncertainty_argument_aliases` separately records each
context-sensitive uncertainty alias, its canonical key, and the constructors
where it applies; VS Code diagnostics/grammar and the native IDE lexical
fallback consume that registry. The native IDE keeps that constructor context
across source lines and preserves original offsets in lexical gaps around
semantic tokens, so multiline calls do not flicker into a broad alias color
while analysis refreshes. `syntax_catalog.units` contains
compiler unit labels; `syntax_catalog.legacy_unit_aliases` contains
highlight-only compatibility aliases such as byte-size units and `%`.
`syntax_catalog.model_fields`, `syntax_catalog.prediction_table_fields`,
`syntax_catalog.coverage_result_fields`,
`syntax_catalog.time_alignment_result_fields`, `syntax_catalog.table_fields`,
and `syntax_catalog.case_run_result_table_fields`, along with the
HTTP/sample/DB/case field catalogs, are compiler-owned public member API
catalogs used by TextMate public-member highlighting and local completion
fallback. The TimeSeries alignment catalog exposes the distinct materialization
and axis-comparison statuses, counts, method, tolerance, and step available on
bound native `align`/`resample` outputs. These catalogs describe runtime-backed public fields,
not editor-only placeholders.
The model member catalog includes `declared_seed`, `split_strategy`, and
`split_seed`, keeping the effective train/test partition visible and distinct
from an MLP model's declared initialization seed.
Regenerate it after LSP completion, keyword, constant,
operator-word, option, type, unit, public member field, legacy workflow alias,
legacy unit alias, or highlight legend changes:

```bat
.\dev.bat vscode-build-editor-metadata
.\dev.bat ide-check
```
