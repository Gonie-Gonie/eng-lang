# Development Tracks

Tracks are long-term capability areas. They are not public release versions.
Each track below lists its purpose, current public scope, main-internal status,
and next cleanup action.

## T1 Core Language

- Purpose: keep engineering programs small, explicit, typed, and reviewable.
- Public scope: `=`, no `:=`, top-level execution, `args`, importable `const`,
  scalar `fn`, relative imports, unit diagnostics, and current formatter path.
- Main internal: broader expression and system syntax experiments exist.
- Next cleanup: keep syntax docs centered on workflow clarity, not feature
  volume.

## T2 Data Boundary

- Purpose: make source data explicit, typed, and provenance-visible.
- Public scope: schema/promote, CSV import, DateTime index metadata, source
  hashes, missing-value policies, typed path and temporal args, and
  compiler-planned table filters with schema-typed, canonical-unit, null-safe
  comparisons plus compiler/runtime-shared temporal validation.
- Main internal: data-quality diagnostics and policy fixtures.
- Next cleanup: keep schema/promote as the first public data story.

## T3 TimeSeries, Plot, Report, And Review

- Purpose: turn engineering calculations into inspectable artifacts.
- Public scope: TimeSeries statistics, integration, PlotSpec/SVG, report HTML,
  review JSON, report spec, and result artifacts.
- Runtime alignment evidence is relation-scoped: explicit `align`/`resample`
  outputs and direct RMSE operand pairs are recorded, while unrelated numeric
  table columns do not generate comparison rows.
- Main internal: bar/histogram variants, richer report metadata, and specialized
  normalized `review_document` projection beyond the current core rows.
  Runtime report HTML now reads its fingerprint, table/TimeSeries/coverage and
  time-axis evidence, side-effect file/DB evidence, native model metrics and
  hashes, prediction schema/row evidence, sample summaries, and validation
  table from that final document.
- Next cleanup: route the remaining specialized report panels through
  ReviewDocument and extend its runtime projection to solver, assembly, and
  non-write DB records.

## T4 System / Equation

- Purpose: produce typed TimeSeries and residual/convergence evidence for
  validation workflows.
- Public scope: measured-vs-simulated workflow and documented narrow
  system/equation examples.
- Main internal: dense linear, fixed-point, Newton, DAE, adaptive ODE,
  state-space, dynamic component, and behavior-node solver paths.
- Component and DAE solver results retain structured TimeSeries input lineage
  in `input_sources[]`, including the target input and sampling method.
- Next cleanup: keep detailed solver ledgers in [solver docs](../internal/solver/README.md)
  and out of first-user docs.

## T5 IDE / Editor Tooling

- Purpose: give engineers a review cockpit for variables, units, schemas,
  TimeSeries, plots, reports, provenance, and side effects.
- Public scope: packaged portable native IDE and smoke path.
- Main internal: a dedicated advanced System panel for solver results,
  state-space operators, and equation dependencies; component/kernel inspector
  rows; editor metadata smoke checks; optional VS Code extension source; and a
  compiler-owned inferred type/unit hint payload plus typed call signature resolver shared by the native IDE and
  VS Code for local/imported user functions, zero-argument class-object
  methods, and structured built-in API contracts. Dimensionless scalar math
  now shares one compiler contract for `DimensionlessNumber [1]` signatures,
  full and incremental type analysis, exact diagnostics, editor metadata, and
  native runtime values instead of stopping at built-in coloring. Native requests include
  modified open imports, reject stale caret/document results, and share exact
  or bounded incremental live-analysis results during a hard two-second
  validity window with full fallback outside its strict context. The track also
  includes a scalar suffix recheck that can preserve strictly verified
  imported state-space, immutable class-object, and complete system-owned
  component-graph metadata without exposing ordinary system-local names at
  root. It can also verify an unchanged typed Args block and expose registry
  quantity `args.<field>` values to a changed scalar suffix. A changed scalar
  class-object field chain or zero-argument method in a fast binding or
  compatible explicit declaration can reuse preserved metadata; numeric
  results can feed later scalar declarations. Separate changed-block paths
  reparse one root Args block, one root pure scalar function, one root schema,
  or one native sampling owner plus its flat `with` block, and reanalyze the
  complete following suffix of independent scalars and direct primitive sample
  metadata aliases in strict documents. Function-body edits can additionally
  retain an unchanged native workflow tail when every outside line and the
  public function name, parameter contracts, and return contract remain stable.
  Schema constraint and missing-policy edits can retain unchanged CSV/config
  promotions and later supported workflow metadata when the schema name and
  complete column contract remain stable.
  Sampling edits can do the same when their outside lines and sampling
  parameter contract remain stable. Supported downstream root-source spans and
  line metadata are validated and rebased for variable-width edits and
  token-free blank/comment insertion or removal inside the block. Later root
  top-level `const` declarations are reanalyzed as complete `ConstInfo`,
  expected, typed, hover, type, and unit records; changed text, stale records,
  or import-owned const metadata select full analysis. Same-width sampling edits
  also verify the old const records before reuse. Later root schemas follow the
  same parser-owned rebuild contract for complete schema/column records, typed
  constraint and missing-policy plans, and every expected/typed/hover/type/unit
  column record. Changed stable-contract functions or schemas and changed
  sampling blocks may retain those later schemas; same-width sampling edits
  verify the old schema records, and ordered imported-schema prefixes remain
  untouched. Later root Args blocks also use parser-owned reconstruction for
  every field/type/unit/default/span and resolved value. Reproducible
  non-secret CLI overrides are reconstructed; changed text, stale
  default-backed values, secret CLI values, duplicate blocks/fields, and
  non-root ownership retain full analysis. Same-width sampling edits verify
  those Args records too. This
  includes Args field/default/unit changes with reproducible non-secret CLI
  overrides; function name/signature/unit/local/line-count changes; and schema
  name/column/type/unit/default/constraint/missing-policy changes; and canonical
  sampling method/count/seed/distribution/unit/line-count changes, plus
  variable-width method/count/seed/bound and token-free block line changes before native
  case/model/prediction/write/DB workflow tails. Unchanged native HTTP request
  and download tails now participate in the same checked span/line rebasing,
  including request binding/URL ownership, download URL ownership, and attached
  `with` metadata. Native file-operation and `run command` tails now do the
  same for their operation/source/destination or binding/command ownership and
  attached options. Unchanged uncertainty tails validate and move binding,
  expression, source, positional-argument, and named-argument spans, then
  regenerate each complete record from the rebased typed environment. Reuse is
  rejected when unspanned method, quantity/unit, sample-count, or propagation
  metadata no longer matches. Native test and expectation tails are rebuilt
  from parser-owned source records and the existing typed/schema environment;
  test/assert/golden ownership plus complete expectation bindings, plans, spans,
  and statuses must match the old report before new positions are accepted.
  Unchanged root class/object tails are likewise reconstructed from source.
  Complete class field/default/validation/method records, object literal/copy
  fields and evaluated validations, plus each object's typed/hover/type metadata
  must match the old report before the new-position records are accepted.
  Root domain tails follow the same rule for generic parameters,
  package/version values, across/through variables, normalized units and
  dimensions, conservation records, spans, lines, and statuses; domain
  contracts are revalidated after reconstruction. Import-owned domain records
  retain full analysis.
  Root `states`/`inputs`/`outputs` type declarations and system tails can also be
  reconstructed after exact block/member role, name, type, unit, span, and line
  comparison. Scalar boundaries, typed/direct vectors, linear operators, and
  physical equations are rebuilt across complete variable, vector, operator,
  equation, residual, equation-IR, solver-plan, and parallel expected/typed/
  hover/type/unit metadata. Root component templates, parameters, inputs, ports,
  local expressions/equations, constructor instances/arguments, connections,
  and complete assembly domain/boundary/equation/variable/solver/residual-graph
  metadata follow the same exact old-source comparison and new-source rebuild.
  Later root pure functions also follow this contract: headers, parameters,
  ordered locals and inferred types, return expressions, statuses, spans, and
  lines are reconstructed and revalidated as one function-signature environment.
  Changed stable-contract functions may retain later unchanged functions. Root
  function or schema records with ambiguous source ownership, plus import-owned
  state-space and component tails, retain full analysis.
- Next cleanup: keep primary TimeSeries/schema/unit/report/check flows ahead of
  advanced system, component-graph, and kernel detail, then replace the current
  compilation-wide component-instance namespace with explicit per-system
  assembly ownership, then broaden changed-block parsing from
  Args/function/schema/native-sampling + supported suffixes to schema
  column-contract edits before promotions, changed sample metadata embedded in
  compound expressions,
  remaining import structural tail families, other unsupported source-ranged
  tail families, token-bearing line-count and parameter-shape changes,
  static-import line rebasing, and changed downstream workflow blocks
  while keeping module API contracts and runtime behavior aligned.

## T6 Uncertainty

- Purpose: make uncertainty sources and propagation reviewable.
- Public scope: narrow workflow 03 support for pointwise `sensor_std`,
  propagated summary calculations, validation records, and confidence-band
  report/plot artifacts; no general uncertainty package claim.
- Main internal: deterministic samples, diagnostics, scalar runtime numeric
  payloads, narrow measured/interval arithmetic propagation, validated
  propagation policy
  metadata, `review.json` summary/propagation sections, explicit
  statistic/probability validation type-checking, runtime pass/fail
  materialization for explicit statistic/probability/between validations, and
  pointwise TimeSeries sensor standard deviation review metadata, runtime
  mean/integration/duration `sensor_std` propagation artifacts, native
  nearest-rank percentile sensitivity propagation, `sensor_std`
  confidence-band PlotSpec rendering, and a native IDE Uncertainty panel that
  separates scalar/TimeSeries runtime results from static TimeSeries plans,
  plus histogram artifacts.
- Next cleanup: keep as internal until full probabilistic TimeSeries
  uncertainty propagation, runtime-dependent/user-function expression support,
  and dedicated uncertainty validation-result navigation align.

## T7 Data-Driven Modeling

- Purpose: make native model training/evaluation execution and artifacts reviewable.
- Public scope: narrow workflow 02 `train regression`,
  `evaluate`, `model_card`, and native
  `predict ... using ...` artifacts; the broader `eng.ml`
  track remains internal.
- Main internal: executable seeded or ordered train/test partitions,
  deterministic metrics recomputed over requested held-out partitions,
  bounded native multilayer MLP training/inference, model specs/cards,
  effective split strategy/seed, separate training/evaluation row hashes,
  target quantity/unit, prediction manifests with held-out-RMSE error estimate
  metadata,
  selected-training-row/model/prediction hashes, parity plots, residual plots, diagnostics,
  and normalized model/model-card/metric/prediction ReviewDocument runtime
  results consumed by Runtime Review HTML, the native IDE Model Review panel,
  and the VS Code current-file Review panel.
- Next cleanup: describe as model/review artifacts, not physical system
  simulation.

## T8 Runtime Optimization / JIT / AOT

- Purpose: identify hot kernels without changing public semantics.
- Public scope: no native speedup claim.
- Main internal: `eng_jit`, `jit-plan`, `jit-bench`, executable interpreter
  kernel IR, source-system/component residual and partial-Jacobian samples,
  single Newton-step samples, state-space RHS/step samples, benchmark catalog,
  and fallback metadata.
- Next cleanup: keep benchmark docs clear that timing is internal coverage until
  native speedup exists.

## T9 Domain / Component

- Purpose: represent engineering domains, ports, connections, and component
  metadata as typed review artifacts.
- Public scope: constrained examples only where current status says so.
- Main internal: domain declarations, ports, connection diagnostics, residual
  assembly metadata, constrained Thermal/Thermal-Fluid fixtures, and IDE/LSP
  metadata.
- Next cleanup: lead with semantic object/connection review, not production
  multi-domain solving.

## T10 Class / Domain Object

- Purpose: describe and execute immutable typed engineering library objects.
- Public scope: typed fields/defaults, native object literals, nested
  references, simple validation execution, direct `self.<field>` methods,
  copy-with values, field access, diagnostics, object-store/result/review
  artifacts, IDE value inspection, LSP metadata, and static-module reuse with
  duplicate-name diagnostics. `use eng.building` loads bundled source-backed
  `Construction`, `Zone`, `WeatherData`, and `Building` class contracts.
- Main internal: mutation, inheritance, argument-bearing or broader method
  bodies, polymorphic dispatch, and simulation lowering remain planned.
- Next cleanup: make every newly accepted field-expression shape either
  executable or a compiler diagnostic.

## T11 General Programming / Side Effects

- Purpose: allow real workflow scripting while keeping effects explicit.
- Public scope: typed path helpers, read text/json/toml, explicit write
  text/json, constrained copy/move/delete/mkdir, run logs, process results, test
  results, output manifests, and safe/normal/repro profiles.
- Main internal: native HTTP(S), cache replay/invalidation, table transforms,
  deterministic sampling, template/case execution with bounded parallel case
  calculations, SQLite
  append/upsert/replace, linear model training/prediction, output-manifest
  `artifact_registry` summaries, and their review artifacts. Broader
  filesystem/process isolation, network methods, shared or remote case caches,
  database backends, and model algorithms remain planned.
- Next cleanup: maintain artifact-first side-effect documentation and add
  module slices only with review/output-manifest evidence.

## T12 Composite Workflows

- Purpose: compose typed data, files, external tools, case manifests, model
  cards, database writes, and reports without making domain adapters core
  language identity.
- Public scope: supported side-effect primitives plus executable native workflow
  examples; domain adapters remain layered above the generic modules.
- Main internal: weather API to standard file, surrogate case, and uncertain
  sensor report examples define contracts for generic modules, including
  promoted table diagnostics, deterministic promoted-table row selection,
  filter/select/derive/sort/require_one/join table transform records with
  compiler-owned nested predicate execution, typed canonical join equality,
  and content-hashed filter/select/derive/sort/join tables materialized after
  promoted/generated, case, or prediction source stages for downstream
  transforms and table outputs,
  native sample-table summaries, template-rendered case input artifacts,
  time-axis coverage summaries, explicit generic TimeSeries coverage artifacts,
  generic output-manifest artifact registry records, typed model specs/cards
  with target contracts and hashes, prediction manifests with output
  quantity/unit and error-estimate metadata, and native SQLite DB
  side-effect manifests with schema diagnostics, transaction status, DB file
  hashes before/after, and table write records.
- Next cleanup: expand the tested slices behind `eng.net`,
  `eng.cache`, `eng.table`, `eng.sampling`,
  `eng.case`, `eng.db`, and `eng.model` while
  keeping their supported limits explicit.

## Internal Detail

Detailed implementation ledgers live outside this overview:

- [Main internal status](main_internal_status.md)
- [Solver docs](../internal/solver/README.md)
- [Solver-centered plan](../internal/solver/solver_centered_plan.md)
- [Generic solver completion plan](../internal/solver/generic_solver_completion_plan.md)
- [Uncertainty track](uncertainty.md)
- [Reviewability track](reviewability.md)
- [Composite workflow modules](workflow_modules.md)
