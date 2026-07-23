# Schemas

Schemas define the typed boundary for CSV, JSON records, and table rows. They
are the main way to turn external data into reviewable EngLang tables.

## Schema Shape

```englang
schema Sensor {
    time: DateTime index
    temperature: AbsoluteTemperature [degC]
    heat: HeatRate [kW]
    status: String

    constraints {
        time is monotonic
        temperature between 273.15 K and 333.15 K
        heat >= 0 W
    }
}
```

- Each column needs a name and a quantity/type; physical numeric columns also
  declare their source/display unit.
- `DateTime index` marks the table time axis.
- Optional/default field policy is supported where the config or promotion
  command defines that behavior.

## Executable Constraints

- `DateTime` columns support `column is monotonic`.
- Numeric columns support inclusive `between` and `>`, `>=`, `<`, `<=` bounds.
- Unitless bounds use the column display unit.
- Compatible explicit units are converted to the column display unit before
  comparison. Absolute temperatures use affine conversion; temperature
  differences use scale conversion without an absolute offset.
- Unsupported syntax, unknown columns, incompatible target types or units, and
  ranges whose converted lower bound exceeds the upper bound are compiler
  errors. They are not retained as silently unexecuted metadata.

The compiler API exposes each accepted constraint as a
`SchemaConstraintPlan`. Review JSON mirrors that plan with `execution_kind`,
`target`, `operator`, `lower_bound`, `upper_bound`, and `threshold`; value
objects contain the source `literal`, parsed numeric `value`, and optional
`unit`.

## Promotion

- `promote csv file("data.csv") as Sensor` reads rows through a schema.
- `promote json records payload.records as Sensor` promotes JSON record arrays.
- Promotion records row diagnostics, source hashes, and table metadata for
  review/report artifacts.
- Runtime policy results record executed row counts and row-level violations
  from the compiler-owned constraint plan.

## Related References

- [Syntax and grammar](syntax.md)
- [Artifact schema sources](../artifacts/schema_sources.md)
- [Report and review artifacts](../artifacts/report_review.md)
