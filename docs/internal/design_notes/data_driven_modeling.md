# Data-driven Modeling Track

This guide documents the current internal data-driven modeling track. It is
a deterministic path for user testing and artifact review, not a full
production ML framework yet.

## Supported Forms

Use fast bindings after a data-derived `TimeSeries` such as `Q_coil`:

```eng
cp = 4180 J/kg/K
Q_coil = sensor.m_dot * cp * (sensor.T_return - sensor.T_supply)
split = train_test_split(Q_coil, target=Q_coil, features=[T_supply, T_return, m_dot], test=0.5, seed=7)
reg_model = regression(split, algorithm=linear)
mlp_model = mlp(split, hidden=[4], epochs=80, seed=7)
reg_eval = evaluate(reg_model, split=split)
mlp_eval = evaluate(mlp_model, split=split)
reg_card = model_card(reg_model)
leakage = leakage_lint(split)
```

The compiler records these semantic types:

```text
TrainTestSplit
Model[Regression]
Model[MLP]
ModelMetrics
ModelCard
LeakageLint
```

The portable stdlib documents this internal surface at:

```text
stdlib/eng/ml.eng
```

## Source And Argument Validation

The compiler checks the staged ML binding chain before runtime:

```text
train_test_split(Q_coil, ...)      Q_coil must be a prior TimeSeries binding
regression(split, ...)             split must be a prior TrainTestSplit binding
mlp(split, ...)                    split must be a prior TrainTestSplit binding
evaluate(model, split=split)       model must be a prior Model[...] binding
model_card(model)                  model must be a prior Model[...] binding
leakage_lint(split)                split must be a prior TrainTestSplit binding
```

Unknown or missing ML references produce `E-ML-SOURCE-001`. References with the
wrong semantic type produce `E-ML-SOURCE-002`.

The compiler also checks the current data-driven modeling track argument contract:

```text
train_test_split(...)  requires target=<TimeSeriesName>, features=[...], and test=<fraction>
regression(...)        supports algorithm=linear
mlp(...)               requires 1-4 hidden layers of 1-64 neurons and epochs=<positive integer>
seed=...               must be a non-negative integer when present
```

Missing or malformed required ML arguments produce `E-ML-ARGS-001` or
`E-ML-ARGS-002`. Unsupported ML options produce `E-ML-ARGS-003`. Inline named
arguments and attached `with` options are normalized into the same structured
compiler metadata. Source/type failures underline the exact model, split, or
table operand; argument failures underline the exact key, value, or individual
feature path. Those ranges also drive editor highlighting, including repeated
names and UTF-16 source positions, and stop before trailing line comments.

`ann(...)` is retained only as a compatibility alias for `mlp(...)`. It emits
`W-ML-ANN-ALIAS` and is not advertised in completion; replacing the function
name leaves the accepted argument contract unchanged.

## Runtime Semantics

The current runtime builds a real feature matrix from the promoted CSV table
behind the source `TimeSeries`.

- `train_test_split(...)` resolves the source series, source table, target, and
  feature columns, removes incomplete rows, and materializes a deterministic
  partition. A declared seed selects `seeded_shuffle`; no seed selects
  `ordered` input rows.
- `leakage_lint(...)` records concrete findings such as target-in-features,
  missing feature columns, non-numeric features, or index features that require
  temporal review.
- `regression(split, algorithm=linear)` trains a deterministic standardized
  linear model and exports original-unit coefficients and intercept.
- `mlp(split, hidden=[n, ...], epochs=m, seed=s)` trains every declared hidden
  layer in a deterministic native tanh network. Its own `seed` controls weight
  initialization; the inherited `split_seed` controls row selection. The
  trained network state remains the predictor used by both evaluation and
  prediction tables; exported MLP `coefficients` are local feature
  sensitivities for review, not a substitute prediction model.
- `evaluate(model, split=split)` rebuilds the requested held-out partition,
  runs the trained predictor over those rows, and computes new metrics, parity
  points, residual points, `evaluation_source`, and `evaluation_data_hash`.
  Omitting `split=...` evaluates the model's own held-out partition.
- `model_card(model)` carries forward the model review summary.

Runtime artifacts include:

```text
RMSE
MAE
R2
target_quantity
target_unit
train_count
test_count
declared_seed
split_strategy
split_seed
leakage_status
leakage_findings
coefficients
intercept
loss_history
training_data_hash
evaluation_source
evaluation_data_hash
model_artifact_hash
model_card
```

Metric values are computed from the promoted CSV path through the actual
held-out partition. `training_data_hash` includes the selected training row
indices and values. `evaluation_data_hash` separately includes the selected
held-out row indices and values, while `evaluation_source` names the split or
table contract used for evaluation. Changing the split seed therefore changes
the corresponding hash when it changes the partition. This path is deterministic and useful for artifact review,
plotting, IDE inspection, and leakage-test workflows. It is not yet a
production ML framework with cross-validation, hyperparameter search, or model
persistence.

## Plots

Request a parity plot:

```eng
report {
    plot parity(reg_eval) {
        title = "Regression parity"
    }
}
```

Request a residual plot:

```eng
report {
    plot residuals(reg_eval) {
        title = "Regression residuals"
    }
}
```

Parity plots use `scatter`. Residual plots use `bar`.

## Runtime Contract

`result.engres` includes:

```text
typed_payload.ml
  binding
  kind
  source
  target
  target_quantity
  target_unit
  features
  algorithm
  declared_seed
  split_strategy
  split_seed
  hidden_layers
  epochs
  status
  train_count
  test_count
  rmse / mae / r2
  leakage_status
  leakage_findings
  coefficients
  intercept
  loss_history
  training_data_hash
  evaluation_source
  evaluation_data_hash
  model_artifact_hash
  model_card
  parity_points
  residual_points
```

`review.json` includes compiler `ml_info`. `report_spec.json` includes `ml`,
and `result.engres` includes detailed `typed_payload.ml` entries plus
`typed_payload.model_cards` summaries. `report.html` includes an ML Models
table.

## Official Example

Run:

```bat
.\target\debug\eng.exe run examples\internal\05_data_driven_modeling\main.eng --save-artifacts
```

or open this file in the portable native IDE:

```text
examples/internal/05_data_driven_modeling/main.eng
```

The main example renders the parity scatter plot. The residual bar plot path is
available as:

```bat
.\target\debug\eng.exe run examples\internal\05_data_driven_modeling\residuals.eng --save-artifacts
```

or in the portable native IDE:

```text
examples/internal/05_data_driven_modeling/residuals.eng
```
